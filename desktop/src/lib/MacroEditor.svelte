<script lang="ts">
  import { tx } from './i18n.svelte';
  import * as api from './api';
  import Meter from './Meter.svelte';
  import type { MacroMode, MacroResult, MacroSpec, MassUnit, PresetOption, Rebalanced } from './api';
  import { EMPTY } from './targets.svelte';

  // The three macro rows, shared by the default plan and the template dialog so both follow one set of rules (R-04).
  // Every readout, total and message is the crate's; nothing here works out grams, percent or kcal.
  let { spec = $bindable(), result, ready, presets, unit, id, onchange }: {
    spec: MacroSpec;
    /** the crate's answer for this plan; null before it has one */
    result: MacroResult | null;
    /** a calorie target exists, so the readouts mean something */
    ready: boolean;
    presets: PresetOption[];
    /** the unit Grams per kg values are written in */
    unit: MassUnit;
    /** prefix for element ids, so the page can move focus to a row */
    id: string;
    onchange: () => void;
  } = $props();

  type Key = 'protein' | 'carbs' | 'fat';
  const rows: { key: Key; name: string; dot: 'p' | 'c' | 'f'; i: number }[] = $derived([
    { key: 'protein', name: tx('Protein'), dot: 'p', i: 0 },
    { key: 'carbs', name: tx('Carbs (net)'), dot: 'c', i: 1 },
    { key: 'fat', name: tx('Fat'), dot: 'f', i: 2 },
  ]);

  const perKg = $derived(unit === 'lb' ? tx('Grams per lb') : tx('Grams per kg'));
  const options = (k: Key): [string, string][] => [
    ['grams', tx('Grams')],
    ['percent', tx('Percent of calories')],
    k === 'protein' ? ['per_kg', perKg] : ['rest', tx('Fills the rest')],
  ];
  const other = (k: Key): MacroMode => (k === 'carbs' ? spec.fat : spec.carbs);
  const suffix = (m: MacroMode) => (m.mode === 'grams' ? 'g' : m.mode === 'percent' ? '%' : unit === 'lb' ? 'g/lb' : 'g/kg');
  const shown = (m: MacroMode) => (m.mode === 'rest' || m.value === EMPTY ? '' : m.value);

  // The rows set by hand, first set first: a change fills the rest from the untouched ones only, and once all three are
  // set by hand the crate offers a fix instead (it never moves a row the person set).
  let order: number[] = $state([]);
  let fix: Rebalanced['fix'] = $state(null);
  let seq = 0;
  let said = $state(''); // spoken by the polite total: rows the person didn't touch changed unit too

  /** a box the crate couldn't fill (a number that isn't above 0) shows empty, as a new mode's does */
  function emptied(s: MacroSpec): MacroSpec {
    for (const r of rows) {
      const m = s[r.key];
      if (m.mode !== 'rest' && !(m.value > 0)) s[r.key] = { mode: m.mode, value: EMPTY };
    }
    return s;
  }

  // Grams or Percent picked on one row writes every row that isn't "Fills the rest" in that unit, each keeping what it
  // means: the crate converts, so the plan is the same and only how it is written changes (the percent stays in view
  // beside each box). Grams per kg and Fills the rest are choices for one row, and a new mode there starts with an empty
  // box: the old number meant something else. With no calorie target there is nothing to convert, so that is every case.
  async function setMode(k: Key, select: HTMLSelectElement) {
    const mode = select.value;
    const mine = ++seq; // a slower older answer never replaces a newer one
    if ((mode === 'grams' || mode === 'percent') && result && ready) {
      try {
        const next = await api.switchMacroUnit($state.snapshot(spec) as MacroSpec, result.kcal, result.basis_kg, unit, mode, rows.find((r) => r.key === k)!.i);
        if (mine !== seq) return;
        spec = emptied(next);
        fix = null;
        const n = rows.filter((r) => spec[r.key].mode === mode).length;
        said = n > 1 ? (mode === 'grams' ? (n === 3 ? tx('All three rows are in grams now.') : tx('Two rows are in grams now.')) : (n === 3 ? tx('All three rows are in percent now.') : tx('Two rows are in percent now.'))) : '';
        select.value = spec[k].mode;
        onchange();
        return;
      } catch {
        /* a help, like balancing: fall back to changing just this row, as before */
      }
    }
    spec[k] = mode === 'rest' ? { mode: 'rest' } : { mode: mode as 'grams' | 'percent' | 'per_kg', value: EMPTY };
    said = '';
    onchange();
  }
  async function setValue(k: Key, e: Event) {
    const m = spec[k];
    if (m.mode === 'rest') return;
    const n = (e.currentTarget as HTMLInputElement).valueAsNumber;
    spec[k] = { mode: m.mode, value: Number.isFinite(n) ? n : EMPTY };
    const i = rows.find((r) => r.key === k)!.i;
    order = [...order.filter((x) => x !== i), i];
    fix = null;
    const mine = ++seq; // a slower older answer never replaces a newer one
    if (result && ready) {
      try {
        const r = await api.rebalanceMacros($state.snapshot(spec) as MacroSpec, order, result.kcal, result.basis_kg, unit);
        if (mine !== seq) return;
        spec = r.spec;
        fix = r.fix;
      } catch {
        /* balancing is a help: the rows as typed still save, and the crate's own message says what doesn't add up */
      }
    }
    onchange();
  }
  function applyFix() {
    if (!fix?.spec) return;
    spec = fix.spec;
    fix = null;
    onchange();
  }
  /** a preset fills the three boxes and locks nothing (D-10); its numbers are the crate's */
  function usePreset(p: PresetOption) {
    spec = $state.snapshot(p.spec) as MacroSpec;
    order = [];
    fix = null;
    onchange();
  }

  const texts = $derived([...new Set((result?.problems ?? []).map((p) => p.text))]);
  const msgId = (text: string | null | undefined) => (text ? `${id}-msg-${texts.indexOf(text)}` : undefined);
</script>

<div class="macros">
  <p class="fine">{tx('Carbs are compared with net carbs eaten (carbs minus fiber).')}</p>

  <div class="presets" role="group" aria-label={tx('Start from a preset')}>
    <span class="lab">{tx('Start from a preset')}</span>
    {#each presets as p (p.name)}
      <button type="button" class="btn" onclick={() => usePreset(p)}>{tx(p.name)}</button>
    {/each}
  </div>
  <p class="fine">{tx('A preset fills in the boxes. You can change any of them.')}</p>

  <div class="rows">
    {#each rows as r (r.key)}
      {@const m = spec[r.key]}
      {@const row = ready ? (result?.rows[r.i] ?? null) : null}
      <div class="row" class:rest={m.mode === 'rest'} id="{id}-{r.key}">
        <span class="nm"><i class="dot {r.dot}" aria-hidden="true"></i>{r.name}</span>
        <select
          class="mode"
          aria-label={tx('{replace} mode', { replace: r.name.replace(' (net)', '') })}
          aria-invalid={row?.problem ? 'true' : undefined}
          aria-describedby={msgId(row?.problem)}
          value={m.mode}
          onchange={(e) => setMode(r.key, e.currentTarget)}
        >
          {#each options(r.key) as [value, label] (value)}
            <option {value} disabled={value === 'rest' && other(r.key).mode === 'rest'} title={value === 'rest' && other(r.key).mode === 'rest' ? tx('Only one of carbs and fat can fill the rest.') : undefined}>{label}</option>
          {/each}
        </select>
        {#if m.mode !== 'rest'}
          <span class="val">
            <input
              class="v"
              type="number"
              min="0"
              step="any"
              inputmode="decimal"
              autocomplete="off"
              aria-label={tx('{replace} amount', { replace: r.name.replace(' (net)', '') })}
              aria-invalid={row?.problem ? 'true' : undefined}
              aria-describedby={msgId(row?.problem)}
              value={shown(m)}
              onchange={(e) => setValue(r.key, e)}
            />
            <span class="fine">{suffix(m)}</span>
          </span>
        {/if}
        {#if row}
          <!-- beside the box: how much of the day this macro uses, as a bar and a figure. The figure is the other of grams and percent
               (the box already holds one), so both are always in view; the bar carries the crate's whole readout for a screen reader. -->
          <span class="share">
            <span class="bar"><Meter value={row.pct} goal={100} label={r.name.replace(' (net)', '')} tone={r.key} said={row.readout} over={false} /></span>
            <span class="fig" aria-hidden="true">{m.mode === 'percent' ? row.grams_text : row.pct_text}</span>
          </span>
          <span class="kc fine num" aria-hidden="true">{m.mode === 'rest' || m.mode === 'per_kg' ? `${row.grams_text} · ` : ''}{row.kcal_text}</span>
        {/if}
      </div>
    {/each}
  </div>

  <div class="total" aria-live="polite">
    {#if ready && result}<p class="fine num">{result.total_text}</p>{/if}
    {#if fix}
      <p class="fine warn fix">{fix.text}{#if fix.spec}<button type="button" class="btn" onclick={applyFix}>{tx('Apply')}</button>{/if}</p>
    {:else}
      {#each texts as t, n (t)}<p id="{id}-msg-{n}" class="fine warn">{t}</p>{/each}
    {/if}
    {#if ready}{#each result?.notes ?? [] as t (t)}<p class="fine">{t}</p>{/each}{/if}
    {#if said}<p class="sr">{said}</p>{/if}
  </div>
  <p class="fine">{tx('Change one macro and the ones you haven\'t set yourself adjust to make 100%.')}</p>
</div>

<style>
  .macros { container-type: inline-size; display: flex; flex-direction: column; gap: 16px; }
  .fine { margin: 0; font-size: 0.875rem; line-height: 1.4; color: var(--ink-2); }
  .fine.warn { color: var(--warn); }
  .lab { font-size: 0.875rem; line-height: 1.4; color: var(--ink-2); }
  .presets { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .presets .lab { margin-inline-end: 8px; }
  .rows { display: flex; flex-direction: column; }
  /* one line: name, mode, box, then how much of the day it uses (a bar and a figure) and its calories */
  .row {
    display: grid;
    /* fixed columns, so a row without a box (fills the rest) still lines its bar up with the others: the bars share one scale */
    grid-template-columns: 6.5rem 11rem 9rem minmax(0, 1fr) 7.5rem;
    grid-template-areas: 'nm mode val share kc';
    align-items: center;
    gap: 8px 16px;
    min-height: 56px;
    border-bottom: 1px solid var(--rule);
  }
  .nm { grid-area: nm; display: flex; align-items: center; gap: 8px; font-weight: var(--w-semi); white-space: nowrap; }
  .dot { width: 8px; height: 8px; border-radius: 50%; flex: none; }
  .dot.p { background: var(--protein); }
  .dot.c { background: var(--carbs); }
  .dot.f { background: var(--fat); }
  .val { grid-area: val; display: flex; align-items: center; gap: 8px; min-width: 6rem; }
  .share { grid-area: share; display: flex; flex-wrap: wrap; align-items: center; gap: 4px 12px; min-width: 0; }
  .bar { flex: 1 1 4rem; min-width: 0; }
  /* ink, not the macro's colour: amber text would fail on cream. The bar beside it carries the colour. */
  .fig { flex: none; width: 4.75rem; text-align: end; font: var(--w-heavy) 1.375rem/1 var(--font-display); font-variant-numeric: tabular-nums; color: var(--ink); }
  .kc { grid-area: kc; text-align: end; white-space: nowrap; }
  .total { display: flex; flex-direction: column; gap: 4px; }
  .total:empty { display: none; }
  .fix { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 12px; }

  /* the one field look (the dialog sheet styles its own inputs; these selectors out-rank it) */
  .row select.mode, .row .val input.v {
    min-height: 36px;
    padding: 0 8px;
    border: 0;
    border-radius: 9px;
    background: var(--well);
    box-shadow: inset 0 0 0 1px var(--rule);
    color: var(--ink);
    font: inherit;
    font-size: 0.90625rem;
    outline: none;
  }
  .row select.mode { grid-area: mode; width: 11rem; } /* fits "Percent of calories" */
  .row .val input.v { width: 6rem; }
  .row select.mode:focus, .row .val input.v:focus { box-shadow: 0 0 0 3px var(--focus), inset 0 0 0 1px var(--accent); }
  .row select.mode[aria-invalid='true'], .row .val input.v[aria-invalid='true'] { box-shadow: inset 0 0 0 1px var(--warn); }

  /* too narrow for one line (47.5rem, so a larger text size stacks sooner): the name with its calories, the mode on a line of
     its own, then the box with the share beside it. The box column has one width in every row, so the bars still line up. */
  @container (max-width: 47.5rem) {
    .row { grid-template-columns: 8.5rem minmax(0, 1fr); grid-template-areas: 'nm kc' 'mode mode' 'val share'; padding: 12px 0; gap: 8px 12px; }
    .row.rest { grid-template-areas: 'nm kc' 'mode mode' '. share'; }
    .row select.mode { width: 100%; max-width: 22rem; }
  }
  /* narrower still, or a larger text size: the percent stays beside the box and only the bar drops, to a full line below them */
  @container (max-width: 19.5rem) {
    .row { grid-template-columns: auto minmax(0, 1fr); grid-template-areas: 'nm kc' 'mode mode' 'val fig' 'bar bar'; }
    .row.rest { grid-template-areas: 'nm kc' 'mode mode' '. fig' 'bar bar'; }
    .share { display: contents; }
    .bar { grid-area: bar; }
    .fig { grid-area: fig; width: auto; }
  }
</style>
