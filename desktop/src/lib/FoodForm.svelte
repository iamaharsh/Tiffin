<script lang="ts">
  import { tx } from './i18n.svelte';
  import { tick, untrack } from 'svelte';
  import Dialog from './Dialog.svelte';
  import Icon from './Icon.svelte';
  import OffEmailDialog from './OffEmailDialog.svelte';
  import * as api from './api';
  import type { FoodPreview, MyFood, Nutrients } from './api';

  // The My Food form. A box left empty is unknown, not 0: its key is simply left out of what is sent.
  // What blocks a save is decided by the crate (foods::check_food, carried by api.foodPreview); the form only shows its answer.
  let { food, onsaved, onclose, onerror, ondelete }: {
    food: MyFood;
    /** `sent`: what to add to the "Saved" note when the food was also sent to Tiffin (empty when it wasn't) */
    onsaved: (f: MyFood, sent?: string) => void;
    onclose: () => void;
    onerror: (m: string) => void;
    /** called after the food was deleted (the form's Delete Food, once confirmed) */
    ondelete?: (f: MyFood) => void;
  } = $props();

  type Num = number | null | undefined;
  type Draft = Omit<MyFood, 'serving_g' | 'serving_ml' | 'piece_g' | 'per_serving'> & { serving_g: Num; serving_ml: Num; piece_g: Num; per_serving: Nutrients };
  const boxes: [keyof Nutrients, string, boolean][] = $derived([
    ['calories', tx('Calories'), true], ['protein_g', tx('Protein (g)'), false], ['carbs_g', tx('Carbs (g)'), false], ['fat_g', tx('Fat (g)'), false],
    ['fiber_g', tx('Fiber (g)'), false], ['sugar_g', tx('Sugar (g)'), false], ['sodium_mg', tx('Sodium (mg)'), false],
  ]);

  const pos = (n: number) => (n > 0 ? n : undefined);
  const toDraft = (f: MyFood): Draft => ({ ...f, serving_g: pos(f.serving_g), serving_ml: pos(f.serving_ml), piece_g: pos(f.piece_g), per_serving: { ...f.per_serving } });
  /** What gets sent: an empty box is a missing key, never 0. */
  function payload(d: Draft): MyFood {
    const per: Nutrients = {};
    for (const [k] of boxes) if (typeof d.per_serving[k] === 'number') per[k] = d.per_serving[k];
    const g = (v: Num) => (typeof v === 'number' ? v : 0); // the three plain numbers have no "unknown"; 0 means none
    return { ...d, serving_g: g(d.serving_g), serving_ml: g(d.serving_ml), piece_g: g(d.piece_g), per_serving: per };
  }

  let draft: Draft = $state(untrack(() => toDraft(food)));
  let lookup = $state('');
  let busy = $state(false);
  let saving = false;
  /** what the last link/barcode/photo filled in; warn = check something by hand */
  let labelNote: { text: string; warn: boolean } | null = $state(null);
  let labelFile: HTMLInputElement | undefined = $state();
  let formEl: HTMLFormElement | undefined = $state();
  let preview = $state<FoodPreview | null>(null);
  /** the crate's problem shows only after Save Food was pressed once */
  let attempted = $state(false);
  const problem = $derived(attempted ? (preview?.problem ?? null) : null);
  let seq = 0;
  let askDiscard = $state(false);
  let askDelete = $state(false);
  /** the box at the end of the form: also send this food to Tiffin once it is saved (only for the person's own numbers, see api.sendable) */
  let send = $state(false);
  let sending = $state(false);
  const offerSend = $derived(api.sendable(draft));
  /** a barcode lookup needs a contact email first; the lookup is kept to run again once it is saved */
  let askEmail: (() => Promise<api.LabelGuess>) | null = $state(null);
  const start = untrack(() => JSON.stringify(payload(draft)));
  const dirty = $derived(JSON.stringify(payload(draft)) !== start);

  // the crate works out per 100 g, the two warnings and the problem; the form shows what it returns
  async function ask(body: MyFood) {
    const mine = ++seq; // a slower older answer never replaces a newer one
    const p = await api.foodPreview(body).catch(() => null); // the preview is optional; without it the form shows the fallback line
    if (mine === seq) preview = p;
  }
  $effect(() => {
    const body = payload(draft);
    untrack(() => ask(body));
  });

  /** Esc and the backdrop ask first when something was typed; the Discard Changes button is its own confirmation. */
  function requestClose() {
    if (dirty) askDiscard = true;
    else onclose();
  }
  async function remove() {
    askDelete = false;
    try {
      await api.deleteMyFood(food.id);
      ondelete?.(food);
    } catch (e) {
      onerror(String(e));
    }
  }

  /** Pressing Save Food: the crate's answer first, then the save (the command checks again). */
  async function save() {
    if (saving) return;
    saving = true;
    try {
      const body = payload(draft);
      const p = await api.foodPreview(body);
      // the crate decides what blocks a save; the form only shows its answer
      ++seq;
      preview = p;
      if (p.problem) {
        attempted = true;
        await tick();
        formEl?.querySelector<HTMLElement>(`[name="${p.problem.field}"]`)?.focus();
        return;
      }
      await api.saveMyFood(body);
      // the food is saved: sending it only adds a line to the note, and can neither undo the save nor hold it back
      let sent = '';
      if (send && offerSend) {
        sending = true;
        sent = (await api.suggestFood(body).catch(() => null)) === 'sent' ? tx('Sent to Tiffin too.') : tx('It couldn’t be sent to Tiffin just now.');
      }
      onsaved(body, sent);
    } catch (e) {
      onerror(String(e));
    } finally {
      saving = false;
      sending = false;
    }
  }

  /** Fill the form from a product link, a barcode or a label photo. */
  /** `byLookup`: the numbers came from a barcode or link, so the food's barcode becomes that one (or none); a label photo keeps it */
  async function fill(job: () => Promise<api.LabelGuess>, byLookup = false, note = tx('Looking it up…')): Promise<api.LabelGuess | null> {
    labelNote = { text: note, warn: false };
    busy = true;
    try {
      const g = await job();
      if (!draft.name.trim()) draft.name = g.food.name;
      draft.serving = g.food.serving;
      if (g.food.serving_g > 0) draft.serving_g = g.food.serving_g;
      draft.serving_ml = pos(g.food.serving_ml);
      draft.per_serving = { ...g.food.per_serving };
      draft.source = g.source;
      // numbers from a lookup belong to its barcode (none for a link), never to the one the food had
      if (byLookup) draft.barcode = g.food.barcode;
      let text = tx('Filled in from {source}. Check the numbers against the label, then Save Food.', { source: g.source });
      if (g.missing.length) text += ' ' + tx('Not found: {names} (left blank).', { names: g.missing.join(', ') });
      if (g.food.serving_g <= 0) text += ' ' + tx('Type in the serving’s weight in grams.');
      for (const c of g.check) text += ` ${c}`;
      labelNote = { text, warn: g.missing.length > 0 || g.food.serving_g <= 0 || g.check.length > 0 };
      return g;
    } catch (e) {
      if (String(e) === api.NEEDS_EMAIL) {
        labelNote = null; // nothing was sent
        askEmail = job;
      } else labelNote = { text: String(e), warn: true };
    } finally {
      busy = false;
    }
    return null;
  }
  const complete = (g: api.LabelGuess | null) => !!g && g.complete !== false;
  async function labelPhoto(e: Event) {
    const file = (e.currentTarget as HTMLInputElement).files?.[0];
    (e.currentTarget as HTMLInputElement).value = '';
    if (!file) return;
    const quick = await fill(() => api.labelPhoto(file));
    // the quick reading is on screen already; if it left something out, a slower reader (if installed) tries again and replaces it only if better
    if (complete(quick) || !(await api.labelReaderReady())) return;
    const careful = await fill(() => api.labelPhotoCareful(file), false, tx('Reading more carefully…'));
    // the careful reader failed or found less: put the quick reading back
    if (quick && (!careful || careful.missing.length > quick.missing.length)) await fill(() => Promise.resolve(quick));
  }

  /** aria attributes for the box the crate named */
  const bad = (field: string) => (problem?.field === field ? ({ 'aria-invalid': 'true', 'aria-describedby': 'ff-err' } as const) : {});
</script>

{#snippet err(field: string)}
  {#if problem?.field === field}<p class="fine warn err" id="ff-err"><Icon name="warn" size={14} />{problem.message}</p>{/if}
{/snippet}

<Dialog wide title={food.id ? tx('Edit Food') : tx('Add a Food')} onclose={requestClose}>
  <!-- the fields scroll, the buttons stay in view on a short window -->
  <div class="scroll">
  <form class="fill" onsubmit={(e) => { e.preventDefault(); if (lookup.trim()) fill(() => api.labelLookup(lookup), true); }}>
    <label class="label" for="food-lookup">{tx('Fill in from a product link or barcode')}</label>
    <span class="fillrow">
      <input id="food-lookup" name="lookup" bind:value={lookup} placeholder={tx('https://… or 0123456789012')} spellcheck="false" autocomplete="off" inputmode="url" />
      <button class="btn" disabled={!lookup.trim() || busy}>{tx('Look Up')}</button>
      {#if api.canReadLabels}<button type="button" class="btn" disabled={busy} onclick={() => labelFile?.click()}>{tx('Read a Label Photo…')}</button>{/if}
    </span>
    {#if api.canReadLabels}<input bind:this={labelFile} type="file" accept="image/*" hidden onchange={labelPhoto} />{/if}
    <p class="fine" class:warn={labelNote?.warn} role="status">{labelNote?.text ?? ''}</p>
    {#if draft.barcode}
      <p class="fine barcode">{tx('Barcode {barcode}. Once saved, scanning it finds this food.', { barcode: draft.barcode })} <button type="button" class="btn ghost" onclick={() => (draft.barcode = '')}>{tx('Remove Barcode')}</button>
      </p>
    {/if}
  </form>

  <form id="food-form" class="ff" novalidate bind:this={formEl} onsubmit={(e) => { e.preventDefault(); save(); }}>
    <div class="f">
      <label for="ff-name">{tx('Name')} <span class="req" aria-hidden="true">{tx('required')}</span></label>
      <input id="ff-name" name="name" bind:value={draft.name} placeholder={tx('Vanilla protein powder')} autocomplete="off" aria-required="true" {...bad('name')} />
      {@render err('name')}
    </div>
    <div class="f">
      <label for="ff-aliases">{tx('Other names recipes use (comma separated)')}</label>
      <input id="ff-aliases" name="aliases" bind:value={draft.aliases} placeholder={tx('protein powder, whey')} autocomplete="off" />
    </div>
    <div class="row">
      <div class="f">
        <label for="ff-serving">{tx('Serving name')}</label>
        <input id="ff-serving" name="serving" bind:value={draft.serving} placeholder={tx('1 scoop')} autocomplete="off" />
      </div>
      <div class="f">
        <label for="ff-serving_g">{tx('Serving weight (g)')} <span class="req" aria-hidden="true">{tx('required')}</span></label>
        <input id="ff-serving_g" name="serving_g" type="number" min="0.1" step="any" inputmode="decimal" autocomplete="off" bind:value={draft.serving_g} aria-required="true" {...bad('serving_g')} />
        {@render err('serving_g')}
      </div>
      <div class="f">
        <label for="ff-serving_ml">{tx('Volume (ml)')}</label>
        <input id="ff-serving_ml" name="serving_ml" type="number" min="0" step="any" inputmode="decimal" autocomplete="off" bind:value={draft.serving_ml} {...bad('serving_ml')} />
        {@render err('serving_ml')}
      </div>
    </div>
    <div class="row">
      <div class="f">
        <label for="ff-piece">{tx('Piece name')}</label>
        <input id="ff-piece" name="piece" bind:value={draft.piece} placeholder={tx('slice')} autocomplete="off" {...bad('piece')} />
        {@render err('piece')}
      </div>
      <div class="f">
        <label for="ff-piece_g">{tx('Piece weight (g)')}</label>
        <input id="ff-piece_g" name="piece_g" type="number" min="0" step="any" inputmode="decimal" autocomplete="off" bind:value={draft.piece_g} {...bad('piece_g')} />
        {@render err('piece_g')}
      </div>
    </div>
    <p class="fine">{tx('Optional. Lets you measure this food in pieces, such as 1 slice = 28 g.')}</p>

    <p class="fine">{tx('Per serving, as printed on the label. Leave a box empty if the label doesn\'t list it; empty means unknown, not zero.')}</p>
    <div class="nut">
      {#each boxes as [k, label, req] (k)}
        <div class="f">
          <label for="ff-{k}">{label}{#if req} <span class="req" aria-hidden="true">{tx('required')}</span>{/if}</label>
          <input id="ff-{k}" name={k} type="number" min="0" step="any" inputmode="decimal" autocomplete="off" placeholder={req ? undefined : '–'} bind:value={draft.per_serving[k]} aria-required={req ? 'true' : undefined} {...bad(k)} />
          {@render err(k)}
        </div>
      {/each}
    </div>
    <p class="fine">
      {#if preview?.per100}{tx('Works out to {v} kcal per 100 g · P {v2} · C {v3} · F {v4}', { v: preview.per100.calories ?? '–', v2: preview.per100.protein_g ?? '–', v3: preview.per100.carbs_g ?? '–', v4: preview.per100.fat_g ?? '–' })}{:else}{tx('Enter the serving weight to see the per-100 g values.')}{/if}
    </p>
    {#if preview?.heavy}<p class="fine warn">{tx('Protein, carbs and fat add up to more than the serving weighs. Check the numbers.')}</p>{/if}
    {#if preview?.dense}<p class="fine warn">{tx('That is a lot of calories for one serving. Check the label.')}</p>{/if}
    {#if offerSend}
      <div class="send">
        <label class="check"><input type="checkbox" name="send" bind:checked={send} disabled={sending} aria-describedby="ff-send-note" /> {tx('Also send this food to Tiffin')}</label>
        <p class="fine" id="ff-send-note">{tx('The barcode, name and numbers above are sent, and may be added to the food list every copy of Tiffin comes with. Nothing else is sent.')}</p>
      </div>
    {/if}
  </form>
  </div>

  {#snippet actions()}
    {#if food.id && ondelete}<button type="button" class="btn danger" style="margin-inline-end:auto" onclick={() => (askDelete = true)}>{tx('Delete Food')}</button>{/if}
    <button type="button" class="btn" onclick={onclose}>{tx('Discard Changes')}</button>
    <button type="submit" form="food-form" class="btn primary" disabled={sending}>{tx('Save Food')}</button>
  {/snippet}
</Dialog>

{#if askEmail}
  <OffEmailDialog onsaved={() => { const again = askEmail!; askEmail = null; fill(again, true); }} oncancel={() => (askEmail = null)} />
{/if}

{#if askDiscard}
  <Dialog title={tx('Discard changes?')} onclose={() => (askDiscard = false)}>
    <p class="msg">{tx('What you typed in this food hasn\'t been saved.')}</p>
    {#snippet actions()}
      <button type="button" class="btn" onclick={() => (askDiscard = false)}>{tx('Keep Editing')}</button>
      <button type="button" class="btn danger" onclick={onclose}>{tx('Discard Changes')}</button>
    {/snippet}
  </Dialog>
{/if}

{#if askDelete}
  <Dialog title={tx('Delete Food')} onclose={() => (askDelete = false)}>
    <p class="msg">{tx('Delete “{name}”? Recipes that use it are re-estimated from the food database. This can\'t be undone.', { name: food.name })}</p>
    {#snippet actions()}
      <button type="button" class="btn" onclick={() => (askDelete = false)}>{tx('Keep Food')}</button>
      <button type="button" class="btn danger" onclick={remove}>{tx('Delete Food')}</button>
    {/snippet}
  </Dialog>
{/if}

<style>
  .msg { margin: 0; }
  .ff { display: flex; flex-direction: column; gap: 12px; }
  .fill { display: flex; flex-direction: column; gap: 6px; padding-bottom: 14px; border-bottom: 1px solid var(--rule); }
  .fillrow { display: flex; flex-wrap: wrap; gap: 8px; }
  .barcode { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 8px; margin: 0; }
  .fillrow input { flex: 1 1 220px; min-width: 0; }
  .f { display: flex; flex-direction: column; gap: 5px; min-width: 0; }
  .f > label { font-size: 0.78125rem; }
  .req { margin-inline-start: 4px; color: var(--ink-3); }
  .row { display: grid; grid-template-columns: repeat(auto-fit, minmax(140px, 1fr)); gap: 10px; }
  .nut { display: grid; grid-template-columns: repeat(auto-fill, minmax(120px, 1fr)); gap: 10px; }
  .warn { color: var(--warn); }
  /* its own block, set off from the numbers it follows; the sentence lines up under the label text (16px box + 9px gap) */
  .send { display: flex; flex-direction: column; gap: 4px; padding-top: 12px; border-top: 1px solid var(--rule); }
  .send .fine { padding-inline-start: 25px; }
  @media (pointer: coarse) { .send label { min-height: 44px; } }
  .err { display: inline-flex; gap: 4px; align-items: center; }
  .scroll { display: flex; flex-direction: column; gap: 12px; max-height: calc(100dvh - 210px); overflow-y: auto; padding: 4px; margin: -4px; }
  input[aria-invalid='true']:not(:focus) { box-shadow: inset 0 0 0 1.5px var(--warn); }
</style>
