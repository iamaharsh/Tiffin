<script lang="ts">
  import { tx, txn } from './i18n.svelte';
  import Tx from './Tx.svelte';
  import { slide } from 'svelte/transition';
  import Icon from './Icon.svelte';
  import * as api from './api';
  import Suggest from './Suggest.svelte';
  import CategoryPicker from './CategoryPicker.svelte';
  import type { Category, LineCheck, Review } from './api';

  let { initial, categories, waiting, onsaved, ondiscard, onerror, onnote }: {
    initial: Review;
    categories: Category[];
    waiting: number;
    onsaved: (id: number, msg: string) => void;
    ondiscard: () => void;
    onerror: (m: string) => void;
    onnote: (m: string) => void;
  } = $props();

  // svelte-ignore state_referenced_locally -- the parent remounts this page per review
  let rv: Review = $state($state.snapshot(initial));
  // svelte-ignore state_referenced_locally
  let onlyFlagged = $state(initial.existing_id != null);
  let ing: LineCheck[] = $state([]);
  let steps: LineCheck[] = $state([]);
  let saving = $state(false);
  let showTried = $state(false);
  // stable keys so rows animate when one is removed or joined
  // svelte-ignore state_referenced_locally
  let ingKeys = $state(rv.ing_lines.map((_, i) => i));
  let ingBoxes: (HTMLInputElement | undefined)[] = $state([]);
  // svelte-ignore state_referenced_locally
  let stepKeys = $state(rv.step_lines.map((_, i) => i));
  let nextKey = 100000;

  // Each line is re-checked as it's typed (a short pause first, so typing stays smooth).
  let timer = 0;
  $effect(() => {
    const a = $state.snapshot(rv.ing_lines), b = $state.snapshot(rv.step_lines);
    clearTimeout(timer);
    timer = window.setTimeout(() => api.checkLines(a, b).then((c) => { ing = c.ing; steps = c.steps; }), ing.length ? 180 : 0);
  });

  const flaggedIng = $derived(ing.filter((c) => !c.ok).length);
  const flaggedSteps = $derived(steps.filter((c) => !c.ok).length);
  const total = $derived(flaggedIng + flaggedSteps + rv.field_issues.length);
  const summary = $derived.by(() => {
    if (!total) return tx('Everything was read confidently.');
    const parts = [
      flaggedIng && txn('{n} ingredient line', '{n} ingredient lines', flaggedIng),
      flaggedSteps && txn('{n} step', '{n} steps', flaggedSteps),
      rv.field_issues.length && txn('{n} other item', '{n} other items', rv.field_issues.length),
    ].filter(Boolean) as string[];
    const list = parts.length === 1 ? parts[0] : parts.length === 2 ? tx('{a} and {b}', { a: parts[0], b: parts[1] }) : tx('{a}, {b} and {c}', { a: parts[0], b: parts[1], c: parts[2] });
    return total === 1 ? tx('{list} needs a quick look.', { list }) : tx('{list} need a quick look.', { list });
  });
  const saveLabel = $derived(rv.existing_id != null ? tx('Save') : rv.duplicate && rv.merge ? tx('Merge into Library') : tx('Save to Library'));

  async function save() {
    if (saving) return;
    saving = true;
    try {
      const r = await api.saveReview($state.snapshot(rv) as Review);
      onsaved(r.id, r.message);
    } catch (e) {
      onerror(String(e));
      saving = false;
    }
  }

  async function fixAll() {
    try {
      const t = await api.reviewTidy($state.snapshot(rv) as Review);
      rv = t;
      ingKeys = t.ing_lines.map(() => nextKey++);
      stepKeys = t.step_lines.map(() => nextKey++);
      if (!t.changes.length) onnote(tx('Already tidy: nothing to fix.'));
    } catch (e) {
      onerror(String(e));
    }
  }

  function removeIng(i: number) { rv.ing_lines.splice(i, 1); ingKeys.splice(i, 1); }
  function addIng() { rv.ing_lines.push(''); ingKeys.push(nextKey++); }
  function removeStep(i: number) { rv.step_lines.splice(i, 1); stepKeys.splice(i, 1); }
  function joinStep(i: number) {
    rv.step_lines[i - 1] = `${rv.step_lines[i - 1].trimEnd()} ${rv.step_lines[i].trimStart()}`;
    removeStep(i);
  }
  function addStep() { rv.step_lines.push(''); stepKeys.push(nextKey++); }

  const show = (c: LineCheck | undefined) => !onlyFlagged || (c && !c.ok);

  function keys(e: KeyboardEvent) {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 's') {
      e.preventDefault();
      save();
    }
  }
</script>

<svelte:window onkeydown={keys} />

<header class="bar">
  <div class="title">
    <h1>{rv.existing_id != null ? tx('Review & Tidy') : tx('Review Import')}</h1>
    <span class="origin">{rv.origin}{#if waiting}{tx('· {waiting} more waiting', { waiting })}{/if}</span>
  </div>
  <button class="btn ghost" onclick={fixAll} title={tx('Standardise amounts and units, remove clutter and numbering, fix capitals and broken steps, all at once')}>
    <Icon name="wand" size={16} /> {tx('Fix All Formatting')}</button>
  <button class="btn" onclick={ondiscard}>{rv.existing_id != null ? tx('Cancel') : tx('Discard')}</button>
  <button class="btn primary" onclick={save} disabled={saving}>{saving ? tx('Saving…') : saveLabel}</button>
</header>

<div class="page">
  <section class="card summary" class:clear={!total}>
    <div class="head"><Icon name={total ? 'warn' : 'check'} size={18} /><strong>{summary}</strong></div>
    {#if rv.method}
      <p class="method">{tx('Read using: {method}', { method: rv.method })} {#if rv.tried.length}<button class="link" onclick={() => (showTried = !showTried)} aria-expanded={showTried}>{showTried ? tx('Hide what was tried') : tx('Show what was tried')}</button>{/if}
      </p>
    {/if}
    {#if showTried}
      <ul class="tried" transition:slide={{ duration: 180 }}>{#each rv.tried as [m, o]}<li>{m}: {o}</li>{/each}</ul>
    {/if}
    {#if rv.rule_worked === false}
      <p class="bad">{tx('The import rule for {rule_domain} found nothing: the site’s layout has probably changed. It’s marked for an update on the Browser page.', { rule_domain: rv.rule_domain })}</p>
    {/if}
    {#each rv.field_issues as f}<p class="issue"><Icon name="warn" size={14} /> {f}</p>{/each}
  </section>

  {#if rv.duplicate}
    {@const d = rv.duplicate}
    <section class="card dup">
      <strong>{tx('Already in your library: “{name}”', { name: d.name })}</strong>
      <p class="fine">{tx('{reason} ({round}% match)', { reason: d.reason, round: Math.round(d.score * 100) })}</p>
      <label class="radio"><input type="radio" name="dup" checked={rv.merge} onchange={() => (rv.merge = true)} /> <span><b>{tx('Merge into it.')}</b> {tx('Keeps your favorite, rating, collections and notes, and fills in anything missing.')}</span></label>
      <label class="radio"><input type="radio" name="dup" checked={!rv.merge} onchange={() => (rv.merge = false)} /> <span><Tx msg={'{keep} as separate recipes.'}>{#snippet keep()}<b>{tx('Keep both')}</b>{/snippet}</Tx></span></label>
    </section>
  {/if}

  {#if rv.changes.length}
    <section class="card fixed" transition:slide={{ duration: 220 }}>
      <strong>{tx('Fixed in one pass')}</strong>
      <ul>{#each rv.changes as c}<li><Icon name="check" size={14} /> {c}</li>{/each}</ul>
    </section>
  {/if}

  <div class="fields">
    <label class="f wide"><span>{tx('Title')}</span><input bind:value={rv.recipe.name} autocomplete="off" /></label>
    <label class="f"><span>{tx('Servings')}</span><input bind:value={rv.recipe.servings} autocomplete="off" /></label>
    <label class="f"><span>{tx('Prep')}</span><input bind:value={rv.recipe.prep_time} autocomplete="off" /></label>
    <label class="f"><span>{tx('Cook')}</span><input bind:value={rv.recipe.cook_time} autocomplete="off" /></label>
    <label class="f"><span>{tx('Total')}</span><input bind:value={rv.recipe.total_time} autocomplete="off" /></label>
  </div>

  {#if categories.length}
    <div class="cats">
      <span class="caps">{tx('Categories')}</span>
      <CategoryPicker {categories} bind:value={rv.recipe.categories} />
    </div>
  {/if}

  <label class="only"><input type="checkbox" bind:checked={onlyFlagged} /> {tx('Show only lines that need a look')}</label>

  <section>
    <h2 class="caps">{tx('Ingredients')} <em class="num">{rv.ing_lines.length}</em></h2>
    <p class="fine">{tx('Each line is split into amount · unit · ingredient · preparation. Edit the text and the split updates as you type.')}</p>
    <ol class="lines">
      {#each rv.ing_lines as _, i (ingKeys[i])}
        {@const c = ing[i]}
        {#if show(c)}
          <li class:flag={c && !c.ok} class:low={c?.low} transition:slide={{ duration: 160 }}>
            <span class="dot" title={c && !c.ok ? tx('Needs a look') : tx('Read confidently')}><Icon name={c && !c.ok ? 'warn' : 'check'} size={14} /></span>
            <div class="line">
              <input bind:this={ingBoxes[i]} bind:value={rv.ing_lines[i]} aria-label={tx('Ingredient {v}', { v: i + 1 })} spellcheck="false" />
              <Suggest input={ingBoxes[i]} value={rv.ing_lines[i]} onpick={(v) => (rv.ing_lines[i] = v)} />
              <span class="parsed">{c?.parsed ?? ''}</span>
              {#if c && !c.ok}<span class="why">{c.issues.join(' · ')}</span>{/if}
            </div>
            <button class="x" aria-label={tx('Remove ingredient {v}', { v: i + 1 })} onclick={() => removeIng(i)}><Icon name="close" size={14} /></button>
          </li>
        {/if}
      {/each}
    </ol>
    <button class="add" onclick={addIng}><Icon name="plus" size={15} /> {tx('Add Ingredient')}</button>
  </section>

  <section>
    <h2 class="caps">{tx('Directions')} <em class="num">{tx('{length} steps', { length: rv.step_lines.length })}</em></h2>
    <ol class="lines">
      {#each rv.step_lines as _, i (stepKeys[i])}
        {@const c = steps[i]}
        {#if show(c)}
          <li class="step" class:flag={c && !c.ok} class:low={c?.low} transition:slide={{ duration: 160 }}>
            <span class="n num">{i + 1}</span>
            <div class="line">
              <textarea bind:value={rv.step_lines[i]} rows="2" aria-label={tx('Step {v}', { v: i + 1 })}></textarea>
              {#if c && !c.ok}<span class="why"><Icon name="warn" size={13} /> {c.issues.join(' · ')}</span>{/if}
            </div>
            <div class="tools">
              <button class="x" aria-label={tx('Remove step {v}', { v: i + 1 })} onclick={() => removeStep(i)}><Icon name="close" size={14} /></button>
              {#if i > 0}<button class="x" aria-label={tx('Join step {v} onto step {i}', { v: i + 1, i })} title={tx('Join with the previous step')} onclick={() => joinStep(i)}><Icon name="join" size={14} /></button>{/if}
            </div>
          </li>
        {/if}
      {/each}
    </ol>
    <button class="add" onclick={addStep}><Icon name="plus" size={15} /> {tx('Add Step')}</button>
  </section>

  <section>
    <h2 class="caps">{tx('Notes')}</h2>
    <textarea class="notes" bind:value={rv.recipe.notes} rows="3"></textarea>
  </section>
</div>

<style>
  .bar {
    position: sticky;
    top: 0;
    z-index: 5;
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 64px;
    margin: 0 -32px;
    padding: 0 32px;
    background: var(--toolbar);
    backdrop-filter: blur(20px) saturate(170%);
    border-bottom: 1px solid var(--rule);
  }
  .title { flex: 1; min-width: 0; display: flex; align-items: baseline; gap: 12px; }
  h1 { margin: 0; font: var(--w-bold) 1.375rem var(--font-display); letter-spacing: -0.015em; white-space: nowrap; }
  .origin { font-size: 0.8125rem; color: var(--ink-3); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .btn {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    min-height: 32px;
    padding: 0 14px;
    border-radius: 9px;
    font-size: 0.84375rem;
    font-weight: var(--w-med);
    background: var(--well);
    box-shadow: inset 0 0 0 1px var(--rule);
    transition: background-color 120ms ease-out, transform 100ms ease-out;
  }
  .btn:hover { background: var(--rule); }
  .btn:active { transform: scale(0.97); }
  .btn.ghost { background: none; box-shadow: none; color: var(--accent-text); }
  .btn.ghost:hover { background: var(--accent-wash); }
  .btn.primary { color: #fff; background: var(--accent); box-shadow: inset 0 -1px 0 rgba(0, 0, 0, 0.15); }
  .btn.primary:hover { background: var(--accent-press); }
  .btn:disabled { opacity: 0.6; }

  .page { max-width: 940px; margin: 0 auto; padding: 24px 0 80px; display: flex; flex-direction: column; gap: 22px; }
  .card { padding: 14px 16px; border-radius: 14px; display: flex; flex-direction: column; gap: 6px; }
  .summary { background: var(--warn-wash); color: var(--warn); }
  .summary.clear { background: color-mix(in srgb, var(--ok) 12%, var(--page)); color: var(--ok); }
  .head { display: flex; align-items: center; gap: 8px; }
  .head strong { color: var(--ink); font-size: 0.9375rem; font-weight: var(--w-semi); }
  .method { margin: 0; font-size: 0.8125rem; color: var(--ink-2); }
  .link { margin-inline-start: 8px; color: var(--accent-text); font-size: 0.8125rem; }
  .link:hover { text-decoration: underline; }
  .tried { margin: 0; padding-inline-start: 18px; font-size: 0.78125rem; color: var(--ink-2); }
  .bad { margin: 0; font-size: 0.8125rem; color: var(--heart); }
  .issue { display: flex; align-items: center; gap: 6px; margin: 0; font-size: 0.8125rem; }
  .dup { background: var(--accent-wash); }
  .dup strong { font-size: 0.9375rem; }
  .radio { display: flex; gap: 9px; align-items: flex-start; font-size: 0.875rem; }
  .radio input { margin-top: 3px; accent-color: var(--accent); }
  .fixed { background: color-mix(in srgb, var(--ok) 10%, var(--page)); }
  .fixed ul { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 3px; font-size: 0.84375rem; }
  .fixed li { display: flex; gap: 6px; align-items: baseline; }
  .fixed li :global(svg) { color: var(--ok); flex: none; }
  .fine { margin: 0 0 8px; font-size: 0.78125rem; color: var(--ink-2); }

  .fields { display: grid; grid-template-columns: 2.4fr repeat(4, 1fr); gap: 10px; }
  .f { display: flex; flex-direction: column; gap: 4px; font-size: 0.78125rem; color: var(--ink-2); }
  input:not([type]), textarea {
    width: 100%;
    padding: 7px 10px;
    border: 0;
    border-radius: 9px;
    background: var(--well);
    box-shadow: inset 0 0 0 1px var(--rule);
    color: var(--ink);
    font: inherit;
    font-size: 0.90625rem;
    outline: none;
    -webkit-user-select: text;
    user-select: text;
    transition: background-color 150ms ease-out, box-shadow 150ms ease-out;
  }
  input:not([type]):focus, textarea:focus { background: var(--card); box-shadow: 0 0 0 3px var(--focus), inset 0 0 0 1px var(--accent); }
  textarea { resize: none; field-sizing: content; min-height: 2lh; line-height: 1.5; }
  .notes { min-height: 3lh; }

  .cats { display: flex; flex-direction: column; gap: 8px; padding: 10px 14px; border-radius: 12px; background: var(--well); }
  .cats .caps { font-size: 0.9375rem; color: var(--ink-2); }

  .only { display: flex; align-items: center; gap: 8px; font-size: 0.875rem; }
  .only input { accent-color: var(--accent); width: 16px; height: 16px; margin: 0; }
  h2 { margin: 0 0 6px; font-size: 1.0625rem; color: var(--ink-2); }
  em { font-style: normal; margin-inline-start: 4px; color: var(--ink-3); }
  .lines { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 4px; }
  .lines li { display: flex; align-items: flex-start; gap: 10px; padding: 6px 8px; border-radius: 10px; }
  .lines li.flag { background: var(--warn-wash); }
  .dot { display: grid; place-items: center; width: 20px; height: 34px; color: var(--ok); flex: none; }
  .flag .dot { color: var(--warn); }
  .low .dot, .low .why { color: var(--heart); }
  .line { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 3px; }
  .parsed { font-size: 0.78125rem; color: var(--ink-2); padding-inline-start: 2px; }
  .why { display: flex; align-items: center; gap: 5px; font-size: 0.78125rem; color: var(--warn); padding-inline-start: 2px; }
  .n { display: grid; place-items: center; width: 26px; height: 34px; font-size: 1.0625rem; color: var(--ink-2); flex: none; }
  .tools { display: flex; flex-direction: column; gap: 2px; }
  .x { display: grid; place-items: center; width: 30px; height: 30px; border-radius: 8px; color: var(--ink-3); flex: none; margin-top: 2px; }
  .x:hover { background: var(--rule); color: var(--ink); }
  .add { display: inline-flex; align-items: center; gap: 6px; margin-top: 8px; min-height: 30px; padding: 0 10px; border-radius: 8px; color: var(--accent-text); font-size: 0.84375rem; font-weight: var(--w-med); }
  .add:hover { background: var(--accent-wash); }

  @media (max-width: 860px) {
    .fields { grid-template-columns: 1fr 1fr; }
    .fields .wide { grid-column: 1 / -1; }
  }
  /* phone: the title row wraps, and Fix All Formatting shrinks to its icon */
  @media (max-width: 720px) {
    .bar { height: auto; min-height: 56px; flex-wrap: wrap; margin: 0 -16px; padding: 8px 16px; row-gap: 4px; }
    .title { flex: 1 1 100%; min-width: 0; }
    .origin { overflow-wrap: anywhere; }
    .bar .btn { white-space: nowrap; }
    .bar .btn.ghost { padding: 0 8px; font-size: 0; gap: 0; }
    .bar .btn.ghost :global(svg) { font-size: 0.875rem; }
  }
</style>
