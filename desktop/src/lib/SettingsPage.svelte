<script lang="ts">
  import { tx, formatLocale, ui, languages, chooseLanguage, DEVICE } from './i18n.svelte';
  import Tx from './Tx.svelte';
  import { tick, untrack } from 'svelte';
  import { fade } from 'svelte/transition';
  import Icon from './Icon.svelte';
  import Dialog from './Dialog.svelte';
  import Logo from './Logo.svelte';
  import Segmented from './Segmented.svelte';
  import { chooseTheme, look, type Theme } from './theme.svelte';
  import { text, chooseTextSize, chooseTextWeight, textSizes, textWeights, type TextSize, type TextWeight } from './text.svelte';
  import * as api from './api';
  import { pushLayer } from './back';
  import { update, checkForUpdate, installUpdate, downloadByHand, holdsUnsaved } from './updates.svelte';
  import { cloud, sendCode, verify, createAccount, join, dropSession, signOut, deleteAccount, syncAccount } from './sync.svelte';
  import type { SavedVersion, SettingsInfo } from './api';

  type Tab = 'sync' | 'backup' | 'history' | 'trackers' | 'online' | 'agent' | 'appearance' | 'about';
  let { tab: picked = $bindable(null), onchanged, onbackup, onerror, onnote }: {
    /** the pane that is open. Empty: the list of sections on a phone, the first pane where the list fits beside it */
    tab?: Tab | null;
    /** the library itself changed (restore, rollback, sync) */
    onchanged: () => void;
    /** a backup or persistence change completed (lets the web backup banner refresh) */
    onbackup?: () => void;
    onerror: (m: string) => void;
    onnote: (m: string) => void;
  } = $props();

  const DESKTOP_ONLY_TABS = new Set<Tab>(['trackers', 'agent']);
  const allTabs: [Tab, string, string][] = $derived([
    ['sync', tx('Sync'), 'refresh'],
    ['backup', tx('Backup & Restore'), 'tray'],
    ['history', tx('Version History'), 'clock'],
    ['trackers', tx('Health Trackers'), 'heart'],
    ['online', tx('Online Food Search'), 'globe'],
    ['agent', tx('Send from an AI Agent'), 'out'],
    ['appearance', tx('Appearance'), 'moon'],
    ['about', tx('About'), 'book'],
  ]);
  const tabs = $derived(api.noDesktop ? allTabs.filter(([id]) => !DESKTOP_ONLY_TABS.has(id)) : allTabs);
  // Phone: the sections are a list and a tap opens one pane full-screen (a strip of them showed two of six). Same width as the CSS below.
  const narrow = matchMedia('(max-width: 720px)');
  let phone = $state(narrow.matches);
  $effect(() => {
    const on = () => (phone = narrow.matches);
    narrow.addEventListener('change', on);
    return () => narrow.removeEventListener('change', on);
  });
  const tab: Tab | null = $derived(picked ?? (phone ? null : 'sync'));
  let root: HTMLElement | undefined = $state();
  let backBtn: HTMLButtonElement | undefined = $state();
  const looks: Record<Theme, string> = $derived({ system: api.noDesktop ? tx('Follow System') : tx('Follow Windows'), light: tx('Light'), dark: tx('Dark') });
  const sizeNames: Record<TextSize, string> = $derived({ device: tx('Device'), large: tx('Large'), larger: tx('Larger'), largest: tx('Largest') });
  const weightNames: Record<TextWeight, string> = $derived({ standard: tx('Standard'), bolder: tx('Bolder') });
  let storage: api.StorageStatus | null = $state(null);
  let canInstall = $state(false);
  let installingApp = $state(false);
  let installNote = $state('');
  let info: SettingsInfo | null = $state(null);
  let folder = $state('');
  // A typed or chip-picked sync folder is lost unless Save & Sync Now is pressed; the other fields here save on blur or change.
  holdsUnsaved(() => info !== null && (folder !== info.sync_folder || email.trim() !== info.off_email));
  let device = $state('');
  let email = $state('');
  /** the crate's message when the address was refused */
  let emailProblem = $state('');
  let busy = $state('');
  let list: SavedVersion[] = $state([]);
  let confirm: { kind: 'backup' | 'history'; path: string | null; text: string | null; label: string; diary: boolean } | null = $state(null);
  let scope: 'recipes' | 'everything' = $state('recipes');
  let backupFile: HTMLInputElement | undefined = $state();
  let checks: api.Check[] | null = $state(null);
  let askErase = $state(false);
  // signing in to sync: the email, then the emailed code, then (for an account another device made) its recovery key
  let syncEmail = $state('');
  let syncCode = $state('');
  let codeSent = $state(false);
  let codeBox: HTMLInputElement | undefined = $state();
  let unlocking: { email: string; token: string; keys: string } | null = $state(null);
  let typedKey = $state('');
  let signProblem = $state('');
  /** the recovery key on screen: just made (fresh), or shown again on request */
  let recovery: { key: string; fresh: boolean } | null = $state(null);
  let askDeleteAccount = $state(false);

  async function load() {
    try {
      info = await api.settingsInfo();
      folder = info.sync_folder;
      device = info.device_name;
      email = info.off_email;
    } catch (e) {
      onerror(String(e));
    }
  }
  async function loadStorage() {
    if (!api.isWeb) return;
    storage = await api.storageStatus();
  }
  async function askPersist() {
    if (busy === 'persist') return;
    busy = 'persist';
    try {
      const granted = await api.requestPersistentStorage();
      await loadStorage();
      onbackup?.();
      onnote(granted ? tx('Browser storage is now marked persistent.') : tx('The browser didn’t mark storage as persistent. Download a backup file regularly to keep a safe copy.'));
    } finally {
      busy = '';
    }
  }
  function formatBackupDate(ts: number | null): string {
    if (!ts) return tx('No backup downloaded from this browser yet.');
    return tx('Last downloaded backup: {when}', { when: new Date(ts).toLocaleString(formatLocale(), { dateStyle: 'medium', timeStyle: 'short' }) });
  }

  $effect(() => {
    if (picked && api.noDesktop && DESKTOP_ONLY_TABS.has(picked)) picked = 'backup';
  });
  $effect(() => { untrack(load); });
  $effect(() => {
    if (!api.isWeb) return;
    return api.subscribeInstall((ok) => {
      canInstall = ok;
    });
  });

  async function installWebApp() {
    if (installingApp) return;
    installingApp = true;
    installNote = '';
    try {
      const outcome = await api.triggerInstall();
      if (outcome === 'installed') {
        installNote = tx('Tiffin was installed or opened as an app.');
      } else if (outcome === 'cancelled') {
        installNote = tx('Installation was canceled.');
      } else if (outcome === 'error') {
        installNote = tx('Installation could not start in this browser.');
      }
    } finally {
      installingApp = false;
    }
  }

  $effect(() => {
    if (!api.isWeb) return;
    const onChange = () => {
      loadStorage();
    };
    window.addEventListener('tiffin-storage-change', onChange);
    return () => window.removeEventListener('tiffin-storage-change', onChange);
  });
  $effect(() => {
    const t = tab;
    untrack(() => {
      if (t === 'backup') {
        api.backups().then((l) => (list = l), (e) => onerror(String(e)));
        loadStorage();
      }
      if (t === 'history') api.snapshots().then((l) => (list = l), (e) => onerror(String(e)));
    });
  });

  /** Open a pane, or with null go back to the list. On a phone it starts at the top, and focus goes to the back button or to the row just left, so a keyboard or screen reader isn't dropped on the page. */
  async function show(next: Tab | null) {
    const from = picked;
    picked = next;
    await tick();
    if (!phone) return;
    root?.closest('main')?.scrollTo(0, 0);
    if (next) backBtn?.focus({ preventScroll: true });
    else root?.querySelector<HTMLElement>(`[data-tab="${from}"]`)?.focus({ preventScroll: true });
  }
  // the phone's back key closes the pane first (back.ts), like any sheet
  $effect(() => { if (phone && picked) return pushLayer(() => { show(null); }); });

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

  /** Save, change or clear (empty) the Open Food Facts contact email; the crate decides whether it is acceptable. */
  async function saveEmail(value: string) {
    emailProblem = '';
    try {
      await api.setOffEmail(value);
      info = await api.settingsInfo();
      email = info.off_email;
      onnote(email ? tx('Email saved.') : tx('Email removed. Tiffin will ask again the next time you search online.'));
    } catch (e) {
      emailProblem = String(e);
    }
  }

  /** the page redraws in the new language without reloading, so a running timer or an unsaved edit survives */
  async function pickLanguage(e: Event & { currentTarget: HTMLSelectElement }) {
    try { await chooseLanguage(e.currentTarget.value); } catch { e.currentTarget.value = ui.choice; onnote(tx('That language could not be loaded.')); }
  }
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
      picked = c.kind; // reload the list
      (c.kind === 'history' ? api.snapshots() : api.backups()).then((l) => (list = l));
    });
  }

  async function syncNow() {
    try {
      if (await syncAccount()) onchanged();
    } catch {
      /* shown under the account (cloud.problem) */
    }
  }

  async function signIn(e: SubmitEvent) {
    e.preventDefault();
    signProblem = '';
    busy = 'signin';
    const email = syncEmail.trim().toLowerCase(); // as the sync service keys accounts
    try {
      if (!codeSent) {
        await sendCode(email);
        codeSent = true;
        await tick();
        codeBox?.focus();
      } else {
        const v = await verify(email, syncCode.trim());
        const made = v.keys === null ? await createAccount(email, v.token) : { keys: v.keys };
        codeSent = false;
        syncCode = '';
        if ('recovery' in made) {
          recovery = { key: made.recovery, fresh: true };
          syncNow();
        } else unlocking = { email, token: v.token, keys: made.keys };
      }
    } catch (err) {
      signProblem = String(err);
    }
    busy = '';
  }

  async function unlock(e: SubmitEvent) {
    e.preventDefault();
    signProblem = '';
    busy = 'unlock';
    try {
      const u = unlocking!;
      await join(u.email, u.token, u.keys, typedKey);
      unlocking = null;
      typedKey = '';
      syncNow();
    } catch (err) {
      signProblem = String(err);
    }
    busy = '';
  }

  function cancelUnlock() {
    dropSession(unlocking!.token);
    unlocking = null;
    typedKey = '';
    signProblem = '';
  }

  async function showRecovery() {
    try {
      recovery = { key: await api.syncRecoveryKey(), fresh: false };
    } catch (e) {
      onerror(String(e));
    }
  }

  async function copyRecovery() {
    try {
      await navigator.clipboard.writeText(recovery!.key);
      onnote(tx('Recovery key copied.'));
    } catch (e) {
      onerror(String(e));
    }
  }

  const leave = () => run('signout', async () => {
    await signOut();
    recovery = null;
    return tx('Signed out of sync. Your recipes and diary stay on this device.');
  });

  function removeAccount() {
    askDeleteAccount = false;
    const lost = unlocking; // signed in by the emailed code only: the recovery key was lost
    run('delacct', async () => {
      await deleteAccount(lost?.token);
      unlocking = null;
      typedKey = '';
      signProblem = '';
      recovery = null;
      return tx('Your sync account is deleted and every device is signed out. Your data stays on each device.');
    });
  }

  async function copyInstructions() {
    try {
      if (!info?.inbox_ready) await api.setupInbox();
      await navigator.clipboard.writeText(info!.instructions);
      onnote(tx('Copied. Paste it into your AI agent.'));
    } catch (e) {
      onerror(String(e));
    }
    await load();
  }
</script>

<div class="settings" class:detail={phone && tab} bind:this={root}>
  <nav class="tabs" aria-label={tx('Settings')}>
    <h1>{tx('Settings')}</h1>
    <div class="list">
      {#each tabs as [id, label, icon]}
        <button class="tab" data-tab={id} class:sel={tab === id} aria-current={tab === id ? 'page' : undefined} onclick={() => show(id)}>
          <span class="ti"><Icon name={icon} size={16} /></span><span class="name">{label}</span><span class="go"><Icon name="chevron" size={14} mirror /></span>
        </button>
      {/each}
    </div>
  </nav>

  <!-- shortcut: the back button reads "Settings", not "Back to Settings" (a new catalog string touches all 43 locale files); add it with the next catalog change -->
  {#if phone && tab}
    <div class="bar"><button type="button" class="back" bind:this={backBtn} onclick={() => show(null)}><Icon name="back" size={18} />{tx('Settings')}</button></div>
  {/if}

  {#if info && tab}
    {@const i = info}
    {#key tab}
      <section class="pane" in:fade={{ duration: 160 }}>
        {#if tab === 'sync'}
          <h2>{tx('Keep everything the same on every device')}</h2>
          {#if cloud.account}
            {@const a = cloud.account}
            <p class="lead"><Tx msg={'Recipes, photos, meal plans, groceries, pantry, My Foods and your food diary sync with every device signed in as {email}. They’re encrypted on this device before they’re sent, with a key only your devices have, so the sync service can’t read them.'}>{#snippet email()}<strong>{a.email}</strong>{/snippet}</Tx></p>
            <div class="note">
              <p class="st" role="status">
                {#if cloud.busy}<span class="spin"><Icon name="refresh" size={16} /></span> {tx('Syncing…')}{:else}<Icon name="check" size={16} /> {tx('Last synced: {when}', { when: a.last_sync ?? tx('not yet') })}{/if}
              </p>
              {#if cloud.problem}<p class="problem" role="alert"><Icon name="warn" size={14} />{cloud.problem}</p>{/if}
              <div class="row">
                <button class="btn" disabled={cloud.busy} onclick={syncNow}>{tx('Sync Now')}</button>
                <button class="btn" onclick={showRecovery}>{tx('Show Recovery Key')}</button>
                <button class="btn" disabled={busy === 'signout'} onclick={leave}>{busy === 'signout' ? tx('Signing Out…') : tx('Sign Out')}</button>
              </div>
            </div>
            {#if recovery}
              {@const r = recovery}
              <div class="note">
                <span class="caps">{r.fresh ? tx('Save your recovery key') : tx('Your recovery key')}</span>
                <p>{tx('Each new device asks for it once, after the emailed code. Keep it in a password manager or on paper. If you lose it and every signed-in device, your synced copy can’t be opened, and no one can reset it.')}</p>
                <code class="key selectable">{r.key}</code>
                <div class="row">
                  <button class="btn" onclick={copyRecovery}>{tx('Copy')}</button>
                  <button class="btn" class:primary={r.fresh} onclick={() => (recovery = null)}>{r.fresh ? tx('I’ve Saved It') : tx('Hide')}</button>
                </div>
              </div>
            {/if}
          {:else if unlocking}
            <form class="stack" novalidate onsubmit={unlock}>
              <p class="lead"><Tx msg={'{email} already syncs from another device. Enter its recovery key to unlock your data here. On that device, it’s in Settings › Sync › Show Recovery Key.'}>{#snippet email()}<strong>{unlocking?.email}</strong>{/snippet}</Tx></p>
              <label class="field">{tx('Recovery key')} <input class="key-in" bind:value={typedKey} name="recovery-key" autocomplete="off" autocapitalize="characters" spellcheck="false" placeholder={tx('XXXX-XXXX-XXXX-XXXX-XXXX-XXXX-XXXX-XXXX')} aria-invalid={signProblem ? 'true' : undefined} aria-describedby={signProblem ? 'sign-problem' : undefined} />
              </label>
              <p class="problem" id="sign-problem" role="alert">{#if signProblem}<Icon name="warn" size={14} />{signProblem}{/if}</p>
              <div class="row">
                <button class="btn primary" disabled={!typedKey.trim() || busy === 'unlock'}>{busy === 'unlock' ? tx('Unlocking…') : tx('Unlock and Sync')}</button>
                <button type="button" class="btn" onclick={cancelUnlock}>{tx('Cancel')}</button>
              </div>
              <p class="fine">{tx('Lost the recovery key and every signed-in device? The synced copy can’t be opened without it, but you can still delete it.')} <button type="button" class="link" disabled={busy !== ''} onclick={() => (askDeleteAccount = true)}>{tx('Delete This Account…')}</button></p>
            </form>
          {:else}
            <p class="lead">{tx('Sign in with your email to sync recipes, photos, meal plans, groceries and your food diary between your computer, your phone and the web. Everything is encrypted on this device before it’s sent, with a key only your devices have, so the sync service can’t read it. There’s no password: Tiffin emails you a code each time you sign in.')}</p>
            {#if cloud.problem}<p class="problem" role="alert"><Icon name="warn" size={14} />{cloud.problem}</p>{/if}
            <form class="stack" novalidate onsubmit={signIn}>
              <label class="field narrow">{tx('Email')} <input bind:value={syncEmail} name="sync-email" type="email" autocomplete="email" spellcheck="false" placeholder="you@example.com" readonly={codeSent} aria-invalid={signProblem && !codeSent ? 'true' : undefined} aria-describedby={signProblem ? 'sign-problem' : undefined} />
              </label>
              {#if codeSent}
                <p class="fine" id="code-hint">{tx('Enter the 6-digit code Tiffin sent to {trim}. It works for 10 minutes. If it isn’t in your inbox, look in your junk folder.', { trim: syncEmail.trim() })}</p>
                <label class="field narrow">{tx('Code')} <input class="code-in" bind:this={codeBox} bind:value={syncCode} name="code" type="text" inputmode="numeric" autocomplete="one-time-code" maxlength="6" spellcheck="false" aria-describedby={signProblem ? 'code-hint sign-problem' : 'code-hint'} aria-invalid={signProblem ? 'true' : undefined} />
                </label>
              {/if}
              <p class="problem" id="sign-problem" role="alert">{#if signProblem}<Icon name="warn" size={14} />{signProblem}{/if}</p>
              <div class="row">
                <button class="btn primary" disabled={busy === 'signin' || !syncEmail.trim() || (codeSent && syncCode.trim().length !== 6)}>
                  {#if busy === 'signin'}{codeSent ? tx('Signing In…') : tx('Sending…')}{:else}{codeSent ? tx('Sign In') : tx('Email Me a Code')}{/if}
                </button>
                {#if codeSent}<button type="button" class="btn ghost" onclick={() => { codeSent = false; syncCode = ''; signProblem = ''; }}>{tx('Use Another Email')}</button>{/if}
              </div>
            </form>
          {/if}
          {#if cloud.account}
            <h2 class="sub">{tx('Delete your sync account')}</h2>
            <p class="lead">{tx('Deletes everything this account keeps on the sync service and signs out every device. What’s on each device stays there.')}</p>
            <div class="row"><button class="btn danger" disabled={busy !== ''} onclick={() => (askDeleteAccount = true)}>{busy === 'delacct' ? tx('Deleting…') : tx('Delete Account…')}</button></div>
          {/if}
          {#if !api.noDesktop}
          <h2 class="sub">{tx('Or sync recipes through a shared folder')}</h2>
          <p class="lead">{tx('Choose a folder your devices share (OneDrive, Dropbox, iCloud Drive or a network folder). Tiffin keeps one sync file there and merges changes both ways: the newest edit of each recipe wins, and favorites, ratings and categories travel with their recipe. Deleted recipes stay deleted. A snapshot is taken before every sync.')}</p>
          <div class="note">
            <span class="caps">{tx('Stays on this device')}</span>
            <p>{tx('Your food diary, exercise, body measurements and profile are never put in the sync folder, so they don’t reach your other devices that way. To sync them too, sign in above: they’re encrypted before they leave this device. Recipes, photos, pantry, meal plan and settings sync through the folder as before.')}</p>
          </div>
          <label class="field">{tx('Sync folder')} <input bind:value={folder} name="sync-folder" autocomplete="off" placeholder={tx('C:\\Users\\you\\OneDrive\\Tiffin')} spellcheck="false" />
          </label>
          {#if i.onedrive || i.dropbox}
            <div class="chips">
              {#if i.onedrive}<button class="chip" onclick={() => (folder = i.onedrive!)}>{tx('Use OneDrive')}</button>{/if}
              {#if i.dropbox}<button class="chip" onclick={() => (folder = i.dropbox!)}>{tx('Use Dropbox')}</button>{/if}
            </div>
          {/if}
          <div class="row">
            <button class="btn primary" disabled={!folder.trim() || busy === 'sync'} onclick={() => run('sync', async () => { await api.setSettings({ sync_folder: folder }); return api.syncNow(); }, onchanged)}>{busy === 'sync' ? tx('Syncing…') : tx('Save & Sync Now')}</button>
            {#if i.sync_folder}<button class="btn" onclick={() => { folder = ''; set({ sync_folder: '' }); }}>{tx('Stop Syncing')}</button>{/if}
          </div>
          <label class="check"><input type="checkbox" checked={i.auto_sync} onchange={(e) => set({ auto_sync: e.currentTarget.checked })} /> {tx('Sync automatically (when the app opens and every 5 minutes)')}</label>
          <label class="field narrow">{tx('This device’s name')} <input bind:value={device} onblur={() => { if (device.trim() && device !== i.device_name) set({ device_name: device }); }} />
          </label>
          <p class="fine">{tx('Last synced: {when}', { when: i.last_sync ?? tx('never') })}</p>
          {/if}
        {:else if tab === 'backup'}
          <h2>{tx('Back up everything in one file')}</h2>
          {#if api.isWeb}
            <p class="lead"><Tx msg={'Recipes, photos, favorites, categories, meal plan, menus, grocery lists, pantry, settings, food diary, exercise, body measurements and profile download as a single {file} file you can restore here or in the Tiffin desktop app.'}>{#snippet file()}<code>.recipebox</code>{/snippet}</Tx></p>
            {#if storage}
              <div class="note">
                <span class="caps">{tx('Browser storage')}</span>
                {#if storage.persisted === true}
                  <p class="st ok"><Icon name="check" size={16} /> {tx('Protected from automatic browser cleanup on this device.')}</p>
                {:else if storage.persisted === false}
                  <p class="st bad"><Icon name="warn" size={16} /> {tx('Browser storage isn’t marked persistent, so site data may be cleared when space runs low.')}</p>
                {:else}
                  <p class="st">{tx('Your library and diary are kept in private browser storage on this device.')}</p>
                {/if}
                <p class="fine">{formatBackupDate(storage.lastBackupAt)}</p>
                {#if storage.persisted === false}
                  <div class="row"><button type="button" class="btn small" aria-busy={busy === 'persist'} disabled={busy === 'persist'} onclick={askPersist}>{busy === 'persist' ? tx('Asking…') : tx('Ask Browser to Keep Data')}</button></div>
                {/if}
              </div>
            {/if}
          {:else}
            <p class="lead"><Tx msg={'Recipes, photos, favorites, categories, meal plan, menus, grocery lists, pantry and settings go into a single file in {folder}. Your food diary, exercise, body measurements and profile are included too. Only the recipe library is copied to your sync folder. Your diary and body data are never put there.'}>{#snippet folder()}<code>{i.backups_dir}</code>{/snippet}</Tx></p>
          {/if}
          <div class="row">
            <button class="btn primary" disabled={busy === 'backup'} onclick={() => run('backup', api.backupNow, () => { api.backups().then((l) => (list = l)); loadStorage(); onbackup?.(); })}>{busy === 'backup' ? tx('Backing Up…') : tx('Back Up Now')}</button>
            {#if !api.noDesktop}<button class="btn" onclick={() => api.openFolder('backups').catch((e) => onerror(String(e)))}>{tx('Open Folder')}</button>{/if}
          </div>
          <h2 class="sub">{tx('Restore on this or a new device')}</h2>
          <p class="lead">{api.isWeb ? tx('Pick a saved backup below or choose a .recipebox file from your device. Your current library is saved to Version History first, so a restore can be undone.') : tx('Pick a backup below or choose a backup file (from a USB stick, say). Your current library is saved to Version History first, so a restore can be undone.')}</p>
          <div class="row">
            <button class="btn" onclick={() => backupFile?.click()}>{tx('Choose a Backup File…')}</button>
            <input bind:this={backupFile} type="file" accept=".recipebox" hidden onchange={chooseBackup} />
          </div>
          {@render versions('backup')}
          <!-- disabled while any job runs: a backup already under way read the diary before the delete and would write it back -->
          <h2 class="sub">{tx('Delete your health data')}</h2>
          <p class="lead">
            {#if api.isWeb}{tx('Removes your food diary, exercise, body measurements and profile from this browser, with their snapshots, and takes them out of backups kept in this browser (files you already downloaded aren’t affected). Recipes, photos, My Foods and settings stay.')}{:else}{tx('Removes your food diary, exercise, body measurements and profile from this device, with their snapshots, and takes them out of your backups. Recipes, photos, My Foods and settings stay.')}{/if}
          </p>
          <div class="row"><button class="btn danger" disabled={busy !== ''} onclick={() => (askErase = true)}>{busy === 'erase' ? tx('Deleting…') : tx('Delete All Health Data…')}</button></div>
        {:else if tab === 'history'}
          <h2>{tx('Roll back to an earlier version')}</h2>
          <p class="lead">{api.isWeb ? tx('Snapshots are kept automatically: every 10 minutes of changes, and before imports, merges, restores and deletions. Rolling back saves the current version first.') : tx('Snapshots are kept automatically: every 10 minutes of changes, and before imports, merges, syncs, restores, updates and deletions. Rolling back saves the current version first.')}</p>
          <p class="fine">{tx('Rolling back changes recipes and settings only. It doesn’t change your food diary.')}</p>
          <div class="row"><button class="btn" onclick={() => run('', async () => { await api.takeSnapshot(); list = await api.snapshots(); return tx('Snapshot saved'); })}>{tx('Take a Snapshot Now')}</button></div>
          <div class="table">
            <div class="tr now"><span><strong>{tx('Now')}</strong><em>{tx('your library as it is')}</em></span><span class="num">{tx('{recipes} recipes, {favorites} favorites', { recipes: i.recipes, favorites: i.favorites })}</span><span class="cur">{tx('Current')}</span></div>
          </div>
          {@render versions('history')}
        {:else if tab === 'trackers' && !api.noDesktop}
          <h2>{tx('Send recipes to a health tracker')}</h2>
          <p class="lead">{tx('Tiffin writes each recipe’s per-serving nutrition (and its ingredient list) as a file your tracker can import. In Cronometer, add it as a Custom Food or paste the ingredient list into its recipe importer.')}</p>
          <div class="two">
            <label class="field">{tx('Service')} <select value={i.tracker_service} onchange={(e) => set({ tracker_service: e.currentTarget.value })}>{#each i.services as s}<option>{s}</option>{/each}</select>
            </label>
            <label class="field">{tx('Save files to')} <input value={i.tracker_folder} placeholder={i.tracker_default} spellcheck="false" onchange={(e) => set({ tracker_folder: e.currentTarget.value })} />
            </label>
          </div>
          <label class="check"><input type="checkbox" checked={i.tracker_auto_send} onchange={(e) => set({ tracker_auto_send: e.currentTarget.checked })} /> {tx('Send automatically whenever I save a recipe')}</label>
          <div class="row">
            <button class="btn primary" disabled={busy === 'tracker'} onclick={() => run('tracker', api.sendAllToTracker, onchanged)}>{busy === 'tracker' ? tx('Preparing…') : tx('Send All Recipes Now')}</button>
            <button class="btn" onclick={() => api.openFolder('tracker').catch((e) => onerror(String(e)))}>{tx('Open Folder')}</button>
            {#if i.service_url}<button class="btn ghost" onclick={() => api.openLink(i.service_url).catch((e) => onerror(String(e)))}>{tx('Open {tracker_service}', { tracker_service: i.tracker_service })} <Icon name="out" size={13} /></button>{/if}
          </div>
        {:else if tab === 'online'}
          <h2>{tx('Search more foods online')}</h2>
          <p class="lead">{tx('Tiffin searches the foods stored {where} first. Search Online and barcode lookups also ask Open Food Facts, which asks apps to include a contact email. Tiffin sends it only to Open Food Facts, and only when you search online. If you remove it, Tiffin asks again the next time you search online.', { where: api.isWeb ? tx('in this browser') : tx('on this device') })}</p>
          <form class="stack" novalidate onsubmit={(e) => { e.preventDefault(); saveEmail(email); }}>
            <label class="field narrow">{tx('Contact email')} <input bind:value={email} name="email" type="email" autocomplete="email" spellcheck="false" placeholder="you@example.com" aria-invalid={emailProblem ? 'true' : undefined} aria-describedby={emailProblem ? 'off-email-problem' : undefined} />
            </label>
            <p class="problem" id="off-email-problem" role="alert">{#if emailProblem}<Icon name="warn" size={14} />{emailProblem}{/if}</p>
            <div class="row">
              <button class="btn primary" disabled={email.trim() === i.off_email}>{tx('Save email')}</button>
              <button type="button" class="btn" disabled={!i.off_email} onclick={() => saveEmail('')}>{tx('Remove email')}</button>
            </div>
          </form>
        {:else if tab === 'agent' && !api.noDesktop}
          <h2>{tx('Send recipes from an AI agent')}</h2>
          <p class="lead">{tx('Ask your AI agent (Claude, ChatGPT, Gemini, Copilot or another) for a recipe, then say “save it to Tiffin”. The agent drops it in a folder this app watches, and it shows up for a quick review within seconds.')}</p>
          <ol class="steps">
            <li class:done={i.inbox_ready}>
              <span class="n">{#if i.inbox_ready}<Icon name="check" size={14} />{:else}1{/if}</span>
              <div>
                <strong>{tx('Set up the inbox')}</strong>
                <div class="row">
                  <button class="btn" class:primary={!i.inbox_ready} onclick={() => run('', api.setupInbox)}>{i.inbox_ready ? tx('Set Up Again') : tx('Set Up Inbox')}</button>
                  {#if i.inbox_ready}<button class="btn" onclick={() => api.openFolder('inbox').catch((e) => onerror(String(e)))}>{tx('Open Folder')}</button>{/if}
                </div>
                <code class="path">{i.inbox_dir}</code>
              </div>
            </li>
            <li>
              <span class="n">2</span>
              <div>
                <strong>{tx('Tell your agent how to reach it')}</strong>
                <div class="row"><button class="btn" class:primary={i.inbox_ready} onclick={copyInstructions}>{tx('Copy Instructions for Your Agent')}</button></div>
                <ul class="how">
                  <li><b>{tx('Coding agents that work on your files')}</b> {tx('(Claude Code, Codex, Gemini CLI, GitHub Copilot, Cursor and others): paste them into a chat, or into the agent’s instructions file (such as CLAUDE.md or AGENTS.md) so it always knows. The agent writes the file itself.')}</li>
                  <li><b>{tx('Desktop chat apps')}</b> {tx('(Claude, ChatGPT and others): turn on file access (for example a Filesystem connector or MCP server), allow the inbox folder, then paste the instructions into a project or chat.')}</li>
                  <li><Tx msg={'{who} can’t reach your computer: ask for the recipe as JSON, copy the reply, and paste it on the Browser page.'}>{#snippet who()}<b>{tx('Chat on the web or phone')}</b>{/snippet}</Tx></li>
                </ul>
              </div>
            </li>
            <li>
              <span class="n">3</span>
              <div><strong>{tx('Ask for a recipe')}</strong><p class="fine">{tx('For example: “Find me a good weeknight chili and save it to Tiffin.” Keep Tiffin open: the recipe opens for review, and duplicates are merged.')}</p></div>
            </li>
          </ol>
          <details><summary>{tx('What the instructions say')}</summary><pre class="selectable">{i.instructions}</pre></details>
        {:else if tab === 'appearance'}
          <h2>{tx('Choose how Tiffin looks')}</h2>
          <p class="lead">{api.noDesktop ? tx('Follow System switches between light and dark with your device. Your choice is kept {where}.', { where: api.isWeb ? tx('in this browser') : tx('on this device') }) : tx('Follow Windows switches between light and dark when Windows does. Your choice is kept on this computer.')}</p>
          <div class="row">
            <Segmented label={tx('Appearance')} options={['system', 'light', 'dark'] as Theme[]} value={look.choice} onchange={(t) => chooseTheme(t)}>
              {#snippet item(t)}{looks[t]}{/snippet}
            </Segmented>
          </div>
          <!-- the page restyles as you pick, so each choice previews itself; Device leaves the phone's own text size alone -->
          <h2 class="sub">{tx('Text size')}</h2>
          <div class="row">
            <Segmented label={tx('Text size')} options={textSizes} value={text.size} onchange={chooseTextSize}>
              {#snippet item(s)}{sizeNames[s]}{/snippet}
            </Segmented>
          </div>
          <h2 class="sub">{tx('Text weight')}</h2>
          <div class="row">
            <Segmented label={tx('Text weight')} options={textWeights} value={text.weight} onchange={chooseTextWeight}>
              {#snippet item(w)}{weightNames[w]}{/snippet}
            </Segmented>
          </div>
          <h2 class="sub">{tx('Language')}</h2>
          <p class="fine">{tx('Menus, buttons and messages only: your recipes, foods and notes stay as you wrote them. Translations are machine-made and may have mistakes.')}</p>
          <div class="row">
            <div class="field">
              <select aria-label={tx('Language')} value={ui.choice} onchange={pickLanguage}>
                <option value={DEVICE}>{tx('Follow device')}</option>
                {#each languages as l (l.code)}<option value={l.code} lang={l.fmt}>{l.name}</option>{/each}
              </select>
            </div>
          </div>
        {:else}
          <div class="about-logo"><Logo width={160} /></div>
          <h2 class="about-h">{tx('Tiffin {version}', { version: i.version })}</h2>
          {#if api.isWeb}
            <p class="lead">{tx('Your library and food diary live in this browser’s private storage on your device. If you sign in to sync, an encrypted copy that only your devices can read is kept on Tiffin’s sync service. Snapshots are kept automatically, and you can download a full backup file anytime.')}</p>
            <div class="row">
              <a class="btn" href="/privacy/" target="_blank" rel="noopener">{tx('Read Privacy Policy')} <Icon name="out" size={13} /></a>
            </div>
            {#if canInstall || installingApp || installNote}
              <h2 class="sub">{tx('Install app')}</h2>
              <div class="stack">
                {#if canInstall || installingApp}
                  <p class="lead">{tx('Install Tiffin on this device for offline access and its own app window.')}</p>
                  <div class="row">
                    <button type="button" class="btn primary" aria-busy={installingApp} aria-disabled={installingApp} onclick={installWebApp}>
                      {installingApp ? tx('Installing…') : tx('Install Tiffin')}
                    </button>
                  </div>
                {/if}
                <p class="fine" role="status">{installNote}</p>
              </div>
            {/if}
            <h2 class="sub">{tx('Desktop app')}</h2>
            <p class="lead"><Tx msg={'Prefer a native Windows app with folder sync, label OCR, and an inbox AI agents can send recipes to? Move your library between desktop and web anytime with a {file} backup file.'}>{#snippet file()}<code>.recipebox</code>{/snippet}</Tx></p>
            <div class="row">
              <a class="btn" href="https://github.com/iamaharsh/Tiffin/releases/latest" target="_blank" rel="noopener noreferrer">{tx('Download for Windows')} <Icon name="out" size={13} /></a>
            </div>
          {:else}
            <p class="lead">{api.isMobile ? tx('A snapshot is taken whenever a new version first opens your library, so updating keeps your recipes, favorites and collections. Removing the app from the phone deletes them.') : tx('Your library lives outside the program folder, and a snapshot is taken whenever a new version first opens it, so updates and reinstalls can’t remove your recipes, favorites or collections.')}</p>
            <h2 class="sub">{tx('Tiffin on the web')}</h2>
            <p class="lead"><Tx msg={'Use Tiffin in any modern browser at {site} — same offline rules, kept privately in browser storage, and compatible with your {file} backups.'}>{#snippet site()}<code>tiffin.fyi</code>{/snippet}{#snippet file()}<code>.recipebox</code>{/snippet}</Tx></p>
            <div class="row">
              <button type="button" class="btn" onclick={() => api.openLink('https://tiffin.fyi').catch((e) => onerror(String(e)))}>{tx('Open tiffin.fyi')} <Icon name="out" size={13} /></button>
              <button type="button" class="btn ghost" onclick={() => api.openLink('https://tiffin.fyi/privacy/').catch((e) => onerror(String(e)))}>{tx('Privacy policy')} <Icon name="out" size={13} /></button>
            </div>
            {#if !api.isMobile}
            <h2 class="sub">{tx('Updates')}</h2>
            <div class="upd" role="status">
              {#if update.status === 'checking'}
                <p class="st"><span class="spin"><Icon name="refresh" size={16} /></span> {tx('Checking for updates…')}</p>
              {:else if update.status === 'current'}
                <p class="st ok"><Icon name="check" size={16} /> {tx('Tiffin {version} is up to date.', { version: i.version })}</p>
                <p class="fine soft">{tx('Checked {checked}.', { checked: update.checked })}</p>
              {:else if update.status === 'checkfailed'}
                <p class="st bad" role="alert"><Icon name="warn" size={16} /> {tx('Couldn’t check for updates: {reason}.', { reason: update.reason })}</p>
              {:else if update.status === 'available'}
                <p class="st acc"><Icon name="refresh" size={16} /> {tx('Tiffin {version} is available.', { version: update.info?.version })}</p>
                {#if update.unsaved}<p class="fine">{tx('Finish your edit to install.')}</p>{/if}
              {:else if update.status === 'installing'}
                <p class="st"><span class="spin"><Icon name="refresh" size={16} /></span> {tx('Backing up your library, then installing Tiffin {version}. Tiffin restarts when it’s done.', { version: update.info?.version })}</p>
              {:else if update.status === 'failed'}
                <p class="st bad" role="alert"><Icon name="warn" size={16} /> {tx('Update couldn’t install: {reason}.', { reason: update.reason })}</p>
              {:else}
                <p class="st">{tx('Tiffin {version} is installed.', { version: i.version })}</p>
              {/if}
            </div>
            <div class="row">
              {#if update.status === 'checkfailed'}
                <button class="btn" onclick={() => checkForUpdate(true)}>{tx('Try again')}</button>
              {:else if update.status === 'available'}
                <button class="btn" onclick={() => (update.whatsNew = true)}>{tx('What’s new')}</button>
                <button class="btn primary" aria-disabled={update.unsaved} onclick={installUpdate}>{tx('Install and restart')}</button>
              {:else if update.status === 'failed'}
                <button class="btn" onclick={installUpdate}>{tx('Try again')}</button>
                <button class="btn ghost" onclick={downloadByHand}>{tx('Download it yourself')} <Icon name="out" size={13} /></button>
              {:else if update.status === 'installing'}
                <!-- no buttons while the installer runs -->
              {:else}
                <button class="btn" disabled={update.status === 'checking'} onclick={() => checkForUpdate(true)}>{tx('Check for updates')}</button>
              {/if}
            </div>
            {:else}
              <!-- a phone can't install its own update: Play does it for a Play install; a copy from a file is replaced by a newer .apk, which Android spots and updates in place. A phone backup lives in the app's private folder and goes with an uninstall, so the conflict note must not tell anyone to remove the app first (HANDOFF: getting a backup out is not designed yet) -->
              <h2 class="sub">{tx('Updates')}</h2>
              <p class="lead"><Tx msg={'Installed from Google Play? Play updates Tiffin for you. For a copy installed from a file, open the newest {apk} on the release page: Android finds the copy you already have, updates it and keeps your recipes.'}>{#snippet apk()}<code>.apk</code>{/snippet}</Tx></p>
              <div class="row">
                <button type="button" class="btn" onclick={() => api.openLink('https://github.com/iamaharsh/Tiffin/releases/latest').catch((e) => onerror(String(e)))}>{tx('Get the Latest Version')} <Icon name="out" size={13} /></button>
              </div>
              <p class="fine">{tx('If Android says the new copy conflicts with the one you have, the two were signed differently and can’t update each other. Removing the old one also deletes its recipes and any backup made on the phone, because a phone backup stays inside the app. Only do it once your recipes show up on another device (Settings › Sync).')}</p>
            {/if}
          {/if}
          <h2 class="sub">{tx('Data sources')}</h2>
          <p class="lead">{tx('Food, nutrient and activity data in Tiffin comes from these sources, credited as each one asks.')}</p>
          <ul class="sources">
            {#each i.sources as s (s.name)}
              <li>
                <strong>{s.name}</strong>
                <span class="fine">{s.used_for}</span>
                <span class="fine">{s.licence}</span>
                <span class="fine credit selectable">{s.credit}{#if !s.credit.includes(s.link)} <code>{s.link}</code>{/if}</span>
              </li>
            {/each}
          </ul>
          <h2 class="sub">{tx('Tidy up')}</h2>
          <p class="lead">{tx('Find recipes saved more than once (same web address, or the same name and ingredients) and merge each into its older copy. Nothing is lost: missing details are filled in from the copy, and a snapshot goes to Version History first.')}</p>
          <div class="row"><button class="btn" disabled={busy === 'merge'} onclick={() => run('merge', api.mergeDuplicates, onchanged)}>{busy === 'merge' ? tx('Merging…') : tx('Find & Merge Duplicates')}</button></div>
          <h2 class="sub">{tx('Self-tests')}</h2>
          <p class="lead">{tx('The checks run before each release: timers, step-by-step mode, video links, every site import rule, the ingredient reader and data safety. They use sample recipes, so your library isn’t touched.')}</p>
          <div class="row"><button class="btn" disabled={busy === 'tests'} onclick={() => run('tests', async () => { checks = await api.selfTests(); const bad = checks.filter((c) => !c.passed).length; return bad ? tx('{bad} of {total} checks failed', { bad, total: checks.length }) : tx('All {total} checks passed', { total: checks.length }); })}>{busy === 'tests' ? tx('Running…') : tx('Run Self-Tests')}</button></div>
          {#if checks}
            <div class="table" role="table" aria-label={tx('Self-test results')}>
              {#each checks as c, n (n)}
                <div class="tr check-row" role="row">
                  <span role="cell" class="res" class:bad={!c.passed}><Icon name={c.passed ? 'check' : 'warn'} size={14} />{c.passed ? tx('Pass') : tx('Fail')}</span>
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
          <span role="cell" class="num">{tx('{recipes} recipes', { recipes: v.recipes })}{#if kind === 'history'}{tx(', {favorites} favorites', { favorites: v.favorites })}{/if}{#if v.has_diary}<em>{tx('diary included')}</em>{/if}</span>
          <button class="btn small" aria-label="{kind === 'history' ? tx('Roll Back') : tx('Restore')} {v.when}" onclick={() => (confirm = { kind, path: v.path, text: null, label: kind === 'history' ? tx('the version from {when}', { when: v.when }) : tx('the backup from {when}', { when: v.when }), diary: v.has_diary }, scope = 'recipes')}>{kind === 'history' ? tx('Roll Back') : tx('Restore')}</button>
        </div>
      {/each}
    </div>
  {:else}
    <p class="fine">{kind === 'history' ? tx('No snapshots yet.') : tx('No backups found yet.')}</p>
  {/if}
{/snippet}

{#if confirm}
  {@const c = confirm}
  <Dialog title={c.kind === 'history' ? tx('Roll Back Library?') : tx('Restore Library?')} onclose={() => (confirm = null)}>
    {#if c.kind === 'backup' && c.diary}
      <p style="margin:0;color:var(--ink)">{tx('Restore {label}. What should come back?', { label: c.label })}</p>
      <div class="opts" role="radiogroup" aria-label={tx('What to restore')}>
        <label class="check opt"><input type="radio" name="scope" value="recipes" bind:group={scope} /> <span><b>{tx('Recipes and library only')}</b><span class="fine">{tx('Recipes, photos, meal plan, pantry and settings. Your food diary, exercise and body data {where} are not touched.', { where: api.isWeb ? tx('in this browser') : tx('on this device') })}</span></span></label>
        <label class="check opt"><input type="radio" name="scope" value="everything" bind:group={scope} /> <span><b>{tx('Everything, including the food diary')}</b><span class="fine">{tx('Also replaces your diary, exercise, body measurements and profile with the ones in this backup. Your current diary is kept first, so you can switch back.')}</span></span></label>
      </div>
      <p class="fine">{tx('Your current library is saved to Version History first, so you can switch back.')}</p>
    {:else if c.kind === 'backup'}
      <p style="margin:0;color:var(--ink)">{tx('Replace your library with {label}?', { label: c.label })}</p>
      <p class="fine">{tx('Your current library is saved to Version History first, so you can switch back.')}</p>
      <p class="fine">{tx('This backup was made before the food diary existed, so your diary stays as it is.')}</p>
    {:else}
      <p style="margin:0;color:var(--ink)">{tx('Replace your library with {label}?', { label: c.label })}</p>
      <p class="fine">{tx('Your current library is saved to Version History first, so you can switch back.')}</p>
    {/if}
    {#snippet actions()}
      {#if c.kind === 'history'}
        <button class="btn" onclick={() => (confirm = null)}>{tx('Cancel')}</button>
        <button class="btn primary" onclick={doRestore}>{tx('Roll Back')}</button>
      {:else}
        <button class="btn" onclick={() => (confirm = null)}>{tx('Keep Current Library')}</button>
        <button class="btn primary" onclick={doRestore}>{c.diary && scope === 'everything' ? tx('Restore Everything') : tx('Restore Recipes')}</button>
      {/if}
    {/snippet}
  </Dialog>
{/if}

{#if askErase}
  <Dialog title={tx('Delete All Health Data?')} onclose={() => (askErase = false)}>
    {#if api.isWeb}
      <p style="margin:0;color:var(--ink)">{tx('Your food diary, exercise, body measurements and profile are deleted from this browser, with their snapshots, and taken out of backups kept in this browser (files you already downloaded aren’t affected).')}</p>
    {:else}
      <p style="margin:0;color:var(--ink)"><Tx msg={'Your food diary, exercise, body measurements and profile are deleted from this device, with their snapshots, and taken out of every backup in {folder}.'}>{#snippet folder()}<code>{info?.backups_dir}</code>{/snippet}</Tx></p>
    {/if}
    {#if cloud.account}<p class="fine">{tx('You’re signed in to sync, so it’s also deleted from your sync account and from each of your other devices the next time it syncs.')}</p>{/if}
    <p class="fine">{tx('This can’t be undone. Recipes, photos, My Foods and settings stay, in the library and in the backups.')}</p>
    {#snippet actions()}
      <button class="btn" onclick={() => (askErase = false)}>{tx('Cancel')}</button>
      <button class="btn danger" onclick={() => { askErase = false; run('erase', api.deleteHealthData, () => { onchanged(); api.backups().then((l) => (list = l), (e) => onerror(String(e))); syncNow(); }); }}>{tx('Delete Health Data')}</button>
    {/snippet}
  </Dialog>
{/if}

{#if askDeleteAccount}
  <Dialog title={tx('Delete Your Sync Account?')} onclose={() => (askDeleteAccount = false)}>
    <p style="margin:0;color:var(--ink)"><Tx msg={'Everything {email} keeps on the sync service is deleted, and every device is signed out.'}>{#snippet email()}<strong>{cloud.account?.email ?? unlocking?.email}</strong>{/snippet}</Tx></p>
    <p class="fine">{tx('Recipes, photos and your diary stay on each device. Signing in again starts a new sync account with a new recovery key.')}</p>
    {#snippet actions()}
      <button class="btn" onclick={() => (askDeleteAccount = false)}>{tx('Cancel')}</button>
      <button class="btn danger" onclick={removeAccount}>{tx('Delete Account')}</button>
    {/snippet}
  </Dialog>
{/if}

<style>
  .settings { display: flex; min-height: 100%; }
  .tabs { position: sticky; top: 0; align-self: flex-start; width: 230px; flex: none; height: 100dvh; padding: 22px 10px; border-inline-end: 1px solid var(--rule); display: flex; flex-direction: column; gap: 2px; }
  h1 { margin: 0 10px 14px; font: var(--w-bold) 1.625rem var(--font-display); letter-spacing: -0.02em; }
  .tab { display: flex; align-items: center; gap: 10px; min-height: 34px; padding: 0 10px; border-radius: 9px; text-align: start; font-weight: var(--w-med); transition: background-color 120ms ease-out; }
  .tab:hover { background: var(--sidebar-hover); }
  .tab.sel { background: var(--accent); color: #fff; }
  .ti { display: grid; place-items: center; width: 20px; color: var(--ink-2); }
  .tab.sel .ti { color: #fff; }
  .list { display: flex; flex-direction: column; gap: 2px; }
  .name { flex: 1; min-width: 0; }
  .go { display: none; }
  /* phone: the bar over an open pane, back to the list */
  .bar { position: sticky; top: 0; z-index: 2; padding: calc(4px + env(safe-area-inset-top)) max(6px, env(safe-area-inset-right)) 4px max(6px, env(safe-area-inset-left)); background: var(--page); border-bottom: 1px solid var(--rule); }
  .back { display: inline-flex; align-items: center; gap: 2px; min-height: 44px; padding: 0 14px; padding-inline-start: 8px; border-radius: 10px; color: var(--accent-text); font-size: 1rem; font-weight: var(--w-med); }
  .back:active { background: var(--accent-wash); }
  .pane { flex: 1; min-width: 0; max-width: 760px; padding: 28px 36px 64px; display: flex; flex-direction: column; gap: 14px; }
  h2 { margin: 0; font: var(--w-bold) 1.3125rem var(--font-display); letter-spacing: -0.012em; }
  h2.sub { margin-top: 18px; }
  .about-logo { margin-bottom: 32px; }
  .about-h { font-weight: var(--w-semi); line-height: 1.2; }
  .upd { display: flex; flex-direction: column; gap: 4px; }
  .st { margin: 0; display: flex; align-items: center; gap: 8px; color: var(--ink); }
  .st.ok { color: var(--olive-text); }
  .st.bad { color: var(--warn); }
  .st.acc { color: var(--accent-text); }
  .soft { color: var(--ink-3); }
  [aria-disabled='true'] { opacity: 0.5; cursor: default; }
  .spin { display: inline-flex; color: var(--ink-2); }
  @media (prefers-reduced-motion: no-preference) { .spin { animation: turn 1s linear infinite; } }
  @keyframes turn { to { transform: rotate(360deg); } }
  .lead { margin: 0; color: var(--ink-2); max-width: 66ch; }
  .fine { margin: 0; font-size: 0.8125rem; color: var(--ink-2); }
  .sources { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 14px; max-width: 66ch; }
  .sources li { display: flex; flex-direction: column; gap: 2px; }
  .sources strong { font-weight: var(--w-semi); }
  .credit { font-style: italic; }
  .note { display: flex; flex-direction: column; gap: 6px; padding: 16px; border-radius: 12px; background: var(--well); }
  .note p { margin: 0; color: var(--ink-2); }
  .note .st { color: var(--ink); }
  .note .st.ok { color: var(--olive-text); }
  .note .st.bad { color: var(--warn); }
  .note .row { margin-top: 4px; }
  .note .btn { background: var(--card); box-shadow: inset 0 0 0 1px var(--rule-strong); }
  .note .btn:hover { background: var(--page); }
  .opts { display: flex; flex-direction: column; gap: 12px; }
  .check.opt { align-items: flex-start; }
  .check.opt > span { display: flex; flex-direction: column; gap: 2px; }
  .check.opt input { margin-top: 2px; }
  code { font-size: 0.78125rem; padding: 1px 5px; border-radius: 5px; background: var(--well); overflow-wrap: anywhere; -webkit-user-select: text; user-select: text; }
  .stack { display: flex; flex-direction: column; gap: 10px; }
  /* the recovery key is copied by hand onto paper: big and monospaced, and on a narrow screen it wraps only at a dash */
  .key { align-self: flex-start; padding: 10px 14px; font: var(--w-semi) 1.1875rem/1.4 ui-monospace, 'Cascadia Mono', Consolas, monospace; letter-spacing: 0.06em; overflow-wrap: normal; color: var(--ink); background: var(--card); }
  .field .key-in { font-family: ui-monospace, 'Cascadia Mono', Consolas, monospace; text-transform: uppercase; letter-spacing: 0.04em; max-width: 520px; }
  .field .key-in::placeholder { text-transform: none; }
  .link { padding: 0; font: inherit; color: var(--accent-text); text-decoration: underline; text-underline-offset: 2px; }
  .link:disabled { opacity: 0.55; }
  .field .code-in { max-width: 160px; font-size: 1.1875rem; letter-spacing: 0.3em; font-variant-numeric: tabular-nums; }
  .problem { display: flex; align-items: flex-start; gap: 6px; min-height: 18px; margin: 0; font-size: 0.78125rem; color: var(--warn); }
  .problem :global(svg) { flex: none; margin-top: 1px; }
  .row { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; }
  .field { display: flex; flex-direction: column; gap: 5px; font-size: 0.78125rem; color: var(--ink-2); }
  .field.narrow { max-width: 320px; }
  .field input, .field select {
    min-height: 36px; padding: 0 10px; border: 0; border-radius: 9px; background: var(--well); box-shadow: inset 0 0 0 1px var(--rule);
    color: var(--ink); font: inherit; font-size: 0.875rem; outline: none; -webkit-user-select: text; user-select: text;
  }
  .field input:focus, .field select:focus { background: var(--card); box-shadow: 0 0 0 3px var(--focus), inset 0 0 0 1px var(--accent); }
  .field input::placeholder { color: var(--ink-3); }
  .field select option { color: #1f1b18; background: #fff; }
  .two { display: grid; grid-template-columns: 1fr 2fr; gap: 12px; }
  .chips { display: flex; gap: 6px; }
  .chip { min-height: 28px; padding: 0 12px; border-radius: 14px; font-size: 0.8125rem; color: var(--accent-text); background: var(--accent-wash); }
  .chip:hover { filter: brightness(0.97); }
  .check { display: flex; align-items: flex-start; gap: 9px; font-size: 0.875rem; }
  .check input { accent-color: var(--accent); width: 16px; height: 16px; margin: 2px 0 0; flex: none; }
  .btn { display: inline-flex; align-items: center; gap: 6px; min-height: 34px; padding: 0 16px; border-radius: 9px; font-size: 0.875rem; font-weight: var(--w-med); color: var(--ink); text-decoration: none; background: var(--well); box-shadow: inset 0 0 0 1px var(--rule); transition: background-color 120ms ease-out, transform 100ms ease-out; }
  .btn:hover:not(:disabled):not([aria-disabled='true']) { background: var(--rule); }
  .btn:active:not(:disabled):not([aria-disabled='true']) { transform: scale(0.97); }
  .btn:disabled { opacity: 0.55; }
  .btn.primary { color: #fff; background: var(--accent); box-shadow: inset 0 -1px 0 rgba(0, 0, 0, 0.15); }
  .btn.primary:hover:not(:disabled):not([aria-disabled='true']) { background: var(--accent-press); }
  .btn.danger { color: var(--on-heart); background: var(--heart); box-shadow: none; }
  .btn.danger:hover:not(:disabled) { background: var(--heart); filter: brightness(0.94); }
  .btn.ghost { background: none; box-shadow: none; color: var(--accent-text); }
  .btn.small { min-height: 28px; padding: 0 12px; font-size: 0.8125rem; }
  .table { border-radius: 12px; overflow: hidden; box-shadow: inset 0 0 0 1px var(--rule); }
  .tr { display: grid; grid-template-columns: 1.4fr 1fr auto; gap: 12px; align-items: center; padding: 9px 14px; border-top: 1px solid var(--rule); font-size: 0.84375rem; }
  .tr:first-child { border-top: 0; }
  .tr span { display: flex; flex-direction: column; min-width: 0; }
  .tr strong { font-weight: var(--w-semi); }
  .tr em { font-style: normal; font-size: 0.78125rem; color: var(--ink-2); }
  .tr.now { background: var(--accent-wash); }
  .cur { font-size: 0.78125rem; color: var(--accent-text); text-align: end; }
  .steps { list-style: none; margin: 4px 0 0; padding: 0; display: flex; flex-direction: column; gap: 18px; }
  .steps > li { display: flex; gap: 14px; }
  .steps > li > div { display: flex; flex-direction: column; gap: 8px; min-width: 0; }
  .n { display: grid; place-items: center; width: 26px; height: 26px; border-radius: 50%; flex: none; font: var(--w-semi) 0.9375rem var(--font-label); box-shadow: inset 0 0 0 1.5px var(--ink-3); }
  .done .n { color: #fff; background: var(--ok); box-shadow: none; }
  .path { align-self: flex-start; }
  .how { margin: 0; padding-inline-start: 18px; font-size: 0.84375rem; color: var(--ink-2); display: flex; flex-direction: column; gap: 4px; }
  .how b { color: var(--ink); font-weight: var(--w-semi); }
  details { margin-top: 6px; }
  summary { font-size: 0.84375rem; color: var(--accent-text); }
  pre { max-height: 300px; overflow: auto; padding: 12px; border-radius: 10px; background: var(--well); font-size: 0.75rem; white-space: pre-wrap; }
  .check-row em { overflow-wrap: anywhere; }
  .check-row { grid-template-columns: 70px 1fr; }
  .res { flex-direction: row !important; align-items: center; gap: 5px; color: var(--ok); font-weight: var(--w-semi); }
  .res.bad { color: var(--heart); }
  /* a fingertip: these scoped rules outrank app.css's touch sizes, so the sizes are set again here (before the phone rules, which size the list rows) */
  @media (pointer: coarse) {
    .tab { min-height: 44px; }
    .btn, .btn.small, .chip { min-height: 44px; }
    .field input, .field select { min-height: 44px; font-size: max(16px, 1rem); }
    .check:not(.opt) { min-height: 44px; align-items: center; }
    .check:not(.opt) input { margin: 0; }
    .settings :global(.seg button) { min-height: 44px; }
  }
  @media (max-width: 900px) {
    .tabs { width: 190px; }
    .pane { padding: 22px 20px 48px; }
    .two { grid-template-columns: 1fr; }
  }
  /* phone: the sections are a list, and one tap opens a pane under a bar that goes back */
  @media (max-width: 720px) {
    .settings { flex-direction: column; }
    .tabs { position: static; align-self: stretch; width: auto; height: auto; padding: calc(18px + env(safe-area-inset-top)) max(16px, env(safe-area-inset-right)) 24px max(16px, env(safe-area-inset-left)); border-inline-end: 0; }
    .detail .tabs { display: none; }
    h1 { margin: 0 4px 14px; }
    .list { gap: 0; overflow: hidden; border-radius: 14px; background: var(--card); box-shadow: inset 0 0 0 1px var(--rule); }
    .tab { min-height: 56px; padding: 8px 14px; gap: 14px; border-radius: 0; font-size: 1rem; }
    .tab + .tab { border-top: 1px solid var(--rule); }
    .tab:hover { background: none; }
    .tab:active { background: var(--well); }
    .tab:focus-visible { outline-offset: -3px; }
    .ti { width: 34px; height: 34px; border-radius: 10px; color: var(--accent-text); background: var(--accent-wash); }
    .go { display: grid; color: var(--ink-3); }
    .pane { padding: 18px max(16px, env(safe-area-inset-right)) 32px max(16px, env(safe-area-inset-left)); }
    .chips { flex-wrap: wrap; }
    /* a saved version: when and what on the left, the button on the right (three columns left the counts wrapping beside it) */
    .tr:not(.check-row) { grid-template-columns: 1fr auto; row-gap: 2px; }
    .tr:not(.check-row) > .num { grid-column: 1; grid-row: 2; }
    .tr:not(.check-row) > :last-child { grid-column: 2; grid-row: 1 / span 2; }
  }
</style>
