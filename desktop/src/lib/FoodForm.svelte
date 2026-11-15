<script lang="ts">
  import { tick, untrack } from 'svelte';
  import Dialog from './Dialog.svelte';
  import * as api from './api';
  import type { MyFood, Nutrients } from './api';

  // The My Food form. A box left empty is unknown, not 0: its key is simply left out of what is sent.
  // What blocks a save is decided by the crate (foods::check_food, carried by api.foodPreview); the form only shows its answer.
  let { food, onsaved, onclose, onerror }: {
    food: MyFood;
    onsaved: (f: MyFood) => void;
    onclose: () => void;
    onerror: (m: string) => void;
  } = $props();

  type Num = number | null | undefined;
  type Draft = Omit<MyFood, 'serving_g' | 'serving_ml' | 'piece_g' | 'per_serving'> & { serving_g: Num; serving_ml: Num; piece_g: Num; per_serving: Nutrients };
  const boxes: [keyof Nutrients, string, boolean][] = [
    ['calories', 'Calories', true], ['protein_g', 'Protein (g)', false], ['carbs_g', 'Carbs (g)', false], ['fat_g', 'Fat (g)', false],
    ['fiber_g', 'Fiber (g)', false], ['sugar_g', 'Sugar (g)', false], ['sodium_mg', 'Sodium (mg)', false],
  ];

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
  let problem: { field: string; message: string } | null = $state(null);

  /** Pressing Save Food: the crate's answer first, then the save (the command checks again). */
  async function save() {
    if (saving) return;
    saving = true;
    try {
      const body = payload(draft);
      const p = await api.foodPreview(body);
      // the crate decides what blocks a save; the form only shows its answer
      problem = p.problem;
      if (p.problem) {
        await tick();
        formEl?.querySelector<HTMLElement>(`[name="${p.problem.field}"]`)?.focus();
        return;
      }
      await api.saveMyFood(body);
      onsaved(body);
    } catch (e) {
      onerror(String(e));
    } finally {
      saving = false;
    }
  }

  /** Fill the form from a product link, a barcode or a label photo. */
  async function fill(job: () => Promise<api.LabelGuess>) {
    labelNote = { text: 'Looking it up…', warn: false };
    busy = true;
    try {
      const g = await job();
      if (!draft.name.trim()) draft.name = g.food.name;
      draft.serving = g.food.serving;
      if (g.food.serving_g > 0) draft.serving_g = g.food.serving_g;
      draft.serving_ml = pos(g.food.serving_ml);
      draft.per_serving = { ...g.food.per_serving };
      draft.source = g.source;
      let text = `Filled in from ${g.source}. Check the numbers against the label, then Save Food.`;
      if (g.missing.length) text += ` Not found: ${g.missing.join(', ')} (left blank).`;
      if (g.food.serving_g <= 0) text += ' Type in the serving’s weight in grams.';
      labelNote = { text, warn: g.missing.length > 0 || g.food.serving_g <= 0 };
    } catch (e) {
      labelNote = { text: String(e), warn: true };
    } finally {
      busy = false;
    }
  }
  async function labelPhoto(e: Event) {
    const file = (e.currentTarget as HTMLInputElement).files?.[0];
    (e.currentTarget as HTMLInputElement).value = '';
    if (file) await fill(() => api.labelPhoto(file));
  }

  /** aria attributes for the box the crate named */
  const bad = (field: string) => (problem?.field === field ? ({ 'aria-invalid': 'true', 'aria-describedby': 'ff-err' } as const) : {});
</script>

{#snippet err(field: string)}
  {#if problem?.field === field}<p class="fine warn" id="ff-err">{problem.message}</p>{/if}
{/snippet}

<Dialog wide title={food.id ? 'Edit Food' : 'Add a Food'} {onclose}>
  <form class="fill" onsubmit={(e) => { e.preventDefault(); if (lookup.trim()) fill(() => api.labelLookup(lookup)); }}>
    <label class="label" for="food-lookup">Fill in from a product link or barcode</label>
    <span class="fillrow">
      <input id="food-lookup" name="lookup" bind:value={lookup} placeholder="https://… or 0123456789012" spellcheck="false" autocomplete="off" inputmode="url" />
      <button class="btn" disabled={!lookup.trim() || busy}>Look Up</button>
      <button type="button" class="btn" disabled={busy} onclick={() => labelFile?.click()}>Read a Label Photo…</button>
    </span>
    <input bind:this={labelFile} type="file" accept="image/*" hidden onchange={labelPhoto} />
    <p class="fine" class:warn={labelNote?.warn} role="status">{labelNote?.text ?? ''}</p>
  </form>

  <form id="food-form" class="ff" novalidate bind:this={formEl} onsubmit={(e) => { e.preventDefault(); save(); }}>
    <div class="f">
      <label for="ff-name">Name <span class="req" aria-hidden="true">required</span></label>
      <input id="ff-name" name="name" bind:value={draft.name} placeholder="Vanilla protein powder" autocomplete="off" aria-required="true" {...bad('name')} />
      {@render err('name')}
    </div>
    <div class="f">
      <label for="ff-aliases">Other names recipes use (comma separated)</label>
      <input id="ff-aliases" name="aliases" bind:value={draft.aliases} placeholder="protein powder, whey" autocomplete="off" />
    </div>
    <div class="row">
      <div class="f">
        <label for="ff-serving">Serving name</label>
        <input id="ff-serving" name="serving" bind:value={draft.serving} placeholder="1 scoop" autocomplete="off" />
      </div>
      <div class="f">
        <label for="ff-serving_g">Serving weight (g) <span class="req" aria-hidden="true">required</span></label>
        <input id="ff-serving_g" name="serving_g" type="number" min="0.1" step="any" inputmode="decimal" bind:value={draft.serving_g} aria-required="true" {...bad('serving_g')} />
        {@render err('serving_g')}
      </div>
      <div class="f">
        <label for="ff-serving_ml">Volume (ml)</label>
        <input id="ff-serving_ml" name="serving_ml" type="number" min="0" step="any" inputmode="decimal" bind:value={draft.serving_ml} {...bad('serving_ml')} />
        {@render err('serving_ml')}
      </div>
    </div>
    <div class="row">
      <div class="f">
        <label for="ff-piece">Piece name</label>
        <input id="ff-piece" name="piece" bind:value={draft.piece} placeholder="slice" autocomplete="off" {...bad('piece')} />
        {@render err('piece')}
      </div>
      <div class="f">
        <label for="ff-piece_g">Piece weight (g)</label>
        <input id="ff-piece_g" name="piece_g" type="number" min="0" step="any" inputmode="decimal" bind:value={draft.piece_g} {...bad('piece_g')} />
        {@render err('piece_g')}
      </div>
    </div>
    <p class="fine">Optional. Lets you measure this food in pieces, such as 1 slice = 28 g.</p>

    <p class="fine">Per serving, as printed on the label. Leave a box empty if the label doesn't list it; empty means unknown, not zero.</p>
    <div class="nut">
      {#each boxes as [k, label, req] (k)}
        <div class="f">
          <label for="ff-{k}">{label}{#if req} <span class="req" aria-hidden="true">required</span>{/if}</label>
          <input id="ff-{k}" name={k} type="number" min="0" step="any" inputmode="decimal" placeholder={req ? undefined : '–'} bind:value={draft.per_serving[k]} aria-required={req ? 'true' : undefined} {...bad(k)} />
          {@render err(k)}
        </div>
      {/each}
    </div>
  </form>

  {#snippet actions()}
    <button type="button" class="btn" onclick={onclose}>Discard Changes</button>
    <button type="submit" form="food-form" class="btn primary">Save Food</button>
  {/snippet}
</Dialog>

<style>
  .ff { display: flex; flex-direction: column; gap: 12px; }
  .fill { display: flex; flex-direction: column; gap: 6px; padding-bottom: 14px; border-bottom: 1px solid var(--rule); }
  .fillrow { display: flex; flex-wrap: wrap; gap: 8px; }
  .fillrow input { flex: 1 1 220px; min-width: 0; }
  .f { display: flex; flex-direction: column; gap: 5px; min-width: 0; }
  .f > label { font-size: 12.5px; }
  .req { margin-left: 4px; color: var(--ink-3); }
  .row { display: grid; grid-template-columns: repeat(auto-fit, minmax(140px, 1fr)); gap: 10px; }
  .nut { display: grid; grid-template-columns: repeat(auto-fill, minmax(120px, 1fr)); gap: 10px; }
  .warn { color: var(--warn); }
  input[aria-invalid='true'] { box-shadow: inset 0 0 0 1.5px var(--warn); }
</style>
