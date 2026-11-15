<script lang="ts">
  import { untrack } from 'svelte';
  import { fade } from 'svelte/transition';
  import Icon from './Icon.svelte';
  import Dialog from './Dialog.svelte';
  import * as api from './api';
  import type { MyFood, SavedVersion, SettingsInfo } from './api';

  type Tab = 'sync' | 'backup' | 'history' | 'foods' | 'trackers' | 'claude' | 'about';
  let { tab = $bindable('sync'), onchanged, onerror, onnote }: {
    tab?: Tab;
    /** the library itself changed (restore, rollback, sync) */
    onchanged: () => void;
    onerror: (m: string) => void;
    onnote: (m: string) => void;
  } = $props();

  const tabs: [Tab, string, string][] = [
    ['sync', 'Sync', 'refresh'],
    ['backup', 'Backup & Restore', 'tray'],
    ['history', 'Version History', 'clock'],
    ['foods', 'My Foods', 'jar'],
    ['trackers', 'Health Trackers', 'heart'],
    ['claude', 'Send from Claude', 'out'],
    ['about', 'About', 'book'],
  ];
  let info: SettingsInfo | null = $state(null);
  let folder = $state('');
  let device = $state('');
  let busy = $state('');
  let list: SavedVersion[] = $state([]);
  let foods: MyFood[] = $state([]);
  let editFood: MyFood | null = $state(null);
  let confirm: { kind: 'backup' | 'history'; path: string | null; text: string | null; label: string; diary: boolean } | null = $state(null);
  let scope: 'recipes' | 'everything' = $state('recipes');
  let backupFile: HTMLInputElement | undefined = $state();
  let labelFile: HTMLInputElement | undefined = $state();
  let lookup = $state('');
  /** what the last link/barcode/photo filled in; warn = check something by hand */
  let labelNote: { text: string; warn: boolean } | null = $state(null);
  let checks: api.Check[] | null = $state(null);

  async function load() {
    try {
      info = await api.settingsInfo();
      folder = info.sync_folder;
      device = info.device_name;
    } catch (e) {
      onerror(String(e));
    }
  }
  $effect(() => { untrack(load); });
  $effect(() => {
    const t = tab;
    untrack(() => {
      if (t === 'backup') api.backups().then((l) => (list = l), (e) => onerror(String(e)));
      if (t === 'history') api.snapshots().then((l) => (list = l), (e) => onerror(String(e)));
      if (t === 'foods') api.myFoods().then((f) => (foods = f), (e) => onerror(String(e)));
    });
  });

  /** Run a job with its button showing progress; report its message. */
  async function run(key: string, job: () => Promise<string | void>, after?: () => void) {
    busy = key;
    try {
      const msg = await job();
      if (msg) onnote(msg);
      after?.();
    } catch (e) {
      onerror(String(e));
    }
    busy = '';
    await load();
  }
  const set = (change: api.SettingsChange) => run('', () => api.setSettings(change));

  async function chooseBackup(e: Event) {
    const f = (e.currentTarget as HTMLInputElement).files?.[0];
    (e.currentTarget as HTMLInputElement).value = '';
    if (!f) return;
    try {
      const text = await f.text();
      // the crate reads the file and says whether it has a diary; the restore command decides what is restored
      const [row] = await api.pickedBackup(text);
      scope = 'recipes';
      confirm = { kind: 'backup', path: null, text, label: `“${f.name}”`, diary: row.has_diary };
    } catch (err) {
      onerror(String(err));
    }
  }
  function doRestore() {
    const c = confirm!;
    confirm = null;
    run('restore', () => (c.kind === 'history' ? api.rollback(c.path!) : api.restoreBackup(c.path, c.text, c.diary ? scope : 'recipes')), () => {
      onchanged();
      tab = c.kind; // reload the list
      (c.kind === 'history' ? api.snapshots() : api.backups()).then((l) => (list = l));
    });
  }

  const blankFood = (): MyFood => ({ id: 0, name: '', aliases: '', serving: '1 serving', serving_g: 0, serving_ml: 0, source: '', modified: 0, per_serving: {} }); // every nutrient box starts empty: a box left blank is unknown, not 0
  const nFields: [keyof MyFood['per_serving'], string][] = [
    ['calories', 'Calories'], ['protein_g', 'Protein (g)'], ['carbs_g', 'Carbs (g)'], ['fat_g', 'Fat (g)'],
    ['fiber_g', 'Fiber (g)'], ['sugar_g', 'Sugar (g)'], ['sodium_mg', 'Sodium (mg)'],
  ];
  async function saveFood(f: MyFood) {
    editFood = null;
    await run('', async () => {
      await api.saveMyFood(f);
      foods = await api.myFoods();
      return `Saved ${f.name}. Recipes that use it are re-estimated.`;
    }, onchanged);
  }
  async function deleteFood(f: MyFood) {
    editFood = null;
    await run('', async () => {
      await api.deleteMyFood(f.id);
      foods = await api.myFoods();
      return `Removed ${f.name}`;
    }, onchanged);
  }
  /** Fill the open food form from a product link, a barcode or a label photo. */
  async function fillFood(job: () => Promise<api.LabelGuess>) {
    labelNote = { text: 'Looking it up…', warn: false };
    busy = 'label';
    try {
      const g = await job();
      const f = editFood;
      if (!f) return;
      if (!f.name.trim()) f.name = g.food.name;
      f.serving = g.food.serving;
      if (g.food.serving_g > 0) f.serving_g = g.food.serving_g;
      f.serving_ml = g.food.serving_ml;
      f.per_serving = { ...g.food.per_serving };
      f.source = g.source;
      let text = `Filled in from ${g.source}. Check the numbers against the label, then Save.`;
      if (g.missing.length) text += ` Not found: ${g.missing.join(', ')} (left blank).`;
      if (g.food.serving_g <= 0) text += ' Type in the serving’s weight in grams.';
      labelNote = { text, warn: g.missing.length > 0 || g.food.serving_g <= 0 };
    } catch (e) {
      labelNote = { text: String(e), warn: true };
    } finally {
      busy = '';
    }
  }
  function openFood(f: MyFood) {
    labelNote = null;
    lookup = '';
    editFood = f;
  }
  async function labelPhoto(e: Event) {
    const file = (e.currentTarget as HTMLInputElement).files?.[0];
    (e.currentTarget as HTMLInputElement).value = '';
    if (file) await fillFood(() => api.labelPhoto(file));
  }

  async function copyInstructions() {
    try {
      if (!info?.inbox_ready) await api.setupInbox();
      await navigator.clipboard.writeText(info!.instructions);
      onnote('Copied. Paste it into Claude.');
    } catch (e) {
      onerror(String(e));
    }
    await load();
  }
</script>

<div class="settings">
  <nav class="tabs" aria-label="Settings">
    <h1>Settings</h1>
    {#each tabs as [id, label, icon]}
      <button class="tab" class:sel={tab === id} aria-current={tab === id ? 'page' : undefined} onclick={() => (tab = id)}>
        <span class="ti"><Icon name={icon} size={16} /></span>{label}
      </button>
    {/each}
  </nav>

  {#if info}
    {@const i = info}
    {#key tab}
      <section class="pane" in:fade={{ duration: 160 }}>
        {#if tab === 'sync'}
          <h2>Keep your library the same on every device</h2>
          <p class="lead">Choose a folder your devices share (OneDrive, Dropbox, iCloud Drive or a network folder). Recipe Box keeps one sync file there and merges changes both ways: the newest edit of each recipe wins, and favorites, ratings and categories travel with their recipe. Deleted recipes stay deleted. A snapshot is taken before every sync.</p>
          <div class="note">
            <span class="caps">Stays on this PC</span>
            <p>Your food diary, exercise, body measurements and profile are never put in the sync folder, so they don’t reach your other devices. Use Back Up Now to keep a copy of them. Recipes, photos, pantry, meal plan and settings sync as before.</p>
          </div>
          <label class="field">Sync folder
            <input bind:value={folder} placeholder="C:\Users\you\OneDrive\Recipe Box" spellcheck="false" />
          </label>
          {#if i.onedrive || i.dropbox}
            <div class="chips">
              {#if i.onedrive}<button class="chip" onclick={() => (folder = i.onedrive!)}>Use OneDrive</button>{/if}
              {#if i.dropbox}<button class="chip" onclick={() => (folder = i.dropbox!)}>Use Dropbox</button>{/if}
            </div>
          {/if}
          <div class="row">
            <button class="btn primary" disabled={!folder.trim() || busy === 'sync'} onclick={() => run('sync', async () => { await api.setSettings({ sync_folder: folder }); return api.syncNow(); }, onchanged)}>{busy === 'sync' ? 'Syncing…' : 'Save & Sync Now'}</button>
            {#if i.sync_folder}<button class="btn" onclick={() => { folder = ''; set({ sync_folder: '' }); }}>Stop Syncing</button>{/if}
          </div>
          <label class="check"><input type="checkbox" checked={i.auto_sync} onchange={(e) => set({ auto_sync: e.currentTarget.checked })} /> Sync automatically (when the app opens and every 5 minutes)</label>
          <label class="field narrow">This device’s name
            <input bind:value={device} onblur={() => { if (device.trim() && device !== i.device_name) set({ device_name: device }); }} />
          </label>
          <p class="fine">Last synced: {i.last_sync ?? 'never'}</p>
        {:else if tab === 'backup'}
          <h2>Back up everything in one file</h2>
          <p class="lead">Recipes, photos, favorites, categories, meal plan, menus, grocery lists, pantry and settings go into a single file in <code>{i.backups_dir}</code>. Your food diary, exercise, body measurements and profile are included too. Only the recipe library is copied to your sync folder. Your diary and body data are never put there.</p>
          <div class="row">
            <button class="btn primary" disabled={busy === 'backup'} onclick={() => run('backup', api.backupNow, () => api.backups().then((l) => (list = l)))}>{busy === 'backup' ? 'Backing Up…' : 'Back Up Now'}</button>
            <button class="btn" onclick={() => api.openFolder('backups').catch((e) => onerror(String(e)))}>Open Folder</button>
          </div>
          <h2 class="sub">Restore on this or a new device</h2>
          <p class="lead">Pick a backup below or choose a backup file (from a USB stick, say). Your current library is saved to Version History first, so a restore can be undone.</p>
          <div class="row">
            <button class="btn" onclick={() => backupFile?.click()}>Choose a Backup File…</button>
            <input bind:this={backupFile} type="file" accept=".recipebox" hidden onchange={chooseBackup} />
          </div>
          {@render versions('backup')}
        {:else if tab === 'history'}
          <h2>Roll back to an earlier version</h2>
          <p class="lead">Snapshots are kept automatically: every 10 minutes of changes, and before imports, merges, syncs, restores, updates and deletions. Rolling back saves the current version first.</p>
          <p class="fine">Rolling back changes recipes and settings only. It doesn’t change your food diary.</p>
          <div class="row"><button class="btn" onclick={() => run('', async () => { await api.takeSnapshot(); list = await api.snapshots(); return 'Snapshot saved'; })}>Take a Snapshot Now</button></div>
          <div class="table">
            <div class="tr now"><span><strong>Now</strong><em>your library as it is</em></span><span class="num">{i.recipes} recipes, {i.favorites} favorites</span><span class="cur">Current</span></div>
          </div>
          {@render versions('history')}
        {:else if tab === 'foods'}
          <h2>My Foods</h2>
          <p class="lead">Foods typed in from their package labels (a protein powder, a brand of tofu). Recipes use these exact numbers before anything from the food databases.</p>
          <div class="row"><button class="btn primary" onclick={() => openFood(blankFood())}><Icon name="plus" size={15} /> Add a Food</button></div>
          {#if foods.length}
            <ul class="foods">
              {#each foods as f (f.id)}
                <li>
                  <button class="food" onclick={() => openFood($state.snapshot(f) as MyFood)}>
                    <span class="fname">{f.name}{#if f.aliases}<em> · {f.aliases}</em>{/if}</span>
                    <span class="num">{f.per_serving.calories === undefined ? '–' : Math.round(f.per_serving.calories) + ' cal'}</span>
                    <span class="per">per {f.serving}</span>
                  </button>
                </li>
              {/each}
            </ul>
          {:else}
            <p class="fine">No foods yet.</p>
          {/if}
        {:else if tab === 'trackers'}
          <h2>Send recipes to a health tracker</h2>
          <p class="lead">Recipe Box writes each recipe’s per-serving nutrition (and its ingredient list) as a file your tracker can import. In Cronometer, add it as a Custom Food or paste the ingredient list into its recipe importer.</p>
          <div class="two">
            <label class="field">Service
              <select value={i.tracker_service} onchange={(e) => set({ tracker_service: e.currentTarget.value })}>{#each i.services as s}<option>{s}</option>{/each}</select>
            </label>
            <label class="field">Save files to
              <input value={i.tracker_folder} placeholder={i.tracker_default} spellcheck="false" onchange={(e) => set({ tracker_folder: e.currentTarget.value })} />
            </label>
          </div>
          <label class="check"><input type="checkbox" checked={i.tracker_auto_send} onchange={(e) => set({ tracker_auto_send: e.currentTarget.checked })} /> Send automatically whenever I save a recipe</label>
          <div class="row">
            <button class="btn primary" disabled={busy === 'tracker'} onclick={() => run('tracker', api.sendAllToTracker, onchanged)}>{busy === 'tracker' ? 'Preparing…' : 'Send All Recipes Now'}</button>
            <button class="btn" onclick={() => api.openFolder('tracker').catch((e) => onerror(String(e)))}>Open Folder</button>
            {#if i.service_url}<button class="btn ghost" onclick={() => api.openLink(i.service_url).catch((e) => onerror(String(e)))}>Open {i.tracker_service} <Icon name="out" size={13} /></button>{/if}
          </div>
        {:else if tab === 'claude'}
          <h2>Send recipes from Claude</h2>
          <p class="lead">Ask Claude for a recipe, then say “save it to Recipe Box”. Claude drops it in a folder this app watches, and it shows up for a quick review within seconds.</p>
          <ol class="steps">
            <li class:done={i.inbox_ready}>
              <span class="n">{#if i.inbox_ready}<Icon name="check" size={14} />{:else}1{/if}</span>
              <div>
                <strong>Set up the inbox</strong>
                <div class="row">
                  <button class="btn" class:primary={!i.inbox_ready} onclick={() => run('', api.setupInbox)}>{i.inbox_ready ? 'Set Up Again' : 'Set Up Inbox'}</button>
                  {#if i.inbox_ready}<button class="btn" onclick={() => api.openFolder('inbox').catch((e) => onerror(String(e)))}>Open Folder</button>{/if}
                </div>
                <code class="path">{i.inbox_dir}</code>
              </div>
            </li>
            <li>
              <span class="n">2</span>
              <div>
                <strong>Tell Claude how to reach it</strong>
                <div class="row"><button class="btn" class:primary={i.inbox_ready} onclick={copyInstructions}>Copy Instructions for Claude</button></div>
                <ul class="how">
                  <li><b>Claude Code:</b> paste them into a chat, or into your CLAUDE.md so it always knows. Claude Code writes the file itself.</li>
                  <li><b>Claude desktop app:</b> turn on a file-access connector (for example Filesystem), allow the inbox folder, then paste the instructions into a project or chat.</li>
                  <li><b>Claude on the web or phone</b> can’t reach your computer: ask for the recipe as JSON, copy the reply, and paste it on the Browser page.</li>
                </ul>
              </div>
            </li>
            <li>
              <span class="n">3</span>
              <div><strong>Ask for a recipe</strong><p class="fine">For example: “Find me a good weeknight chili and save it to Recipe Box.” Keep Recipe Box open: the recipe opens for review, and duplicates are merged.</p></div>
            </li>
          </ol>
          <details><summary>What the instructions say</summary><pre class="selectable">{i.instructions}</pre></details>
        {:else}
          <h2>Recipe Box {i.version}</h2>
          <p class="lead">Your library lives outside the program folder, and a snapshot is taken whenever a new version first opens it, so updates and reinstalls can’t remove your recipes, favorites or collections.</p>
          <div class="radios" role="radiogroup" aria-label="Updates">
            <label class="check"><input type="radio" name="ch" checked={!i.beta} onchange={() => set({ beta: false })} /> <span><b>Stable</b>: updates after they’ve been tested on the beta channel</span></label>
            <label class="check"><input type="radio" name="ch" checked={i.beta} onchange={() => set({ beta: true })} /> <span><b>Beta</b>: get new versions early and help catch problems first</span></label>
          </div>
          <div class="row">
            <button class="btn" onclick={() => onnote('No update server is set up for this build yet; you have the latest local version.')}>Check for Updates</button>
            <button class="btn" onclick={() => set({ remind_later: true })}>Remind Me Later</button>
          </div>
          {#if i.remind_after}<p class="fine">Next update reminder: {i.remind_after}</p>{/if}
          <h2 class="sub">Tidy up</h2>
          <p class="lead">Find recipes saved more than once (same web address, or the same name and ingredients) and merge each into its older copy. Nothing is lost: missing details are filled in from the copy, and a snapshot goes to Version History first.</p>
          <div class="row"><button class="btn" disabled={busy === 'merge'} onclick={() => run('merge', api.mergeDuplicates, onchanged)}>{busy === 'merge' ? 'Merging…' : 'Find & Merge Duplicates'}</button></div>
          <h2 class="sub">Self-tests</h2>
          <p class="lead">The checks run before each release: timers, step-by-step mode, video links, every site import rule, the ingredient reader and data safety. They use sample recipes, so your library isn’t touched.</p>
          <div class="row"><button class="btn" disabled={busy === 'tests'} onclick={() => run('tests', async () => { checks = await api.selfTests(); const bad = checks.filter((c) => !c.passed).length; return bad ? `${bad} of ${checks.length} checks failed` : `All ${checks.length} checks passed`; })}>{busy === 'tests' ? 'Running…' : 'Run Self-Tests'}</button></div>
          {#if checks}
            <div class="table" role="table" aria-label="Self-test results">
              {#each checks as c, n (n)}
                <div class="tr check-row" role="row">
                  <span role="cell" class="res" class:bad={!c.passed}><Icon name={c.passed ? 'check' : 'warn'} size={14} />{c.passed ? 'Pass' : 'Fail'}</span>
                  <span role="cell"><strong>{c.name}</strong><em>{c.group}{c.detail ? ` · ${c.detail}` : ''}</em></span>
                </div>
              {/each}
            </div>
          {/if}
        {/if}
      </section>
    {/key}
  {/if}
</div>

{#snippet versions(kind: 'backup' | 'history')}
  {#if list.length}
    <div class="table" role="table">
      {#each list as v (v.path)}
        <div class="tr" role="row">
          <span role="cell"><strong>{v.when}</strong>{#if v.reason}<em>{v.reason}</em>{/if}</span>
          <span role="cell" class="num">{v.recipes} recipes{#if kind === 'history'}, {v.favorites} favorites{/if}{#if v.has_diary}<em>diary included</em>{/if}</span>
          <button class="btn small" onclick={() => (confirm = { kind, path: v.path, text: null, label: kind === 'history' ? `the version from ${v.when}` : `the backup from ${v.when}`, diary: v.has_diary }, scope = 'recipes')}>{kind === 'history' ? 'Roll Back' : 'Restore'}</button>
        </div>
      {/each}
    </div>
  {:else}
    <p class="fine">{kind === 'history' ? 'No snapshots yet.' : 'No backups found yet.'}</p>
  {/if}
{/snippet}

{#if confirm}
  {@const c = confirm}
  <Dialog title={c.kind === 'history' ? 'Roll Back Library?' : 'Restore Library?'} onclose={() => (confirm = null)}>
    {#if c.kind === 'backup' && c.diary}
      <p style="margin:0;color:var(--ink)">Restore {c.label}. What should come back?</p>
      <div class="opts" role="radiogroup" aria-label="What to restore">
        <label class="check opt"><input type="radio" name="scope" value="recipes" bind:group={scope} /> <span><b>Recipes and library only</b><span class="fine">Recipes, photos, meal plan, pantry and settings. Your food diary, exercise and body data on this PC are not touched.</span></span></label>
        <label class="check opt"><input type="radio" name="scope" value="everything" bind:group={scope} /> <span><b>Everything, including the food diary</b><span class="fine">Also replaces your diary, exercise, body measurements and profile with the ones in this backup. Your current diary is kept first, so you can switch back.</span></span></label>
      </div>
      <p class="fine">Your current library is saved to Version History first, so you can switch back.</p>
    {:else if c.kind === 'backup'}
      <p style="margin:0;color:var(--ink)">Replace your library with {c.label}?</p>
      <p class="fine">Your current library is saved to Version History first, so you can switch back.</p>
      <p class="fine">This backup was made before the food diary existed, so your diary stays as it is.</p>
    {:else}
      <p style="margin:0;color:var(--ink)">Replace your library with {c.label}?</p>
      <p class="fine">Your current library is saved to Version History first, so you can switch back.</p>
    {/if}
    {#snippet actions()}
      {#if c.kind === 'history'}
        <button class="btn" onclick={() => (confirm = null)}>Cancel</button>
        <button class="btn primary" onclick={doRestore}>Roll Back</button>
      {:else}
        <button class="btn" onclick={() => (confirm = null)}>Keep Current Library</button>
        <button class="btn primary" onclick={doRestore}>{c.diary && scope === 'everything' ? 'Restore Everything' : 'Restore Recipes'}</button>
      {/if}
    {/snippet}
  </Dialog>
{/if}

{#if editFood}
  {@const f = editFood}
  <Dialog title={f.id ? 'Edit Food' : 'Add a Food'} onclose={() => (editFood = null)} wide>
    <form class="fill" onsubmit={(e) => { e.preventDefault(); if (lookup.trim()) fillFood(() => api.labelLookup(lookup)); }}>
      <label class="label" for="food-lookup">Fill in from a product link or barcode</label>
      <span class="fillrow">
        <input id="food-lookup" name="lookup" bind:value={lookup} placeholder="https://… or 0123456789012" spellcheck="false" autocomplete="off" inputmode="url" />
        <button class="btn" disabled={!lookup.trim() || busy === 'label'}>Look Up</button>
        <button type="button" class="btn" disabled={busy === 'label'} onclick={() => labelFile?.click()}>Read a Label Photo…</button>
      </span>
      <input bind:this={labelFile} type="file" accept="image/*" hidden onchange={labelPhoto} />
      <p class="fine" class:warn={labelNote?.warn} role="status">{labelNote?.text ?? ''}</p>
    </form>
    <form id="food-form" class="ff" onsubmit={(e) => { e.preventDefault(); if (f.name.trim()) saveFood($state.snapshot(f) as MyFood); }}>
      <label class="label">Name<input bind:value={f.name} placeholder="Vanilla protein powder" autocomplete="off" /></label>
      <label class="label">Other names recipes use (comma separated)<input bind:value={f.aliases} placeholder="protein powder, whey" autocomplete="off" /></label>
      <div class="three">
        <label class="label">Serving<input bind:value={f.serving} placeholder="1 scoop" /></label>
        <label class="label">Weighs (g)<input type="number" min="0" step="any" bind:value={f.serving_g} /></label>
        <label class="label">Volume (ml)<input type="number" min="0" step="any" bind:value={f.serving_ml} /></label>
      </div>
      <p class="fine">Per serving, from the label:</p>
      <div class="nut">
        {#each nFields as [k, label]}<label class="label">{label}<input type="number" min="0" step="any" bind:value={f.per_serving[k]} /></label>{/each}
      </div>
    </form>
    {#snippet actions()}
      {#if f.id}<button class="btn danger" style="margin-right:auto" onclick={() => deleteFood(f)}>Delete</button>{/if}
      <button class="btn" onclick={() => (editFood = null)}>Cancel</button>
      <button class="btn primary" form="food-form" disabled={!f.name.trim()}>Save</button>
    {/snippet}
  </Dialog>
{/if}

<style>
  .settings { display: flex; min-height: 100%; }
  .tabs { position: sticky; top: 0; align-self: flex-start; width: 230px; flex: none; height: 100vh; padding: 22px 10px; border-right: 1px solid var(--rule); display: flex; flex-direction: column; gap: 2px; }
  h1 { margin: 0 10px 14px; font: 700 26px var(--font-display); letter-spacing: -0.02em; }
  .tab { display: flex; align-items: center; gap: 10px; height: 34px; padding: 0 10px; border-radius: 9px; text-align: left; font-weight: 500; transition: background-color 120ms ease-out; }
  .tab:hover { background: var(--sidebar-hover); }
  .tab.sel { background: var(--accent); color: #fff; }
  .ti { display: grid; place-items: center; width: 20px; color: var(--ink-2); }
  .tab.sel .ti { color: #fff; }
  .pane { flex: 1; min-width: 0; max-width: 760px; padding: 28px 36px 64px; display: flex; flex-direction: column; gap: 14px; }
  h2 { margin: 0; font: 700 21px var(--font-display); letter-spacing: -0.012em; }
  h2.sub { margin-top: 18px; }
  .lead { margin: 0; color: var(--ink-2); max-width: 66ch; }
  .fine { margin: 0; font-size: 13px; color: var(--ink-2); }
  .note { display: flex; flex-direction: column; gap: 4px; padding: 16px; border-radius: 12px; background: var(--well); }
  .note p { margin: 0; color: var(--ink-2); }
  .opts { display: flex; flex-direction: column; gap: 12px; }
  .check.opt { align-items: flex-start; }
  .check.opt > span { display: flex; flex-direction: column; gap: 2px; }
  .check.opt input { margin-top: 2px; }
  code { font-size: 12.5px; padding: 1px 5px; border-radius: 5px; background: var(--well); overflow-wrap: anywhere; -webkit-user-select: text; user-select: text; }
  .row { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; }
  .field { display: flex; flex-direction: column; gap: 5px; font-size: 12.5px; color: var(--ink-2); }
  .field.narrow { max-width: 320px; }
  .field input, .field select {
    height: 36px; padding: 0 10px; border: 0; border-radius: 9px; background: var(--well); box-shadow: inset 0 0 0 1px var(--rule);
    color: var(--ink); font: inherit; font-size: 14px; outline: none; -webkit-user-select: text; user-select: text;
  }
  .field input:focus, .field select:focus { background: var(--card); box-shadow: 0 0 0 3px var(--focus), inset 0 0 0 1px var(--accent); }
  .field input::placeholder { color: var(--ink-3); }
  .field select option { color: #1f1b18; background: #fff; }
  .two { display: grid; grid-template-columns: 1fr 2fr; gap: 12px; }
  .chips { display: flex; gap: 6px; }
  .chip { height: 28px; padding: 0 12px; border-radius: 14px; font-size: 13px; color: var(--accent-text); background: var(--accent-wash); }
  .chip:hover { filter: brightness(0.97); }
  .check { display: flex; align-items: flex-start; gap: 9px; font-size: 14px; }
  .check input { accent-color: var(--accent); width: 16px; height: 16px; margin: 2px 0 0; flex: none; }
  .radios { display: flex; flex-direction: column; gap: 10px; }
  .btn { display: inline-flex; align-items: center; gap: 6px; height: 34px; padding: 0 16px; border-radius: 9px; font-size: 14px; font-weight: 500; background: var(--well); box-shadow: inset 0 0 0 1px var(--rule); transition: background-color 120ms ease-out, transform 100ms ease-out; }
  .btn:hover:not(:disabled) { background: var(--rule); }
  .btn:active:not(:disabled) { transform: scale(0.97); }
  .btn:disabled { opacity: 0.55; }
  .btn.primary { color: #fff; background: var(--accent); box-shadow: inset 0 -1px 0 rgba(0, 0, 0, 0.15); }
  .btn.primary:hover:not(:disabled) { background: var(--accent-press); }
  .btn.ghost { background: none; box-shadow: none; color: var(--accent-text); }
  .btn.small { height: 28px; padding: 0 12px; font-size: 13px; }
  .table { border-radius: 12px; overflow: hidden; box-shadow: inset 0 0 0 1px var(--rule); }
  .tr { display: grid; grid-template-columns: 1.4fr 1fr auto; gap: 12px; align-items: center; padding: 9px 14px; border-top: 1px solid var(--rule); font-size: 13.5px; }
  .tr:first-child { border-top: 0; }
  .tr span { display: flex; flex-direction: column; min-width: 0; }
  .tr strong { font-weight: 600; }
  .tr em { font-style: normal; font-size: 12.5px; color: var(--ink-2); }
  .tr.now { background: var(--accent-wash); }
  .cur { font-size: 12.5px; color: var(--accent-text); text-align: right; }
  .foods { list-style: none; margin: 0; padding: 0; border-radius: 12px; overflow: hidden; box-shadow: inset 0 0 0 1px var(--rule); }
  .food { display: flex; align-items: baseline; gap: 12px; width: 100%; padding: 10px 14px; border-top: 1px solid var(--rule); text-align: left; }
  .foods li:first-child .food { border-top: 0; }
  .food:hover { background: var(--well); }
  .fname { flex: 1; min-width: 0; font-weight: 500; }
  .fname em { font-style: normal; font-weight: 400; color: var(--ink-2); }
  .per { font-size: 12.5px; color: var(--ink-2); }
  .steps { list-style: none; margin: 4px 0 0; padding: 0; display: flex; flex-direction: column; gap: 18px; }
  .steps > li { display: flex; gap: 14px; }
  .steps > li > div { display: flex; flex-direction: column; gap: 8px; min-width: 0; }
  .n { display: grid; place-items: center; width: 26px; height: 26px; border-radius: 50%; flex: none; font: 600 15px var(--font-label); box-shadow: inset 0 0 0 1.5px var(--ink-3); }
  .done .n { color: #fff; background: var(--ok); box-shadow: none; }
  .path { align-self: flex-start; }
  .how { margin: 0; padding-left: 18px; font-size: 13.5px; color: var(--ink-2); display: flex; flex-direction: column; gap: 4px; }
  .how b { color: var(--ink); font-weight: 600; }
  details { margin-top: 6px; }
  summary { font-size: 13.5px; color: var(--accent-text); }
  pre { max-height: 300px; overflow: auto; padding: 12px; border-radius: 10px; background: var(--well); font-size: 12px; white-space: pre-wrap; }
  .ff { display: flex; flex-direction: column; gap: 12px; }
  .fill { display: flex; flex-direction: column; gap: 6px; margin-bottom: 14px; padding-bottom: 14px; border-bottom: 1px solid var(--rule); }
  .fillrow { display: flex; flex-wrap: wrap; gap: 8px; }
  .fillrow input { flex: 1 1 220px; min-width: 0; }
  .check-row em { overflow-wrap: anywhere; }
  .warn { color: var(--warn); }
  .check-row { grid-template-columns: 70px 1fr; }
  .res { flex-direction: row !important; align-items: center; gap: 5px; color: var(--ok); font-weight: 600; }
  .res.bad { color: var(--heart); }
  .three { display: grid; grid-template-columns: 1.2fr 1fr 1fr; gap: 10px; }
  .nut { display: grid; grid-template-columns: repeat(auto-fill, minmax(120px, 1fr)); gap: 10px; }
  @media (max-width: 900px) {
    .tabs { width: 190px; }
    .pane { padding: 22px 20px 48px; }
    .two, .three { grid-template-columns: 1fr; }
  }
</style>
