<script lang="ts">
  import { tx, formatLocale, ui } from './i18n.svelte';
  import { measureName } from './words';
  import { tick, untrack } from 'svelte';
  import Icon from './Icon.svelte';
  import LineChart from './LineChart.svelte';
  import LogMeasurementDialog from './LogMeasurementDialog.svelte';
  import EditMeasurementsDialog from './EditMeasurementsDialog.svelte';
  import ManageMeasuresDialog from './ManageMeasuresDialog.svelte';
  import Menu, { menuAt, type MenuItem } from './Menu.svelte';
  import Segmented from './Segmented.svelte';
  import * as api from './api';
  import type { BodyLogged, BodyRange, BodyRow, BodyView, MeasureOption } from './api';

  // The Body page prints the crate's answers and maps nothing but pixels: the trend, the rate, the forecast and every
  // table cell are the crate's numbers and sentences. No day is praised or warned about.
  let { onerror, onnote }: {
    onerror: (m: string) => void;
    onnote: (m: string, action?: { label: string; run: () => void } | null) => void;
  } = $props();

  // the page opens on today every time the section opens: a stale day is how a value lands on the wrong date
  let today = $state(api.localDay());
  let range: BodyRange = $state('3m');
  const ranges: BodyRange[] = ['2w', '1m', '3m', '6m', '1y', 'all'];
  const rangeShort: Record<BodyRange, string> = $derived({ '2w': tx('2W'), '1m': tx('1M'), '3m': tx('3M'), '6m': tx('6M'), '1y': tx('1Y'), all: tx('All') });
  const rangeName: Record<BodyRange, string> = $derived({ '2w': tx('2 weeks'), '1m': tx('1 month'), '3m': tx('3 months'), '6m': tx('6 months'), '1y': tx('1 year'), all: tx('All time') });
  let asTable = $state(false);
  let panel: HTMLElement | undefined = $state();
  let view: BodyView | null = $state(null);
  let busy = $state(false);
  let loadError = $state('');
  let logging = $state(false);
  let editing: BodyRow | null = $state(null);
  let managing = $state(false);
  let menu: { x: number; y: number; items: MenuItem[] } | null = $state(null);
  let opener: HTMLElement | undefined;
  let seq = 0;
  /** until when the page offers the crate's one undo (10 s, as the toast stays) */
  let pending: { until: number } | null = null;

  async function load() {
    const mine = ++seq; // a slower older answer never replaces a newer one
    busy = true;
    try {
      const v = await api.bodyView(range, today);
      if (mine === seq) { view = v; loadError = ''; }
    } catch (e) {
      if (mine === seq) loadError = api.reason(e);
      onerror(String(e));
    } finally {
      if (mine === seq) busy = false;
    }
  }
  $effect(() => {
    range;
    today;
    untrack(load);
  });
  /** back from a long absence (or past midnight): re-read today, so the chart's edge and the dialogs' day move on (WR-03) */
  function visible() {
    if (document.visibilityState !== 'visible') return;
    const now = api.localDay();
    if (now !== today) today = now;
  }

  /** "Nov 15", from the day key's own parts (never parsed as a date string, that is UTC), with the year when it isn't this one */
  function dateOf(key: string) {
    const [y, m, d] = key.split('-').map(Number);
    const opts: Intl.DateTimeFormatOptions = { month: 'short', day: 'numeric' };
    if (y !== Number(today.slice(0, 4))) opts.year = 'numeric';
    return new Date(y, m - 1, d).toLocaleDateString(formatLocale(), opts);
  }

  async function undo() {
    if (!pending || Date.now() > pending.until) return;
    pending = null;
    try {
      seq++; // a load started before the undo never replaces its answer
      view = await api.undoBody(range, today);
      onnote(tx('Put back'));
    } catch (e) {
      onerror(tx('Couldn\'t undo that: {reason}. Your changes are unchanged.', { reason: api.reason(e) }));
      load();
    }
  }

  function logged(r: BodyLogged, m: MeasureOption, day: string) {
    seq++; // an older load never replaces what the save just showed
    if (r.view) view = r.view;
    else load();
    pending = { until: Date.now() + 10000 };
    const name = measureName(m.id, m.name); // the translated name, as the rest of the page shows it; German keeps its noun capital
    onnote(tx('Logged {toLowerCase} {text} for {dateOf}', { toLowerCase: ui.code === 'de' ? name : name.toLowerCase(), text: r.text, dateOf: dateOf(day) }), { label: tx('Undo'), run: undo });
  }

  function edited(r: BodyLogged, day: string) {
    seq++;
    if (r.view) view = r.view;
    else load();
    pending = { until: Date.now() + 10000 };
    onnote(tx('Updated measurements for {dateOf}', { dateOf: dateOf(day) }), { label: tx('Undo'), run: undo });
  }

  /** the row's date button gets focus back; the row is still there because a day is never removed by an edit */
  function closeEdit() {
    const day = editing?.day;
    editing = null;
    queueMicrotask(() => document.querySelector<HTMLElement>(`[data-day="${CSS.escape(day ?? '')}"]`)?.focus());
  }

  function more(e: MouseEvent) {
    const button = e.currentTarget as HTMLElement;
    const r = button.getBoundingClientRect();
    menu = { x: r.right - 220, y: r.bottom + 8, items: [{ label: tx('Manage Measures…'), icon: 'gear', disabled: !!view?.read_only, run: () => { opener = button; managing = true; } }] };
  }
  // Right-click: the page's actions on the title, "Edit This Day" on a measurement row
  function pageMenu(e: MouseEvent) {
    const at = menuAt(e);
    if (!at) return;
    const button = e.currentTarget as HTMLElement;
    const ro = !!view?.read_only;
    const items: MenuItem[] = [
      { label: tx('Log Measurement…'), icon: 'plus', disabled: ro, run: () => { opener = button; logging = true; } },
      { label: tx('Manage Measures…'), icon: 'gear', disabled: ro, run: () => { opener = button; managing = true; } },
    ];
    if (view?.chart) items.push('sep', { label: asTable ? tx('Show Chart') : tx('Show as Table'), icon: 'trend', run: toggleTable });
    menu = { ...at, items };
  }
  function rowMenu(e: MouseEvent, r: BodyRow) {
    const at = menuAt(e);
    if (at) menu = { ...at, items: [{ label: tx('Edit This Day…'), icon: 'pencil', disabled: !!view?.read_only, run: () => (editing = r) }] };
  }
  function closeManage() {
    managing = false;
    queueMicrotask(() => opener?.focus());
  }

  /** an archive has its own Undo: restore the measure (the diary's undo slot is not involved, so the weigh-in Undo stays valid) */
  function archived(v: BodyView, m: MeasureOption) {
    seq++;
    view = v;
    onnote(tx('Archived {name}', { name: m.name }), {
      label: tx('Undo'),
      run: async () => {
        try {
          seq++;
          view = await api.archiveMeasure(m.id, false, range, today);
          onnote(tx('Put back'));
        } catch (e) {
          onerror(tx('Couldn\'t undo that: {reason}. Your changes are unchanged.', { reason: api.reason(e) }));
          load();
        }
      },
    });
  }

  /** swap the chart and its table; focus moves to the swapped-in content so a keyboard user lands on it */
  async function toggleTable() {
    asTable = !asTable;
    await tick();
    panel?.focus();
  }

  function openLog(e: MouseEvent) {
    if (view?.read_only) return;
    opener = e.currentTarget as HTMLElement;
    logging = true;
  }
  function closeLog() {
    logging = false;
    queueMicrotask(() => opener?.focus()); // after the modal is gone: while it is open the page behind is inert
  }
</script>

<svelte:document onvisibilitychange={visible} />

<div class="body-page" aria-busy={busy}>
  <div class="title" role="group" aria-label={tx('Body')} oncontextmenu={pageMenu}>
    <h1>{tx('Body')}</h1>
    <span class="actions">
      <button type="button" class="btn primary" aria-disabled={view?.read_only ? 'true' : undefined} title={view?.read_only ?? undefined} onclick={openLog}>{tx('Log Measurement')}</button>
      <button type="button" class="icon" aria-label={tx('More body actions')} aria-haspopup="menu" onclick={more}><Icon name="more" size={18} /></button>
    </span>
  </div>

  {#if loadError}
    <div class="notice" role="alert">
      <Icon name="warn" size={16} />
      <p>{tx('Couldn\'t open your body log: {loadError}. Press Try Again, or restart Tiffin if it keeps happening.', { loadError })}</p>
      <button type="button" class="btn ghost" onclick={load}>{tx('Try Again')}</button>
    </div>
  {/if}
  {#if view?.read_only}
    <div class="notice" role="alert"><Icon name="warn" size={16} /><p>{view.read_only}</p></div>
  {/if}

  {#if view}
    {#if view.empty}
      <div class="empty">
        <span class="etile"><Icon name="trend" size={30} /></span>
        <p class="fine">{tx('Nothing logged yet.')}</p>
        <p>{tx('Log your weight to see your trend, or add a waist or body-fat measurement.')}</p>
      </div>
    {:else}
      {#if view.headline}
        <section class="headline" aria-label={tx('Weight trend')}>
          <span class="caps fine" aria-hidden="true">{tx('Trend')}</span>
          <p class="figure" aria-hidden="true">
            <span class="num trend">{view.trend_text}</span>
            {#if view.rate_text}<span class="fine rate">{view.rate_text}</span>{/if}
          </p>
          <span class="sr">{view.headline}</span>
          {#if view.forecast}<p class="fine">{view.forecast}</p>{/if}
          <p class="fine quiet">{view.note}</p>
        </section>
      {/if}

      {#if view.chart}
        {@const c = view.chart}
        <section aria-label={tx('Weight chart')}>
          <div class="controls">
            <Segmented options={ranges} value={range} onchange={(r) => (range = r)} label={tx('Chart range')} title={tx('Chart range')}>
              {#snippet item(r)}<span aria-hidden="true" title={rangeName[r]}>{rangeShort[r]}</span><span class="sr">{rangeName[r]}</span>{/snippet}
            </Segmented>
            <button type="button" class="btn ghost" onclick={toggleTable}>{asTable ? tx('Show Chart') : tx('Show as Table')}</button>
          </div>
          <div class="panel" bind:this={panel} tabindex="-1">
            <LineChart
              points={c.points}
              xMin={c.x_min}
              xMax={c.x_max}
              yMin={c.y_min}
              yMax={c.y_max}
              goal={c.goal}
              goalText={c.goal_text}
              label={c.label}
              unitText={c.unit_text}
              emptyText={c.empty_text}
              table={c.table}
              {asTable}
            />
          </div>
        </section>
      {/if}

      <section>
        <h2 class="h-section" id="measurements-h">{tx('Measurements')}</h2>
        <!-- a sideways-scrolling area has to take the keyboard, or a wide table can't be read without a mouse -->
        <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
        <div class="scroll" tabindex="0" role="region" aria-label={tx('Measurements')}>
          <table>
            <thead>
              <tr>
                <th scope="col" class="date caps">{tx('Date')}</th>
                {#each view.columns as c (c.id)}
                  <th scope="col" class="caps">{measureName(c.id, c.name)}{#if c.unit_text}<span class="unit">&nbsp;{c.unit_text}</span>{/if}</th>
                {/each}
              </tr>
            </thead>
            <tbody>
              {#each view.rows as r (r.day)}
                <!-- the whole row takes a click (not the end of a drag that selected its text); the date button is its keyboard and screen-reader way in (Enter, Space) -->
                <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
                <tr onclick={() => { if (!view?.read_only && !getSelection()?.toString()) editing = r; }} oncontextmenu={(e) => rowMenu(e, r)}>
                  <th scope="row" class="date"><button type="button" class="rowbtn" data-day={r.day} aria-disabled={view.read_only ? 'true' : undefined} title={view.read_only ?? undefined} aria-label={tx('Edit measurements for {date_text}', { date_text: r.date_text })}>{r.date_text}</button></th>
                  {#each r.cells as cell}
                    <td class="num">{#if cell != null}{cell}{:else}<span aria-hidden="true">–</span><span class="sr">{tx('not logged')}</span>{/if}</td>
                  {/each}
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      </section>
    {/if}
  {/if}
</div>

{#if editing && view}
  <EditMeasurementsDialog {view} row={editing} dateText={editing.date_text} {today} {range} onclose={closeEdit} onsaved={edited} {onerror} />
{/if}
{#if managing && view}
  <ManageMeasuresDialog {view} {range} {today} onclose={closeManage} onview={(v) => { seq++; view = v; }} onarchived={archived} />
{/if}
{#if menu}<Menu x={menu.x} y={menu.y} items={menu.items} onclose={() => (menu = null)} />{/if}

{#if logging && view}
  <LogMeasurementDialog {view} {today} {range} onclose={closeLog} onlogged={logged} {onerror} />
{/if}

<style>
  /* the column is 840 px of content; the one layout threshold is this column's own width, never the window's */
  .body-page { container-type: inline-size; max-width: 904px; margin: 0 auto; padding: 0 32px 64px; font-size: 0.90625rem; line-height: 1.45; }
  .fine { margin: 0; font-size: 0.875rem; line-height: 1.4; color: var(--ink-2); }
  .quiet { color: var(--ink-3); }
  .title { display: flex; align-items: center; justify-content: space-between; gap: 16px; min-height: 64px; }
  h1 { margin-block: 0 0; margin-inline: 4px 8px; font: var(--w-bold) 1.5rem var(--font-display); letter-spacing: -0.018em; color: var(--body-ink); }
  section { margin-top: 40px; }
  p { margin: 0; }
  .btn[aria-disabled='true'], .rowbtn[aria-disabled='true'] { opacity: 0.5; }
  .actions { display: flex; align-items: center; gap: 8px; }
  .icon { display: grid; place-items: center; width: 32px; height: 32px; border-radius: 9px; color: var(--accent-text); }
  .icon:hover { background: var(--accent-wash); }

  .notice { display: flex; align-items: flex-start; gap: 16px; margin: 8px 0 0; padding: 8px 16px; border-radius: 14px; background: var(--warn-wash); color: var(--warn); }
  .notice :global(svg) { flex: none; margin-top: 4px; }
  .notice p { flex: 1; }

  .empty { display: flex; flex-direction: column; align-items: center; gap: 8px; margin-top: 64px; text-align: center; color: var(--ink-2); }
  .etile { display: inline-grid; place-items: center; width: 64px; height: 64px; margin-bottom: 8px; border-radius: 18px; color: #fff; background: var(--tile-body); box-shadow: var(--shadow-lift); }

  .headline { display: flex; flex-direction: column; align-items: flex-start; gap: 4px; }
  .figure { display: flex; flex-wrap: wrap; align-items: baseline; gap: 4px 16px; }
  .trend { font-size: 1.625rem; line-height: 1.1; color: var(--body-ink); }

  .controls { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 8px 16px; margin-bottom: 16px; } /* wraps when a language's range chips leave no room for the button */
  .panel { padding: 16px; border-radius: 14px; background: var(--card); box-shadow: inset 0 0 0 1px var(--rule); outline: none; }
  .panel:focus-visible { outline: 2px solid var(--focus-ring); outline-offset: 2px; }
  .scroll { overflow-x: auto; border-top: 1px solid var(--rule); }
  table { width: 100%; border-collapse: separate; border-spacing: 0; }
  th, td { min-width: 88px; height: 48px; padding: 8px 16px; text-align: end; white-space: nowrap; border-bottom: 1px solid var(--rule); }
  thead th { font-size: 0.8125rem; color: var(--ink-2); }
  .unit { font-family: var(--font-text); font-weight: var(--w-text); text-transform: none; letter-spacing: 0; color: var(--ink-3); }
  .date { position: sticky; inset-inline-start: 0; min-width: 112px; width: 112px; padding-inline-start: 0; text-align: start; background: var(--page); font-weight: var(--w-text); }
  tbody th.date { font-weight: var(--w-semi); }
  tbody tr:hover > * { background: var(--well); }
  tbody tr:hover th.date { background: var(--well); }
  .rowbtn { padding: 0; font: inherit; color: inherit; text-align: start; border-radius: 4px; }
  .rowbtn:focus-visible { outline: 2px solid var(--focus-ring); outline-offset: 2px; }
  td.num { font-size: 0.90625rem; }
</style>
