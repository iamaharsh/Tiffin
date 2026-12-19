<script lang="ts">
  import { tx, ui, languages } from './i18n.svelte';
  import Tx from './Tx.svelte';
  import { untrack } from 'svelte';
  import { fade } from 'svelte/transition';
  import Icon from './Icon.svelte';
  import Photo from './Photo.svelte';
  import Segmented from './Segmented.svelte';
  import Menu, { type MenuItem } from './Menu.svelte';
  import ApplyMenuDialog from './ApplyMenuDialog.svelte';
  import PlanRecipeDialog from './PlanRecipeDialog.svelte';
  import * as api from './api';
  import { copyRich, dayName, mealPlanText } from './copy';
  import type { Card, Category, Meal, MealType, MenuOut } from './api';

  let { today, categories, onopen, onplan, onerror, onnote }: {
    today: number;
    categories: Category[];
    onopen: (recipeId: number) => void;
    /** make a grocery list for these days */
    onplan: (from: number, to: number) => void;
    onerror: (m: string) => void;
    onnote: (m: string, action?: { label: string; run: () => void } | null) => void;
  } = $props();

  const remembered = (k: string) => { try { return localStorage.getItem(k); } catch { return null; } };
  const remember = (k: string, v: string) => { try { localStorage.setItem(k, v); } catch { /* private mode */ } };

  type View = 'day' | 'week' | 'month';
  // A phone opens on the Day view (a week is seven slivers there) and remembers its own choice, apart from the PC's: this page used to store
  // "week" on its first visit whether anyone chose it or not, so an old value would keep a phone on Week.
  const viewKey = matchMedia('(max-width: 720px)').matches ? 'meal-view-phone' : 'meal-view';
  let view: View = $state((remembered(viewKey) as View) || (viewKey === 'meal-view' ? 'week' : 'day'));
  // svelte-ignore state_referenced_locally
  let anchor = $state(today);
  let meals: Meal[] = $state([]);
  let menu: { x: number; y: number; items: MenuItem[] } | null = $state(null);
  // "Add a Menu…": the saved menus, and the first day suggested for Day 1
  let applying: { menus: MenuOut[]; start: number } | null = $state(null);
  // the recipe picker sheet, opened from an empty slot or a day's "+"
  let choosing: { day: number; kind: MealType | null } | null = $state(null);

  // the recipe picker on the right
  let shelf = $state('all');
  let search = $state('');
  let recipes: Card[] = $state([]);
  let pick: Card | null = $state(null);
  let dropDay: number | null = $state(null);
  let dropKind: MealType | null = $state(null);

  const kinds: MealType[] = ['Breakfast', 'Lunch', 'Dinner', 'Snack'];
  const DAY = 86400000;
  const wd = (d: number) => (((d + 4) % 7) + 7) % 7; // 0 = Sunday, like the classic app
  const ymd = (d: number) => { const x = new Date(d * DAY); return [x.getUTCFullYear(), x.getUTCMonth(), x.getUTCDate()]; };
  const dayOf = (y: number, m: number, dd: number) => Math.round(Date.UTC(y, m, dd) / DAY);

  const grid = $derived.by(() => {
    if (view === 'day') return { from: anchor, to: anchor, days: [anchor] };
    if (view === 'week') { const s = anchor - wd(anchor); return { from: s, to: s + 6, days: Array.from({ length: 7 }, (_, i) => s + i) }; }
    const [y, m] = ymd(anchor);
    const first = dayOf(y, m, 1);
    const count = new Date(Date.UTC(y, m + 1, 0)).getUTCDate();
    const start = first - wd(first);
    const rows = Math.ceil((wd(first) + count) / 7);
    return { from: start, to: start + rows * 7 - 1, days: Array.from({ length: rows * 7 }, (_, i) => start + i), month: m, first, last: first + count - 1 };
  });
  const title = $derived.by(() => {
    if (view === 'day') return api.dayLabel(anchor, { weekday: 'long', month: 'long', day: 'numeric' });
    if (view === 'week') {
      const [, m1] = ymd(grid.from), [, m2] = ymd(grid.to);
      return `${api.dayLabel(grid.from, { month: 'long', day: 'numeric' })} – ${api.dayLabel(grid.to, m1 === m2 ? { day: 'numeric' } : { month: 'long', day: 'numeric' })}`;
    }
    return api.dayLabel(anchor, { month: 'long', year: 'numeric' });
  });
  // the days a "grocery list for what's shown" or "clear" covers (a month means its own days)
  const shown = $derived(view === 'month' && grid.first != null ? [grid.first, grid.last!] : [grid.from, grid.to]);

  async function load() {
    try {
      meals = await api.meals(grid.from, grid.to);
    } catch (e) {
      onerror(String(e));
    }
  }
  $effect(() => { grid.from; grid.to; untrack(load); });
  $effect(() => { remember(viewKey, view); });
  $effect(() => {
    const v = shelf, q = search;
    api.list(v, q, 0).then((c) => (recipes = c), (e) => onerror(String(e)));
  });

  const on = (d: number) => meals.filter((m) => m.day === d);
  function step(dir: number) {
    if (view === 'day') anchor += dir;
    else if (view === 'week') anchor += 7 * dir;
    else { const [y, m] = ymd(anchor); anchor = dayOf(y, m + dir, 1); }
  }

  async function act(job: Promise<unknown>, msg = '', action: { label: string; run: () => void } | null = null) {
    try {
      await job;
      if (msg) onnote(msg, action);
    } catch (e) {
      onerror(String(e));
    }
    await load();
  }
  const add = (recipe: { id: number; name: string }, day: number, kind: MealType | null = null) => act(api.addMeal(recipe.id, day, kind));

  async function remove(ids: number[], from: number | null = null, to: number | null = null) {
    try {
      const gone = await api.removeMeals(ids, from, to);
      if (gone.length) onnote(gone.length === 1 ? tx('Removed {name}', { name: gone[0].name }) : tx('Cleared {length} meals', { length: gone.length }), { label: tx('Undo'), run: () => act(api.restoreMeals(gone), tx('Put back')) });
      else onnote(tx('No meals to clear here'));
    } catch (e) {
      onerror(String(e));
    }
    await load();
  }

  // ---- dragging: a recipe from the picker, or a meal to another day ----
  function dragRecipe(e: DragEvent, c: Card) {
    e.dataTransfer!.setData('application/x-recipe', String(c.id));
    e.dataTransfer!.effectAllowed = 'copy';
  }
  function dragMeal(e: DragEvent, m: Meal) {
    e.dataTransfer!.setData('application/x-meal', String(m.id));
    e.dataTransfer!.effectAllowed = 'move';
  }
  function over(e: DragEvent, day: number, kind: MealType | null = null) {
    const t = e.dataTransfer?.types ?? [];
    if (!t.includes('application/x-recipe') && !t.includes('application/x-meal')) return;
    e.preventDefault();
    e.dataTransfer!.dropEffect = t.includes('application/x-meal') ? 'move' : 'copy';
    dropDay = day;
    dropKind = kind;
  }
  function drop(e: DragEvent, day: number, kind: MealType | null = null) {
    e.preventDefault();
    dropDay = dropKind = null;
    const r = Number(e.dataTransfer?.getData('application/x-recipe'));
    const m = Number(e.dataTransfer?.getData('application/x-meal'));
    if (r) add({ id: r, name: '' }, day, kind);
    else if (m) act(api.updateMeal(m, day, kind));
  }
  /** Clicking a day adds the picked recipe there; without one, it opens that day. */
  function clickDay(day: number, kind: MealType | null = null) {
    if (pick) add(pick, day, kind);
    else if (view !== 'day') { anchor = day; view = 'day'; }
  }
  /** An empty slot or a day's "+": adds the recipe picked on the right, or opens the picker sheet. */
  function addTo(day: number, kind: MealType | null = null) {
    if (pick) add(pick, day, kind);
    else choosing = { day, kind };
  }

  function mealMenu(e: MouseEvent, m: Meal) {
    e.preventDefault();
    e.stopPropagation();
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    menu = {
      x: e.clientX || r.left,
      y: e.clientY || r.bottom,
      items: [
        ...(m.recipe_id != null ? [{ label: tx('Open Recipe'), icon: 'book', run: () => onopen(m.recipe_id!) }] : []),
        'sep',
        ...kinds.filter((k) => k !== m.kind).map((k) => ({ label: tx('Make It {kind}', { kind: tx(k) }), run: () => act(api.updateMeal(m.id, null, k)) })),
        'sep',
        { label: tx('Move a Day Earlier (Alt+←)'), run: () => shift(m, -1) },
        { label: tx('Move a Day Later (Alt+→)'), run: () => shift(m, 1) },
        'sep',
        { label: tx('Remove'), icon: 'trash', danger: true, run: () => remove([m.id]) },
      ] as MenuItem[],
    };
  }
  /** Move a meal by some days and keep keyboard focus on it (Alt+arrows; also in its menu). */
  async function shift(m: Meal, days: number) {
    const to = m.day + days;
    const away = to < shown[0] || to > shown[1];
    await act(api.updateMeal(m.id, to, null), tx('Moved to {dayLabel}', { dayLabel: api.dayLabel(to) }));
    if (away) anchor = to; // follow it onto the next page
    requestAnimationFrame(() => document.querySelector<HTMLElement>(`[data-meal="${m.id}"]`)?.focus());
  }
  function mealKeys(e: KeyboardEvent, m: Meal) {
    if (!e.altKey) return;
    const d = ({ ArrowLeft: -1, ArrowRight: 1, ArrowUp: -7, ArrowDown: 7 } as Record<string, number>)[e.key];
    if (!d) return;
    e.preventDefault();
    e.stopPropagation();
    shift(m, d);
  }

  async function copyOut(t: { plain: string; html: string }, what: string) {
    try {
      await copyRich(t.plain, t.html);
      onnote(tx('Copied {what}', { what }));
    } catch (e) {
      onerror(tx('Couldn\'t copy: {String}', { String: String(e) }));
    }
  }
  function moreMenu(e: MouseEvent) {
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    const [f, t] = shown;
    menu = {
      x: r.right - 260,
      y: r.bottom + 6,
      items: [
        { label: tx('Add a Menu…'), icon: 'menu', run: () => api.menus().then((m) => { if (m.length) applying = { menus: m, start: Math.max(f, today) }; else onnote(tx('Make a menu first: tap Menus at the top of this page')); }, (e) => onerror(String(e))) },
        { label: tx('Make a Grocery List for These Days…'), icon: 'cart', run: () => onplan(f, t) },
        { label: view === 'day' ? tx('Copy This Day') : view === 'week' ? tx('Copy This Week') : tx('Copy This Month'), icon: 'copy', run: () => { const title = f === t ? tx('Meal Plan: {day}', { day: dayName(f) }) : tx('Meal Plan: {from} – {to}', { from: dayName(f), to: dayName(t) }); copyOut(mealPlanText(title, meals, f, t), tx('the meal plan')); } },
        'sep',
        { label: view === 'day' ? tx('Clear This Day') : view === 'week' ? tx('Clear This Week') : tx('Clear This Month'), icon: 'trash', danger: true, run: () => remove([], f, t) },
      ],
    };
  }

  function keys(e: KeyboardEvent) {
    if (e.target instanceof HTMLInputElement || e.target instanceof HTMLSelectElement || menu || choosing) return;
    if (e.key === 'Escape' && pick) pick = null;
    else if (e.key === 'ArrowLeft') step(-1);
    else if (e.key === 'ArrowRight') step(1);
    else if (e.key.toLowerCase() === 't') anchor = today;
    else return;
    e.preventDefault();
  }
  const kindShort = (k: MealType) => Array.from(tx(k))[0].toUpperCase(); // the chip's initial, in the language shown

  // Single-letter day names: in a narrow desktop week for the languages whose short names run together there, and for any
  // language, in either view, when two names would touch (ml a little wider still, a phone's month, a large text size).
  const CRAMPED = ['ar', 'te', 'ta', 'ur', 'fa', 'pl', 'th', 'kn', 'ml', 'da'];
  let letters = $state(false);
  function fitDays(grid: HTMLElement) {
    ui.v; // measure again when the names change language
    const fit = () => {
      if (!grid.isConnected) return;
      const cells = ([...grid.children] as HTMLElement[]).slice(0, 7);
      const pitch = Math.abs(cells[1].offsetLeft - cells[0].offsetLeft); // 0 on a phone's week: one day per row
      const w = cells.map((c) => c.querySelector('.sizer')!.scrollWidth);
      const listed = grid.matches('.week') && CRAMPED.includes(ui.code) && matchMedia('(max-width: 860px)').matches;
      letters = pitch > 0 && (listed || w.some((x, i) => i > 0 && (x + w[i - 1]) / 2 + 3 > pitch)); // under 3px apart reads as one word
    };
    const watch = new ResizeObserver(fit);
    watch.observe(grid);
    document.fonts.ready.then(fit);
    return () => watch.disconnect();
  }
  // One letter for a weekday, in the script of the name it stands for: CLDR has no narrow Urdu names (Intl hands back Latin
  // "S M T…"), so a Latin letter for a non-Latin name gives way to the name's own first one.
  const dayLetter = (name: string, d: number) => {
    const n = api.dayLabel(d, { weekday: 'narrow' });
    return /^\p{Script=Latin}/u.test(n) && !/^\p{Script=Latin}/u.test(name) ? Array.from(name)[0] : n;
  };
  // English and the Roman-script languages format dates in another language's names, so the month row keeps its own initials
  const ownNames = $derived(ui.code === 'en' || !!languages.find((l) => l.code === ui.code)?.latin);
</script>

<svelte:window onkeydown={keys} ondragend={() => (dropDay = dropKind = null)} />

{#snippet chip(m: Meal, big = false)}
  <button
    class="meal label-scope"
    class:big
    style:--l={api.labelVar(m.label)}
    draggable="true"
    ondragstart={(e) => dragMeal(e, m)}
    onclick={(e) => { e.stopPropagation(); if (m.recipe_id != null) onopen(m.recipe_id); }}
    oncontextmenu={(e) => mealMenu(e, m)}
    onkeydown={(e) => mealKeys(e, m)}
    data-meal={m.id}
    aria-keyshortcuts="Alt+ArrowLeft Alt+ArrowRight Alt+ArrowUp Alt+ArrowDown"
    title={tx('{kind}: {name}{eaten} (Alt+arrow keys move it)', { kind: tx(m.kind), name: m.name, eaten: m.eaten ? ' · ' + tx('eaten (in the diary)') : '' })}
  >
    {#if big}<span class="thumb"><Photo photo={m.photo} seed={m.seed} /></span>{:else}<span class="bar"></span>{/if}
    <span class="mname">{m.name}</span>
    {#if m.eaten}<span class="eaten"><Icon name="check" size={13} /><span class="sr">{tx('Eaten, logged in the diary')}</span></span>{/if}
    {#if !big}<span class="kind" aria-label={tx(m.kind)}>{kindShort(m.kind)}</span>{/if}
  </button>
{/snippet}

<div class="meals" class:picking={!!pick}>
  <section class="cal">
    <header class="top">
      <div class="nav">
        <button class="arrow" aria-label={tx('Previous')} onclick={() => step(-1)}><Icon name="back" size={17} /></button>
        <button class="arrow flip" aria-label={tx('Next')} onclick={() => step(1)}><Icon name="back" size={17} /></button>
        {#key title}<h1 in:fade={{ duration: 160 }}>{title}</h1>{/key}
        {#if !(grid.days.includes(today) && (view !== 'month' || ymd(today)[1] === grid.month))}
          <button class="today" onclick={() => (anchor = today)}>{tx('Today')}</button>
        {/if}
      </div>
      <div class="tools">
        <Segmented label={tx('View')} options={['day', 'week', 'month'] as View[]} value={view} onchange={(v) => (view = v)}>
          {#snippet item(v)}{({ day: tx('Day'), week: tx('Week'), month: tx('Month') })[v]}{/snippet}
        </Segmented>
        <button class="icon" aria-label={tx('More meal plan actions')} aria-haspopup="menu" onclick={moreMenu}><Icon name="more" size={18} /></button>
      </div>
    </header>

    {#if pick}
      <p class="hint" transition:fade={{ duration: 150 }}>
        <Tx msg={'Click a day to add {name}'}>{#snippet name()}<strong>{pick?.name}</strong>{/snippet}</Tx>
        <button onclick={() => (pick = null)}>{tx('Done')}</button>
      </p>
    {/if}

    {#if view === 'month'}
      <div class="month" role="grid" aria-label={title} {@attach fitDays}>
        {#each [tx('Sun'), tx('Mon'), tx('Tue'), tx('Wed'), tx('Thu'), tx('Fri'), tx('Sat')] as w, i}
          <div class="wd caps" role="columnheader" aria-label={letters ? w : undefined}>{letters ? (ownNames ? Array.from(w)[0] : dayLetter(w, grid.days[i])) : w}<span class="sizer" aria-hidden="true">{w}</span></div>
        {/each}
        {#each grid.days as d (d)}
          {@const list = on(d)}
          <div
            class="cell"
            class:other={ymd(d)[1] !== grid.month}
            class:now={d === today}
            class:drop={dropDay === d}
            role="gridcell"
            tabindex="-1"
            ondragover={(e) => over(e, d)}
            ondragleave={() => { if (dropDay === d) dropDay = null; }}
            ondrop={(e) => drop(e, d)}
            onclick={() => clickDay(d)}
            onkeydown={(e) => { if (e.key === 'Enter') clickDay(d); }}
          >
            <span class="dn num">{ymd(d)[2]}</span>
            {#each list.slice(0, 3) as m (m.id)}{@render chip(m)}{/each}
            {#if list.length > 3}<span class="more">{tx('+{v} more', { v: list.length - 3 })}</span>{/if}
          </div>
        {/each}
      </div>
    {:else if view === 'week'}
      <div class="week" {@attach fitDays}>
        {#each grid.days as d (d)}
          {@const name = api.dayLabel(d, { weekday: 'short' })}
          <div
            class="col"
            class:now={d === today}
            class:drop={dropDay === d}
            role="group"
            aria-label={api.dayLabel(d, { weekday: 'long', month: 'long', day: 'numeric' })}
            ondragover={(e) => over(e, d)}
            ondragleave={(e) => { if (!(e.currentTarget as HTMLElement).contains(e.relatedTarget as Node)) dropDay = null; }}
            ondrop={(e) => drop(e, d)}
          >
            <button class="colhead" onclick={() => clickDay(d)} aria-label={letters ? api.dayLabel(d, { weekday: 'long', day: 'numeric' }) : undefined}>
              <span class="caps">{letters ? dayLetter(name, d) : name}</span>
              <span class="caps sizer" aria-hidden="true">{name}</span>
              <span class="big num">{ymd(d)[2]}</span>
            </button>
            <div class="stack">
              {#each on(d) as m (m.id)}
                <div class="slot"><span class="k caps">{tx(m.kind)}</span>{@render chip(m, true)}</div>
              {/each}
              <button class="addzone" onclick={() => addTo(d)} aria-label={tx('Add to {day}', { day: api.dayLabel(d, { weekday: 'long' }) })}>
                <Icon name="plus" size={15} />
              </button>
            </div>
          </div>
        {/each}
      </div>
    {:else}
      <div class="day">
        {#each kinds as k}
          {@const list = on(anchor).filter((m) => m.kind === k)}
          <section
            class="kindsec"
            class:drop={dropDay === anchor && dropKind === k}
            aria-label={tx(k)}
            ondragover={(e) => over(e, anchor, k)}
            ondragleave={(e) => { if (!(e.currentTarget as HTMLElement).contains(e.relatedTarget as Node)) dropDay = null; }}
            ondrop={(e) => drop(e, anchor, k)}
          >
            <h2 class="caps">{tx(k)}</h2>
            <div class="cards">
              {#each list as m (m.id)}{@render chip(m, true)}{/each}
              <button class="dropzone" onclick={() => addTo(anchor, k)}>
                <Icon name="plus" size={16} />
                {pick ? tx('Add {name}', { name: pick.name }) : tx('Choose a recipe, or drag one here')}
              </button>
            </div>
          </section>
        {/each}
      </div>
    {/if}
  </section>

  <aside class="picker" aria-label={tx('Recipes to plan')}>
    <label class="shelf">
      <select bind:value={shelf} aria-label={tx('Recipes from')}>
        <option value="all">{tx('All Recipes')}</option>
        <option value="favorites">{tx('Favorites')}</option>
        {#each categories as c}<option value={'cat:' + c.path}>{c.path.split('/').join(' › ')}</option>{/each}
      </select>
      <Icon name="chevron" size={13} />
    </label>
    <label class="search">
      <Icon name="search" size={15} />
      <input bind:value={search} placeholder={tx('Search')} aria-label={tx('Search recipes to plan')} spellcheck="false" />
    </label>
    <ul>
      {#each recipes as c (c.id)}
        <li>
          <button
            class="rrow label-scope"
            class:on={pick?.id === c.id}
            style:--l={api.labelVar(c.label_index)}
            draggable="true"
            ondragstart={(e) => dragRecipe(e, c)}
            onclick={() => (pick = pick?.id === c.id ? null : c)}
            ondblclick={() => onopen(c.id)}
            aria-pressed={pick?.id === c.id}
          >
            <span class="rthumb"><Photo photo={c.photo} seed={c.seed} /></span>
            <span class="rname">{c.name}</span>
          </button>
        </li>
      {/each}
    </ul>
  </aside>
</div>

{#if menu}<Menu x={menu.x} y={menu.y} items={menu.items} onclose={() => (menu = null)} />{/if}
{#if applying}
  <ApplyMenuDialog menus={applying.menus} start={applying.start} {today} onclose={() => (applying = null)} ondone={(msg) => { applying = null; onnote(msg); load(); }} {onerror} />
{/if}
{#if choosing}<PlanRecipeDialog day={choosing.day} kind={choosing.kind} onclose={() => (choosing = null)} onadded={load} />{/if}

<style>
  .eaten { display: inline-flex; flex: none; color: var(--ok); }
  /* purple text dark enough to read on both themes; a deeper purple behind white text */
  .meals {
    --meals-ink: color-mix(in srgb, var(--tile-meals), var(--ink) 30%);
    --meals-deep: color-mix(in srgb, var(--tile-meals) 80%, black);
    display: flex;
    min-height: 100%;
  }
  .cal { flex: 1; min-width: 0; display: flex; flex-direction: column; padding-block: 0 24px; padding-inline: 32px 24px; }
  .top {
    position: sticky;
    top: 0;
    z-index: 4;
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 10px 16px;
    min-height: 64px;
    padding: 10px 0;
    background: var(--toolbar);
    backdrop-filter: blur(20px) saturate(170%);
  }
  /* the basis sends the view switch to its own line before the title is squeezed; a long date wraps rather than sliding under it */
  .nav { --arrow: 30px; flex: 1 1 20rem; display: flex; align-items: flex-start; gap: 4px; min-width: 0; }
  @media (pointer: coarse) { .nav { --arrow: 44px; } } /* app.css makes arrows fingertip-sized on touch */
  /* the first line stays level with the arrows, so they don't move when a date wraps while paging */
  h1 { margin-block: calc((var(--arrow) - 1lh) / 2) 0; margin-inline: 6px 8px; font: var(--w-bold) 1.625rem var(--font-display); letter-spacing: -0.02em; color: var(--meals-ink); text-wrap: balance; }
  .arrow { display: grid; place-items: center; width: 30px; height: 30px; border-radius: 9px; color: var(--ink-2); }
  .arrow:hover { background: var(--well); color: var(--ink); }
  .flip { transform: scaleX(-1); }
  .today { margin-block-start: calc((var(--arrow) - 28px) / 2); min-height: 28px; padding: 0 12px; border-radius: 14px; font-size: 0.8125rem; font-weight: var(--w-semi); color: var(--meals-ink); background: color-mix(in srgb, var(--tile-meals) 12%, transparent); }
  .today:hover { background: color-mix(in srgb, var(--tile-meals) 20%, transparent); }
  .tools { display: flex; align-items: center; gap: 8px; }
  .icon { display: grid; place-items: center; width: 32px; height: 30px; border-radius: 9px; color: var(--accent-text); }
  .icon:hover { background: var(--accent-wash); }
  .icon :global(svg) { stroke-width: 2.6; }
  .hint { display: flex; align-items: center; gap: 8px; margin: 0 0 10px; padding: 8px 12px; border-radius: 10px; font-size: 0.84375rem; background: color-mix(in srgb, var(--tile-meals) 12%, var(--page)); }
  .hint strong { font-weight: var(--w-semi); }
  .hint button { margin-inline-start: auto; font-weight: var(--w-semi); color: var(--meals-ink); }

  /* a meal on the calendar: the recipe's label colour, its name, and B/L/D/S */
  .meal {
    display: flex;
    align-items: center;
    gap: 6px;
    width: 100%;
    min-width: 0;
    min-height: 22px;
    padding-block: 0 0; padding-inline: 3px 6px;
    border-radius: 6px;
    font-size: 0.78125rem;
    text-align: start;
    background: color-mix(in srgb, var(--l) 12%, var(--card));
    transition: background-color 120ms ease-out, transform 100ms ease-out, box-shadow 160ms ease-out;
  }
  .meal:hover { background: color-mix(in srgb, var(--l) 22%, var(--card)); }
  .meal:active { transform: scale(0.98); }
  .bar { width: 3px; height: 14px; border-radius: 2px; background: var(--l); flex: none; }
  .mname { flex: 1; min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .kind { font: var(--w-semi) 0.6875rem var(--font-label); color: var(--l-text); }
  /* the recipe's label colour tints the whole card, as on the month chips */
  .meal.big { height: auto; padding-block: 6px 6px; padding-inline: 6px 10px; gap: 10px; border-radius: 10px; font-size: 0.875rem; background: color-mix(in srgb, var(--l) 10%, var(--card)); box-shadow: var(--shadow-card); }
  .meal.big:hover { background: color-mix(in srgb, var(--l) 18%, var(--card)); box-shadow: var(--shadow-lift); transform: translateY(-1px); }
  .meal.big .mname { white-space: normal; display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; }
  .thumb { width: 36px; height: 36px; border-radius: 8px; overflow: hidden; flex: none; }
  /* in a narrow week column the photo sits on top and the name gets the full width */
  .week .meal.big { flex-direction: column; align-items: stretch; gap: 6px; padding: 5px 5px 8px; }
  .week .thumb { width: 100%; height: auto; aspect-ratio: 16 / 10; border-radius: 7px; }
  .week .mname { font-size: 0.8125rem; line-height: 1.3; padding: 0 3px; -webkit-line-clamp: 3; line-clamp: 3; hyphens: auto; overflow-wrap: anywhere; }

  .month { flex: 1; display: grid; grid-template-columns: repeat(7, minmax(0, 1fr)); grid-template-rows: 28px; grid-auto-rows: minmax(104px, 1fr); border-inline-start: 1px solid var(--rule); border-top: 1px solid var(--rule); }
  .wd { display: grid; place-items: center; min-height: 28px; font-size: 0.8125rem; color: var(--ink-2); border-inline-end: 1px solid var(--rule); border-bottom: 1px solid var(--rule); background: var(--well); }
  .cell { position: relative; display: flex; flex-direction: column; gap: 3px; min-width: 0; padding: 26px 4px 4px; border-inline-end: 1px solid var(--rule); border-bottom: 1px solid var(--rule); transition: background-color 120ms ease-out; outline: none; }
  .cell:hover { background: color-mix(in srgb, var(--well) 60%, transparent); }
  .other { background: color-mix(in srgb, var(--well) 50%, transparent); }
  .other .dn { color: var(--ink-3); }
  .dn { position: absolute; top: 4px; inset-inline-start: 6px; display: grid; place-items: center; min-width: 22px; min-height: 20px; padding: 0 4px; border-radius: 10px; font-size: 0.9375rem; color: var(--ink-2); }
  .now .dn { color: #fff; background: var(--meals-deep); }
  .more { font-size: 0.75rem; color: var(--ink-2); padding-inline-start: 6px; }
  .drop { background: color-mix(in srgb, var(--tile-meals) 14%, var(--page)) !important; box-shadow: inset 0 0 0 2px var(--tile-meals); }
  .picking .cell:hover, .picking .col:hover { box-shadow: inset 0 0 0 2px color-mix(in srgb, var(--tile-meals) 60%, transparent); }

  .week { flex: 1; display: grid; grid-template-columns: repeat(7, minmax(0, 1fr)); gap: 8px; }
  .col { display: flex; flex-direction: column; gap: 8px; min-width: 0; padding: 8px; border-radius: 14px; background: color-mix(in srgb, var(--well) 55%, transparent); transition: background-color 120ms ease-out; }
  .col.now { background: color-mix(in srgb, var(--tile-meals) 9%, var(--page)); }
  .colhead { display: flex; flex-direction: column; align-items: center; padding: 4px 0 6px; border-radius: 10px; color: var(--ink-2); }
  .colhead:hover { background: var(--well); }
  .colhead .caps { font-size: 0.8125rem; }
  /* the full day name, kept only to be measured (fitDays): its scrollWidth is the text's width, and it takes no room */
  .sizer { position: absolute; width: 0; height: 0; overflow: hidden; visibility: hidden; white-space: nowrap; }
  .colhead .big { font-size: 1.625rem; line-height: 1.05; color: var(--ink); }
  .now .colhead .big { color: var(--meals-ink); }
  .stack { display: flex; flex-direction: column; gap: 8px; flex: 1; }
  .slot { display: flex; flex-direction: column; gap: 3px; }
  .k { font-size: 0.71875rem; color: var(--ink-3); padding-inline-start: 4px; }
  .addzone { display: grid; place-items: center; min-height: 36px; border-radius: 10px; color: var(--ink-3); border: 1.5px dashed var(--rule-strong); opacity: 0; transition: opacity 140ms ease-out, background-color 120ms ease-out; }
  .col:hover .addzone, .addzone:focus-visible, .picking .addzone, .col.drop .addzone { opacity: 1; }
  .addzone:hover { background: var(--card); color: var(--meals-ink); }

  .day { display: flex; flex-direction: column; gap: 18px; max-width: 720px; }
  .kindsec { padding: 12px 14px; border-radius: 14px; background: color-mix(in srgb, var(--well) 55%, transparent); transition: background-color 120ms ease-out; }
  .kindsec h2 { margin: 0 0 10px; font-size: 0.9375rem; color: var(--meals-ink); }
  .cards { display: flex; flex-direction: column; gap: 8px; }
  .dropzone { display: flex; align-items: center; gap: 8px; min-height: 44px; padding: 0 12px; border-radius: 10px; font-size: 0.84375rem; color: var(--ink-2); border: 1.5px dashed var(--rule-strong); }
  .dropzone:hover { background: var(--card); color: var(--meals-ink); }

  .picker {
    position: sticky;
    top: 0;
    align-self: flex-start;
    width: 260px;
    flex: none;
    height: 100dvh;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 14px 10px;
    border-inline-start: 1px solid var(--rule);
    background: var(--sidebar);
  }
  .shelf { position: relative; display: flex; align-items: center; }
  .shelf select { width: 100%; min-height: 32px; padding-block: 0 0; padding-inline: 10px 28px; border: 0; border-radius: 9px; appearance: none; background: var(--well); box-shadow: inset 0 0 0 1px var(--rule); color: var(--ink); font: var(--w-semi) 0.84375rem var(--font-text); outline: none; }
  .shelf select option { color: #1f1b18; background: #fff; font-weight: var(--w-text); }
  .shelf :global(svg) { position: absolute; inset-inline-end: 10px; transform: rotate(90deg); color: var(--ink-2); pointer-events: none; }
  .search { display: flex; align-items: center; gap: 6px; min-height: 32px; padding: 0 10px; border-radius: 9px; background: var(--well); box-shadow: inset 0 0 0 1px var(--rule); color: var(--ink-3); }
  .search:focus-within, .shelf select:focus { box-shadow: 0 0 0 3px var(--focus), inset 0 0 0 1px var(--accent); }
  .search input::placeholder { color: var(--ink-3); }
  .search input { flex: 1; min-width: 0; border: 0; outline: none; background: none; color: var(--ink); font: inherit; font-size: 0.84375rem; -webkit-user-select: text; user-select: text; }
  .picker ul { list-style: none; margin: 0; padding: 0; overflow-y: auto; flex: 1; }
  .rrow { display: flex; align-items: center; gap: 10px; width: 100%; padding: 5px 6px; border-radius: 9px; text-align: start; transition: background-color 120ms ease-out; }
  .rrow:hover { background: var(--sidebar-hover); }
  .rrow.on { background: var(--meals-deep); color: #fff; }
  .rrow:active { cursor: grabbing; }
  .rthumb { width: 32px; height: 32px; border-radius: 8px; overflow: hidden; flex: none; box-shadow: inset 0 0 0 2px var(--l); }
  .rname { flex: 1; min-width: 0; font-size: 0.84375rem; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }

  @media (max-width: 1300px) {
    .picker { width: 200px; }
    .cal { padding-block: 0 20px; padding-inline: 20px 14px; }
    .week { gap: 4px; }
    .col { padding: 6px 4px; }
  }
  /* narrow desktop window: a long date word doesn't fit beside the arrows, so the date takes its own row */
  @media (min-width: 721px) and (max-width: 860px) {
    .nav { flex-wrap: wrap; }
    h1 { flex-basis: 100%; order: 1; }
  }
  /* the narrowest of those: two-digit dates side by side would read as one long number */
  @media (min-width: 721px) and (max-width: 760px) {
    .colhead .big { font-size: 1.25rem; }
  }
  /* phone: no recipe shelf (meals are added from each day), and the week is one day per row */
  @media (max-width: 720px) {
    .picker { display: none; }
    .cal { padding: 0 14px 20px; }
    .week { grid-template-columns: minmax(0, 1fr); }
    /* the title gets its own row width and the view switch drops under it, so neither is cut off; Today drops too when there's no room */
    .nav { flex: 1 1 100%; flex-wrap: wrap; }
    h1 { flex: 1 1 0; max-width: max-content; font-size: 1.375rem; }
    /* one day per row, so a meal is a compact row with a small photo, not a full-width picture */
    .week .meal.big { flex-direction: row; align-items: center; gap: 10px; padding-block: 6px 6px; padding-inline: 6px 10px; }
    .week .thumb { width: 48px; height: 48px; aspect-ratio: auto; border-radius: 8px; }
    .week .mname { font-size: 0.875rem; padding: 0; }
  }
</style>
