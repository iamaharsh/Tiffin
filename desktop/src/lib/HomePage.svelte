<script lang="ts">
  import { tx } from './i18n.svelte';
  import { tick, untrack } from 'svelte';
  import Icon from './Icon.svelte';
  import LineChart from './LineChart.svelte';
  import Meter from './Meter.svelte';
  import Segmented from './Segmented.svelte';
  import StackedBars from './StackedBars.svelte';
  import { pushLayer } from './back';
  import * as api from './api';
  import type { BodyRange, HomeView, MacroGoal, Section } from './api';

  // Home: today at a glance, what's planned, what was logged lately, how often the macro goals were met, the streak and
  // two charts. Every number and sentence is the crate's; the page lays them out. Nothing judges a day: over is amber words.
  let { onerror, ongoto }: {
    onerror: (m: string) => void;
    /** opens another section (Diary, Targets, Meal Plan) */
    ongoto: (s: Section, log?: 'food' | 'exercise' | 'weight') => void;
  } = $props();

  // the + button: always on screen, fans out round buttons that open the Diary's own Add dialogs
  let fab = $state(false);
  const logs = $derived([['food', tx('Log Food'), 'list'], ['exercise', tx('Log Exercise'), 'flame'], ['weight', tx('Log Weight'), 'trend']] as const);
  $effect(() => { if (fab) return pushLayer(() => (fab = false)); }); // the phone's back key closes the fan (back.ts)

  // the page opens on today and re-reads it when the window comes back: a stale day shows yesterday's numbers as today's
  let today = $state(api.localDay());
  let range: BodyRange = $state('2w');
  const ranges: BodyRange[] = ['2w', '1m', '3m', '6m', '1y', 'all'];
  const rangeShort: Record<BodyRange, string> = $derived({ '2w': tx('2W'), '1m': tx('1M'), '3m': tx('3M'), '6m': tx('6M'), '1y': tx('1Y'), all: tx('All') });
  const rangeName: Record<BodyRange, string> = $derived({ '2w': tx('2 weeks'), '1m': tx('1 month'), '3m': tx('3 months'), '6m': tx('6 months'), '1y': tx('1 year'), all: tx('All time') });
  let view: HomeView | null = $state(null);
  let busy = $state(false);
  let loadError = $state('');
  let asTable = $state(false);
  let charts: HTMLElement | undefined = $state();
  let seq = 0;

  async function load() {
    const mine = ++seq; // a slower older answer never replaces a newer one
    busy = true;
    try {
      const v = await api.homeView(range, today);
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
  function visible() {
    if (document.visibilityState !== 'visible') return;
    const now = api.localDay();
    if (now !== today) today = now;
  }
  /** swap the charts and their tables; focus moves to the swapped-in content so a keyboard user lands on it */
  async function toggleTable() {
    asTable = !asTable;
    await tick();
    charts?.focus();
  }
  const macros = (b: NonNullable<HomeView['budget']>): [string, MacroGoal, 'protein' | 'carbs' | 'fat'][] => [
    [tx('Protein'), b.protein, 'protein'],
    [tx('Net Carbs'), b.carbs, 'carbs'],
    [tx('Fat'), b.fat, 'fat'],
  ];
  // a weigh-in's title is the crate's word "Weight"; a food or an activity keeps the name the person gave it
  const recentName = (r: HomeView['recent'][number]) => (r.kind === 'weight' ? tx(r.title) : r.title);
  // what a Recent row is, at a glance: the icon and its section colour say it before the title is read
  const recentIcon = { food: 'list', exercise: 'flame', weight: 'trend' } as const;
</script>

<svelte:document onvisibilitychange={visible} />
<svelte:window onkeydown={(e) => { if (e.key === 'Escape') fab = false; }} />

<div class="home-page" aria-busy={busy}>
  <div class="title">
    <h1>{tx('Home')}</h1>
    {#if view}<p class="fine">{view.date_text}</p>{/if}
  </div>

  {#if loadError}
    <div class="notice" role="alert">
      <Icon name="warn" size={16} />
      <p>{tx('Couldn\'t open your dashboard: {loadError}. Press Try Again, or restart Tiffin if it keeps happening.', { loadError })}</p>
      <button type="button" class="btn ghost" onclick={load}>{tx('Try Again')}</button>
    </div>
  {/if}

  {#if view}
    {@const b = view.budget}
    <section class="bar" aria-labelledby="today-h">
      <h2 class="sr" id="today-h">{tx('Today')}</h2>
      {#if b}
        <div class="today">
          <div class="rem" class:over={b.over}>
            <span class="caps lab">{tx(b.label)}</span>
            <p class="figure">{#if b.figure_text == null}<span aria-hidden="true">–</span>{:else}<span class="num">{b.figure_text}</span>{/if}{#if b.figure != null}<span class="unit">{tx('kcal')}</span>{/if}</p>
            <span class="sr">{b.said}</span>
          </div>
          <div class="meters">
            {#each macros(b) as [name, g, tone] (name)}
              <div class="macro" class:over={g.over}>
                <span class="caps lab">{name}</span>
                <span class="fine">{#if g.eaten == null}<span aria-hidden="true">–</span><span class="sr">{tx('not reported for some foods')}</span>{:else}<span class="num">{g.eaten.toLocaleString('en-US', { maximumFractionDigits: 20 })}</span>{/if}&nbsp;{g.unit_text}</span>
                <Meter value={g.eaten} goal={g.goal} label={name} {tone} said={g.said} over={g.over} />
              </div>
            {/each}
          </div>
        </div>
        <details class="more"><summary>{tx('How it adds up')}</summary><p class="fine">{b.formula}</p></details>
      {:else}
        <p class="fine">{view.budget_note ?? tx('Set a daily calorie target to see what\'s left each day.')}</p>
      {/if}
      <div class="links">
        <button type="button" class="btn ghost" onclick={() => ongoto('diary')}>{tx('Open Diary')}</button>
        {#if !b && view.budget_state !== 'unavailable'}<button type="button" class="btn ghost" onclick={() => ongoto('targets')}>{tx('Set Your Targets')}</button>{/if}
      </div>
    </section>

    <div class="cols">
      <section aria-labelledby="planned-h">
        <h2 class="h-section" id="planned-h">{tx('Planned Today')}</h2>
        {#if view.planned.length}
          <ul class="list">
            {#each view.planned as m (m.meal_id)}
              <li>
                <span class="name" title={m.name}>{m.name}</span>
                <span class="fine">{tx(m.slot_label)}{#if m.kcal_text} · <span class="num">{m.kcal_text}</span>{/if}</span>
                {#if m.note}<span class="fine quiet">{m.note}</span>{/if}
              </li>
            {/each}
          </ul>
        {:else}
          <p class="fine">{tx('Nothing planned for today.')}</p>
          <button type="button" class="btn ghost inline" onclick={() => ongoto('meals')}>{tx('Open Meal Plan')}</button>
        {/if}
      </section>

      <section aria-labelledby="recent-h">
        <h2 class="h-section" id="recent-h">{tx('Recent')}</h2>
        {#if view.recent.length}
          <ul class="list">
            {#each view.recent as r, i (i)}
              <li class="ev">
                <span class="mark {r.kind}" aria-hidden="true"><Icon name={recentIcon[r.kind]} size={16} /></span>
                <span class="ev-text"><span class="name" title={recentName(r)}>{recentName(r)}</span><span class="fine">{r.detail} · {r.when_text}</span></span>
              </li>
            {/each}
          </ul>
        {:else}
          <p class="fine">{tx('Nothing logged in the last week.')}</p>
          <button type="button" class="btn ghost inline" onclick={() => ongoto('diary')}>{tx('Open Diary')}</button>
        {/if}
      </section>
    </div>

    <div class="cols">
      <section aria-labelledby="goals-h">
        <h2 class="h-section" id="goals-h">{tx('Macro Goals Met')}</h2>
        {#if view.rates_note}
          <p class="fine">{view.rates_note}</p>
        {:else if view.hit_rates.every((r) => r.pct == null)}
          <!-- nothing to judge in any range: say it once, not six times -->
          <p class="fine">{view.hit_rates[0]?.text ?? ''}</p>
          <details class="more"><summary>{tx('How this is counted')}</summary><p class="fine">{tx('Days with protein, net carbs and fat each within 20% of that day\'s goal. Today counts once it\'s over.')}</p></details>
        {:else}
          <ul class="rates">
            {#each view.hit_rates as r (r.id)}
              <li>
                <span class="caps lab">{tx(r.label)}</span>
                <!-- no rate yet: the dash is for the eye; the text beside it says why ("No days to judge yet") -->
                <span class="pct num" aria-hidden={r.pct == null ? 'true' : undefined}>{r.pct == null ? '–' : `${r.pct}%`}</span>
                <span class="fine">{r.text}</span>
              </li>
            {/each}
          </ul>
          <details class="more"><summary>{tx('How this is counted')}</summary><p class="fine">{tx('Days with protein, net carbs and fat each within 20% of that day\'s goal. Today counts once it\'s over.')}</p></details>
        {/if}
      </section>

      <section aria-labelledby="streak-h">
        <h2 class="h-section" id="streak-h">{tx('Streak')}</h2>
        <p class="streak num" aria-hidden="true">{view.streak}</p>
        <p class="fine">{view.streak_text}</p>
      </section>
    </div>

    <section aria-label={tx('Charts')}>
      <div class="controls">
        <Segmented options={ranges} value={range} onchange={(r) => (range = r)} label={tx('Chart range')} title={tx('Chart range')}>
          {#snippet item(r)}<span aria-hidden="true" title={rangeName[r]}>{rangeShort[r]}</span><span class="sr">{rangeName[r]}</span>{/snippet}
        </Segmented>
        <button type="button" class="btn ghost" onclick={toggleTable}>{asTable ? tx('Show Charts') : tx('Show as Tables')}</button>
      </div>
      <div class="panels" bind:this={charts} tabindex="-1">
        <div class="panel">
          <h2 class="h-section">{tx('Calories')}</h2>
          <StackedBars bars={view.energy.bars} xMin={view.energy.x_min} xMax={view.energy.x_max} yMax={view.energy.y_max} label={view.energy.label} emptyText={view.energy.empty_text} table={view.energy.table} {asTable} />
        </div>
        <div class="panel">
          <h2 class="h-section">{tx('Weight Change')}{#if view.weight_change_text}<span class="unit">&nbsp;{view.weight_change_text}</span>{/if}</h2>
          <LineChart points={view.weight.points} xMin={view.weight.x_min} xMax={view.weight.x_max} yMin={view.weight.y_min} yMax={view.weight.y_max} goal={view.weight.goal} goalText={view.weight.goal_text} label={view.weight.label} unitText={view.weight.unit_text} emptyText={view.weight.empty_text} table={view.weight.table} {asTable} rawHeading={null} trendHeading={tx('Change')} />
        </div>
      </div>
    </section>
  {/if}

  <!-- zero-height and sticky, so the button rides the bottom of the scrolling page without any scrolling to reach it -->
  <div class="fab-dock">
    <div class="fab">
      {#if fab}
        <ul class="opts">
          {#each logs as [kind, name, icon] (kind)}
            <li><span class="tip">{name}</span><button type="button" class="round" aria-label={name} onclick={() => { fab = false; ongoto('diary', kind); }}><Icon name={icon} size={22} /></button></li>
          {/each}
        </ul>
      {/if}
      <button type="button" class="round main" class:open={fab} aria-expanded={fab} aria-label={fab ? tx('Close log options') : tx('Log something')} onclick={() => (fab = !fab)}><Icon name="plus" size={26} /></button>
    </div>
  </div>
</div>

<style>
  /* the column is 840 px of content; the one layout threshold is this column's own width, never the window's */
  .home-page { container-type: inline-size; max-width: 904px; margin: 0 auto; padding: 0 32px 64px; font-size: 0.90625rem; line-height: 1.45; }
  .fine { margin: 0; font-size: 0.875rem; line-height: 1.4; color: var(--ink-2); }
  .quiet { color: var(--ink-3); }
  .sub { margin: 0 0 4px; font: var(--w-bold) 0.9375rem/1.3 var(--font-display); color: var(--ink-2); }
  .title { display: flex; align-items: baseline; justify-content: space-between; gap: 16px; min-height: 64px; padding-top: 16px; }
  h1 { margin-block: 0 0; margin-inline: 4px 8px; font: var(--w-bold) 1.5rem var(--font-display); letter-spacing: -0.018em; color: var(--home-ink); }
  section { margin-top: 40px; } /* more room above a heading than below it, so each section reads as one group */
  p { margin: 0; }
  .unit { font-family: var(--font-text); font-weight: var(--w-text); text-transform: none; letter-spacing: 0; color: var(--ink-3); font-size: 0.875rem; }
  .lab { font-size: 0.8125rem; color: var(--ink-2); }

  .notice { display: flex; align-items: flex-start; gap: 16px; margin: 8px 0 0; padding: 8px 16px; border-radius: 14px; background: var(--warn-wash); color: var(--warn); }
  .notice :global(svg) { flex: none; margin-top: 4px; }
  .notice p { flex: 1; }

  .bar { margin-top: 8px; padding: 16px 24px; border-radius: 14px; background: var(--card); box-shadow: var(--shadow-card), inset 0 0 0 1px var(--rule); }
  .today { display: flex; flex-wrap: wrap; gap: 16px 32px; }
  .rem { display: flex; flex-direction: column; gap: 4px; min-width: 160px; }
  .figure { font: var(--w-heavy) 2.375rem var(--font-display); line-height: 1.05; color: var(--ink); } /* the one number the page is for */
  .rem.over .lab, .rem.over .figure, .macro.over .fine { color: var(--warn); }
  .meters { flex: 1; display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 16px; min-width: 280px; }
  .macro { display: flex; flex-direction: column; gap: 4px; min-width: 0; }
  .links { display: flex; flex-wrap: wrap; gap: 8px 16px; margin-top: 8px; }
  .links .btn, .inline { height: auto; min-height: 0; padding: 0; }
  .inline { margin-top: 8px; }

  /* a note that explains a number: closed until asked for, so the page shows the figures and not the sentences about them */
  .more { margin-top: 12px; }
  .more summary { display: inline-flex; align-items: center; gap: 6px; min-height: 28px; list-style: none; font-size: 0.875rem; font-weight: var(--w-semi); color: var(--ink-2); }
  .more summary::-webkit-details-marker { display: none; }
  .more summary::before { content: ''; width: 6px; height: 6px; border: solid currentColor; border-width: 0 2px 2px 0; rotate: calc(45deg - 90deg * var(--dir)); transition: rotate 120ms var(--ease-out); } /* closed: points along the reading direction (-45deg, or 135deg right to left) */
  .more[open] summary::before { rotate: 45deg; }
  .more p { margin-top: 4px; }
  @media (pointer: coarse) { .more summary { min-height: 44px; } }

  .cols { display: grid; grid-template-columns: 1fr 1fr; gap: 0 32px; }
  .list { display: flex; flex-direction: column; margin: 0; padding: 0; list-style: none; border-top: 1px solid var(--rule); }
  .list li { display: flex; flex-direction: column; gap: 2px; padding: 10px 0; border-bottom: 1px solid var(--rule); min-width: 0; }
  .name { font: var(--w-bold) 0.9375rem/1.3 var(--font-display); color: var(--ink); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }

  /* Recent: a coloured mark per kind (food and exercise are the Diary's, a weigh-in is Body's), white icon on top like the sidebar tiles */
  .list li.ev { flex-direction: row; align-items: center; gap: 12px; }
  .ev-text { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
  .mark { flex: none; display: grid; place-items: center; width: 34px; height: 34px; border-radius: 10px; color: #fff; background: var(--tile-diary); }
  .mark.weight { background: var(--tile-body); }

  .rates { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 16px; margin: 0; padding: 0; list-style: none; }
  .rates li { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
  .pct { font: var(--w-heavy) 1.5rem var(--font-display); line-height: 1.2; color: var(--ink); }
  .streak { font: var(--w-heavy) 2.375rem var(--font-display); line-height: 1.05; color: var(--home-ink); margin-bottom: 4px; }

  .controls { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 8px 16px; margin-bottom: 16px; }
  .controls .btn { white-space: nowrap; }
  .panels { display: flex; flex-direction: column; gap: 16px; outline: none; border-radius: 14px; }
  .panels:focus-visible { outline: 2px solid var(--focus-ring); outline-offset: 2px; }
  .panel { padding: 16px; border-radius: 14px; background: var(--card); box-shadow: inset 0 0 0 1px var(--rule); }
  .panel .h-section { margin-bottom: 8px; font-size: 1.125rem; }

  .fab-dock { position: sticky; bottom: 24px; height: 0; z-index: 5; }
  .fab { position: absolute; inset-inline-end: 0; bottom: 0; display: flex; flex-direction: column; align-items: flex-end; gap: 12px; }
  /* each row hugs the right edge, so the circles stack in one column; the end padding centres them over the 56px + (half the size difference) */
  .opts { display: flex; flex-direction: column; gap: 12px; margin: 0; padding-block: 0 0; padding-inline: 0 4px; list-style: none; }
  .opts li { display: flex; align-items: center; justify-content: flex-end; gap: 12px; }
  .tip { padding: 4px 12px; border-radius: 8px; background: var(--card); box-shadow: var(--shadow-card), inset 0 0 0 1px var(--rule); font-size: 0.875rem; font-weight: var(--w-semi); color: var(--ink); }
  .round { display: grid; place-items: center; width: 48px; height: 48px; border-radius: 50%; color: var(--ink); background: var(--card); box-shadow: var(--shadow-card), inset 0 0 0 1px var(--rule); }
  .round.main { width: 56px; height: 56px; color: #fff; background: var(--tile-diary); }
  .round.main :global(svg) { transition: rotate 160ms var(--ease-out); }
  .round.main.open :global(svg) { rotate: 45deg; }
  @media (pointer: coarse) { .round { width: 52px; height: 52px; } .opts { padding-inline-end: 2px; } }
  /* under 640 px of its own width the two-column rows stack and the three-across grids drop to two across */
  @container (max-width: 639px) {
    .cols { grid-template-columns: 1fr; }
    .meters, .rates { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  }
  /* phone: the 32px desktop gutters cost a tenth of the screen's width */
  @media (max-width: 720px) {
    .home-page { padding-inline: 16px; }
    .bar { padding: 16px; }
  }
</style>
