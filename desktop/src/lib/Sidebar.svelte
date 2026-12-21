<script lang="ts">
  import { tx, txn, txm } from './i18n.svelte';
  import { tick } from 'svelte';
  import Icon from './Icon.svelte';
  import Menu, { menuAt, type MenuItem } from './Menu.svelte';
  import Dialog from './Dialog.svelte';
  import { labelVar, isWeb, type Overview, type Section } from './api';
  import { look, flipTheme } from './theme.svelte';

  let {
    ov, section, view, waiting = 0, drawer = false, onclose, onsection, onview, onpinned, onorder, onlaunch, onaddcategory, onrenamecategory, ondeletecategory, onpinnedmenu, onnewrecipe,
  }: {
    ov: Overview | null;
    section: Section;
    view: string;
    /** imported recipes waiting for review (badge on Browser) */
    waiting?: number;
    /** phone width: the sidebar is a bottom sheet, and this is whether it is showing */
    drawer?: boolean;
    /** the sheet was pulled (or flicked) down shut */
    onclose?: () => void;
    onsection: (s: Section) => void;
    onview: (v: string) => void;
    onpinned: (id: number) => void;
    /** store a new tab order (the whole list); settles once the saved order is back in `ov` */
    onorder: (order: Section[]) => Promise<void>;
    /** make a tab the one Tiffin opens on */
    onlaunch: (tab: Section) => void;
    /** add an empty category (top level when `parent` is null); resolves to null, or the reason it failed (the name stays for another try) */
    onaddcategory: (parent: string | null, name: string) => Promise<string | null>;
    /** rename a category; resolves to the new path, or the reason it failed */
    onrenamecategory: (path: string, name: string) => Promise<{ path: string } | { error: string }>;
    ondeletecategory: (path: string) => void;
    /** right-click a pinned recipe: the recipe's own menu at that point */
    onpinnedmenu: (id: number, x: number, y: number) => void;
    onnewrecipe: () => void;
  } = $props();

  const sections: [Section, string, string][] = [
    ['home', txm('Home'), 'home'],
    ['reports', txm('Reports'), 'report'],
    ['diary', txm('Diary'), 'list'],
    ['targets', txm('Targets'), 'target'],
    ['body', txm('Body'), 'trend'],
    ['recipes', txm('Recipes'), 'book'],
    ['groceries', txm('Groceries'), 'cart'],
    ['pantry', txm('Pantry'), 'jar'],
    ['foods', txm('Foods'), 'flame'],
    ['meals', txm('Meal Plan'), 'calendar'],
    ['browser', txm('Browser'), 'globe'],
  ];
  const library: [string, string, string, number][] = [
    ['all', txm('All Recipes'), 'home', 0],
    ['recent', txm('Most Recent'), 'clock', 1],
    ['top', txm('Top Rated'), 'star', 2],
    ['favorites', txm('Favorites'), 'heart', 3],
    ['uncategorized', txm('Uncategorized'), 'tray', 4],
    ['trash', txm('Trash'), 'trash', 5],
  ];

  // The tabs in the person's order (the crate cleans it); during a drag, the order being previewed.
  const meta = new Map(sections.map(([id, name, icon]) => [id, { name, icon }]));
  const defaultOrder = sections.map(([id]) => id);
  const order = $derived((ov?.sidebar ?? defaultOrder).filter((id) => meta.has(id)));
  const launch = $derived(ov?.launch ?? 'home');
  let preview: Section[] | null = $state(null);
  const shown = $derived(preview ?? order);
  let said = $state(''); // what a reorder did, for screen readers
  let tabMenu: { x: number; y: number; items: MenuItem[]; id: Section } | null = $state(null);
  let list: HTMLUListElement | undefined = $state();

  // Phone: the sidebar is a bottom sheet with two pages, the sections and the recipe library, and it reopens on the one it was left on.
  let page: 'menu' | 'library' = $state('menu');
  // A finger on the grip pulls the sheet down with it; let go far enough, or flicked, it closes, otherwise it springs back.
  let pull = $state(0);
  let pulling = $state(false);
  let grip: { y: number; at: number } | null = null;
  function gripDown(e: PointerEvent) {
    grip = { y: e.clientY, at: e.timeStamp };
    pulling = true;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
  }
  function gripMove(e: PointerEvent) {
    if (grip) pull = Math.max(0, e.clientY - grip.y);
  }
  function gripUp(e: PointerEvent) {
    if (!grip) return;
    const speed = pull / Math.max(1, e.timeStamp - grip.at); // px per ms
    const shut = e.type === 'pointerup' && (pull > 100 || (speed > 0.5 && pull > 24));
    grip = null;
    pulling = false;
    pull = 0;
    if (shut) onclose?.();
  }

  const same = (a: Section[], b: Section[]) => a.length === b.length && a.every((x, i) => x === b[i]);
  /** save `next`; the preview (if any) stays until the saved order is back, so a dropped tab never snaps back first */
  async function commit(next: Section[], id: Section) {
    if (same(next, order)) return;
    preview = next;
    try {
      await onorder(next);
    } finally {
      preview = null;
    }
    said = '';
    await tick(); // the same sentence twice in a row is still announced
    said = tx('Moved {name} to position {v} of {length}.', { name: tx(meta.get(id)?.name ?? ''), v: next.indexOf(id) + 1, length: next.length });
  }
  /** a move from the menu keeps the keyboard on that tab's dots button, wherever the row went */
  async function move(id: Section, next: Section[]) {
    await commit(next, id);
    await tick();
    list?.querySelector<HTMLElement>(`li[data-tab="${id}"] .dots`)?.focus();
  }
  function swapped(id: Section, by: -1 | 1): Section[] {
    const next = [...order];
    const i = next.indexOf(id);
    const j = i + by;
    if (i >= 0 && j >= 0 && j < next.length) [next[i], next[j]] = [next[j], next[i]];
    return next;
  }
  function openTabMenu(id: Section, x: number, y: number) {
    if (dragging) return;
    cancelPress();
    const i = order.indexOf(id);
    tabMenu = {
      x, y, id,
      items: [
        id === launch ? { label: tx('Tiffin Opens Here'), icon: 'check', disabled: true, run: () => {} } : { label: tx('Make Launch Page'), icon: 'home', run: () => onlaunch(id) },
        'sep',
        { label: tx('Move Up'), disabled: i <= 0, run: () => move(id, swapped(id, -1)) },
        { label: tx('Move Down'), disabled: i >= order.length - 1, run: () => move(id, swapped(id, 1)) },
        'sep',
        { label: tx('Reset Order'), disabled: same(order, defaultOrder), run: () => move(id, [...defaultOrder]) },
      ],
    };
  }
  /** the dots button opens the menu under itself; a right-click (or the keyboard's menu key) opens it at the pointer or the row */
  function fromButton(id: Section, e: MouseEvent) {
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    openTabMenu(id, r.left, r.bottom + 4);
  }
  function fromContext(id: Section, e: MouseEvent) {
    e.preventDefault();
    if (e.clientX === 0 && e.clientY === 0) {
      const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
      openTabMenu(id, r.left + 24, r.bottom + 4);
    } else openTabMenu(id, e.clientX, e.clientY);
  }
  const sheet = matchMedia('(max-width: 720px)'); // the width at which the sidebar becomes the bottom sheet
  function openFromTile(id: Section) {
    const r = list?.querySelector<HTMLElement>(`li[data-tab="${id}"]`)?.getBoundingClientRect();
    if (r) openTabMenu(id, r.left + r.width / 2, r.bottom - 12);
  }

  // Long-press to drag: a press held 350 ms without moving lifts the tab, and it follows the pointer until let go. A press
  // that moves first, or is let go sooner, is an ordinary click. Esc puts everything back. Once lifted, the window follows
  // the pointer (no pointer capture: reordering moves the row's element, which would drop a capture and end the drag).
  // a hand on a mouse or trackpad drifts a few pixels during the hold; a press that wanders under SLOP is still a hold (and still a click)
  const HOLD_MS = 350, SLOP = 10;
  let press: { id: Section; x: number; y: number; timer: number } | null = null;
  let dragging: Section | null = $state(null);
  /** the tab being held, before it lifts: it darkens over HOLD_MS, so the hold shows that something is coming */
  let holding: Section | null = $state(null);
  let swallowClick = false;
  function down(id: Section, e: PointerEvent) {
    if (e.button !== 0) return;
    swallowClick = false;
    holding = id;
    if (press) clearTimeout(press.timer); // a second press never leaves the first one's timer running
    press = { id, x: e.clientX, y: e.clientY, timer: window.setTimeout(() => {
      if (!press) return;
      holding = null;
      dragging = press.id;
      preview = [...order];
    }, HOLD_MS) };
  }
  function moveTo(e: PointerEvent) {
    if (!press) return;
    if (!dragging) {
      if (Math.hypot(e.clientX - press.x, e.clientY - press.y) > SLOP) cancelPress();
      return;
    }
    const held = dragging;
    const rows = [...(list?.querySelectorAll<HTMLElement>(':scope > li[data-tab]') ?? [])];
    // the slot is the number of other rows that come before the pointer: those whose middle is above it and, with tiles side by
    // side (the phone's sheet), those on its own line that it has passed
    const tiles = rows.length > 1 && Math.abs(rows[0].getBoundingClientRect().top - rows[1].getBoundingClientRect().top) < 2;
    const sign = list && getComputedStyle(list).direction === 'rtl' ? -1 : 1;
    let slot = 0;
    rows.forEach((li) => {
      if (li.dataset.tab === held) return;
      const r = li.getBoundingClientRect();
      const before = tiles ? e.clientY > r.bottom || (e.clientY > r.top && (e.clientX - r.left - r.width / 2) * sign > 0) : e.clientY > r.top + r.height / 2;
      if (before) slot++;
    });
    const next = (preview ?? order).filter((t) => t !== held);
    next.splice(slot, 0, held);
    if (!same(next, preview ?? order)) preview = next;
  }
  function up() {
    if (dragging && preview) {
      const next = preview, id = dragging;
      if (press) clearTimeout(press.timer);
      press = null;
      holding = null;
      dragging = null;
      // the click that may follow this release isn't a choice; released over another row, no click comes, so don't wait for one
      swallowClick = true;
      setTimeout(() => (swallowClick = false), 0);
      if (same(next, order)) {
        preview = null;
        if (sheet.matches) openFromTile(id); // a hold that went nowhere: the sheet has no dots buttons, so it opens that tab's menu
      } else commit(next, id);
      return;
    }
    cancelPress();
  }
  function cancelPress() {
    if (press) clearTimeout(press.timer);
    press = null;
    holding = null;
    dragging = null;
    preview = null;
  }
  /** a press let go, or slid off its row, before the hold time is an ordinary press, never a drag that starts later */
  function released() {
    if (press && !dragging) cancelPress();
  }
  $effect(() => () => { if (press) clearTimeout(press.timer); });
  // The sheet's tiles allow a vertical pan (so a sheet too short for them still scrolls); once one is lifted, the finger moves it and not the page.
  $effect(() => {
    if (!drawer) return;
    const hold = (e: TouchEvent) => { if (dragging && e.cancelable) e.preventDefault(); };
    window.addEventListener('touchmove', hold, { passive: false });
    return () => window.removeEventListener('touchmove', hold);
  });
  function choose(id: Section) {
    if (swallowClick) { swallowClick = false; return; }
    onsection(id);
  }

  const nextLook = $derived(look.dark ? 'light' : 'dark');
  let open: Record<string, boolean> = $state({});
  const inRecipes = $derived(section === 'recipes');

  // Right-click a category: a subcategory goes under the top-level one clicked (or the clicked one's parent, as the sidebar
  // shows two levels); right-click anywhere else in Categories offers a new top-level one.
  let catMenu: { x: number; y: number; items: MenuItem[] } | null = $state(null);
  // `renaming` is the path being renamed; without it the dialog makes a new category under `parent`
  let naming: { parent: string | null; name: string; renaming?: string; error?: string } | null = $state(null);
  let deleting: { path: string; name: string; count: number; kids: number } | null = $state(null);
  let savingName = $state(false);
  function categoryMenu(path: string | null, e: MouseEvent) {
    e.preventDefault();
    e.stopPropagation();
    const top = path?.split('/')[0] ?? null;
    const items: MenuItem[] = [];
    if (top) items.push({ label: tx('New Subcategory in {top}…', { top }), icon: 'plus', run: () => (naming = { parent: top, name: '' }) });
    items.push({ label: tx('New Category…'), icon: 'plus', run: () => (naming = { parent: null, name: '' }) });
    const c = path ? ov?.categories.find((x) => x.path === path) : undefined;
    if (c) {
      items.push({ label: tx('Rename…'), run: () => (naming = { parent: null, name: c.name, renaming: c.path }) });
      const kids = ov?.categories.filter((x) => x.path.startsWith(c.path + '/')).length ?? 0;
      items.push({ label: tx('Delete…'), icon: 'trash', danger: true, run: () => (deleting = { path: c.path, name: c.name, count: c.count, kids }) });
    }
    // the keyboard's menu key reports 0,0: open under the element instead
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    catMenu = e.clientX === 0 && e.clientY === 0 ? { x: r.left + 24, y: r.top + 28, items } : { x: e.clientX, y: e.clientY, items };
  }
  function viewMenu(e: MouseEvent, id: string) {
    const at = menuAt(e);
    if (at) catMenu = { ...at, items: [
      { label: tx('Open'), run: () => onview(id) },
      { label: tx('New Recipe'), icon: 'plus', run: onnewrecipe },
    ] };
  }
  async function saveName() {
    if (!naming || !naming.name.trim() || savingName) return;
    const { parent, name, renaming } = naming;
    savingName = true;
    let error: string | null;
    if (renaming) {
      const r = await onrenamecategory(renaming, name);
      error = 'error' in r ? r.error : null;
      if ('path' in r && open[renaming]) open[r.path] = true; // a renamed group stays open
    } else {
      error = await onaddcategory(parent, name);
    }
    savingName = false;
    if (error) { if (naming) naming.error = error; return; }
    if (parent) open[parent] = true;
    naming = null;
  }
  const tops = $derived(ov?.categories.filter((c) => c.depth === 0) ?? []);
  // With dozens of cuisines the tree is long: a box finds any category, subcategories included, without opening its group.
  let catQuery = $state('');
  const catHits = $derived.by(() => {
    const words = catQuery.toLowerCase().split(/\s+/).filter(Boolean);
    if (!words.length) return null;
    return (ov?.categories ?? []).filter((c) => { const t = c.path.split('/').join(' › ').toLowerCase(); return words.every((w) => t.includes(w)); });
  });
  const children = (path: string) => ov?.categories.filter((c) => c.depth === 1 && c.path.startsWith(path + '/')) ?? [];
</script>

<!-- a lifted drag ends on any release; one let go outside the window shows up as a move with no button held -->
<svelte:window
  onpointermove={(e) => { if (!dragging) return; if (e.buttons === 0) up(); else moveTo(e); }}
  onpointerup={() => { if (dragging) up(); else released(); }}
  onpointercancel={() => { if (dragging) cancelPress(); }}
  onblur={() => { if (dragging) cancelPress(); }}
  onkeydown={(e) => { if (e.key === 'Escape' && dragging) { e.preventDefault(); cancelPress(); } }} />

<nav class="sidebar" class:open={drawer} class:pulling style:--pull="{pull}px" aria-label={tx('Main')}>
  <!-- phone: the grip pulls the sheet shut; back, Esc and a tap on the dimmed page do the same without it -->
  <div class="grip" aria-hidden="true" onpointerdown={gripDown} onpointermove={gripMove} onpointerup={gripUp} onpointercancel={gripUp}></div>
  <ul class="sections" class:off={page !== 'menu'} class:dragging={dragging != null} bind:this={list}>
    {#each shown as id (id)}
      {@const m = meta.get(id)}
      {#if m}
        <li data-tab={id} class:lifted={dragging === id} class:holding={holding === id} class:menu-open={tabMenu?.id === id}>
          <button
            class="row"
            class:sel={section === id}
            aria-current={section === id ? 'page' : undefined}
            onclick={() => choose(id)}
            oncontextmenu={(e) => fromContext(id, e)}
            onpointerdown={(e) => down(id, e)}
            onpointermove={(e) => { if (!dragging) moveTo(e); }}
            onpointercancel={cancelPress}
            onpointerleave={released}
          >
            <span class="tile" style:background="var(--tile-{id})"><Icon name={m.icon} size={15} /></span>
            <span class="name">{tx(m.name)}</span>
            {#if id === 'browser' && waiting}<span class="badge num" aria-label={tx('{waiting} waiting for review', { waiting })}>{waiting}</span>{/if}
          </button>
          <button type="button" class="dots" aria-label={tx('More actions for {name}', { name: tx(m.name) })} aria-haspopup="menu" aria-expanded={tabMenu?.id === id} onclick={(e) => fromButton(id, e)}><Icon name="more-v" size={16} /></button>
        </li>
      {/if}
    {/each}
    <!-- phone: Settings is the last tile (a wide window keeps it in the footer); it is no part of the order, so it never moves -->
    <li class="settings-tile">
      <button class="row" class:sel={section === 'settings'} aria-current={section === 'settings' ? 'page' : undefined} onclick={() => onsection('settings')}>
        <span class="tile"><Icon name="gear" size={15} /></span>
        <span class="name">{tx('Settings')}</span>
      </button>
    </li>
  </ul>
  <span class="sr" role="status">{said}</span>

  <!-- the recipe library under every tab (picking one opens Recipes), so the sidebar is never an empty column -->
  {#if ov}
    <div class="scroll" class:off={page !== 'library'}>
      <h2 class="caps">{tx('Library')}</h2>
      <ul class="shelves">
        {#each library as [id, name, icon, ci]}
          <li>
            <button class="row" class:sel={inRecipes && view === id} aria-current={inRecipes && view === id ? 'page' : undefined} onclick={() => onview(id)} oncontextmenu={(e) => viewMenu(e, id)}>
              <span class="glyph"><Icon name={icon} size={17} /></span>
              <span class="name">{tx(name)}</span>
              {#if ov.counts[ci] && id !== 'recent'}<span class="count num">{ov.counts[ci]}</span>{/if}
            </button>
          </li>
        {/each}
      </ul>

      {#if ov.pinned.length}
        <h2 class="caps">{tx('Pinned')}</h2>
        <ul>
          {#each ov.pinned as p (p.id)}
            <li>
              <button class="row" onclick={() => onpinned(p.id)} oncontextmenu={(e) => { const at = menuAt(e); if (at) onpinnedmenu(p.id, at.x, at.y); }}>
                <span class="glyph"><Icon name="pin" size={15} /></span>
                <span class="name">{p.name}</span>
              </button>
            </li>
          {/each}
        </ul>
      {/if}

      <div class="cats" oncontextmenu={(e) => categoryMenu(null, e)} role="group" aria-label={tx('Categories')}>
        <div class="cats-head">
          <h2 class="caps">{tx('Categories')}</h2>
          <button type="button" class="add" aria-label={tx('New category')} title={tx('New category')} onclick={() => (naming = { parent: null, name: '' })}><Icon name="plus" size={14} /></button>
        </div>
        {#if (ov?.categories.length ?? 0) > 12}
          <label class="cat-find">
            <Icon name="search" size={14} />
            <input bind:value={catQuery} placeholder={tx('Find a category')} aria-label={tx('Find a category')} autocomplete="off" spellcheck="false" />
            {#if catQuery}<button type="button" class="clear" aria-label={tx('Clear')} onclick={() => (catQuery = '')}><Icon name="close" size={12} /></button>{/if}
          </label>
        {/if}
        {#if !tops.length}
          <div class="empty">
            <p>{tx('Sort your recipes into categories, such as Dinners or Baking.')}</p>
            <button type="button" class="empty-add" onclick={() => (naming = { parent: null, name: '' })}><Icon name="plus" size={14} />{tx('New Category')}</button>
          </div>
        {/if}
        {#if catHits}
          <ul>
            {#each catHits as k (k.path)}
              <li>
                <button class="row found" class:sel={inRecipes && view === 'cat:' + k.path} onclick={() => { onview('cat:' + k.path); catQuery = ''; }} oncontextmenu={(e) => categoryMenu(k.path, e)}>
                  <span class="glyph"><span class="swatch" style:background={labelVar(k.label)}></span></span>
                  <span class="name">{k.path.split('/').join(' › ')}</span>
                  {#if k.count}<span class="count num">{k.count}</span>{/if}
                </button>
              </li>
            {:else}
              <li class="no-match">{tx('No category has “{trim}” in it.', { trim: catQuery.trim() })}</li>
            {/each}
          </ul>
        {:else}
        <ul>
          {#each tops as c (c.path)}
            {@const kids = children(c.path)}
            <li>
              <div class="cat">
                {#if kids.length}
                  <button
                    class="disclose"
                    class:open={open[c.path]}
                    aria-label={open[c.path] ? tx('Hide {name} subcategories', { name: c.name }) : tx('Show {name} subcategories', { name: c.name })}
                    aria-expanded={!!open[c.path]}
                    onclick={() => (open[c.path] = !open[c.path])}><Icon name="chevron" size={12} mirror /></button
                  >
                {/if}
                <button class="row" class:sel={inRecipes && view === 'cat:' + c.path} aria-current={inRecipes && view === 'cat:' + c.path ? 'page' : undefined} onclick={() => onview('cat:' + c.path)} oncontextmenu={(e) => categoryMenu(c.path, e)}>
                  <span class="glyph"><span class="swatch" style:background={labelVar(c.label)}></span></span>
                  <span class="name">{c.name}</span>
                  {#if c.count}<span class="count num">{c.count}</span>{/if}
                </button>
              </div>
              {#if kids.length}
                <div class="kids" class:open={open[c.path]} inert={!open[c.path]}>
                  <ul class="kids-inner">
                    {#each kids as k (k.path)}
                      <li>
                        <button class="row sub" class:sel={inRecipes && view === 'cat:' + k.path} onclick={() => onview('cat:' + k.path)} oncontextmenu={(e) => categoryMenu(k.path, e)}>
                          <span class="name">{k.name}</span>
                          {#if k.count}<span class="count num">{k.count}</span>{/if}
                        </button>
                      </li>
                    {/each}
                  </ul>
                </div>
              {/if}
            </li>
          {/each}
        </ul>
        {/if}
      </div>
    </div>
  {/if}

  <div class="foot">
    <!-- the website offers the Windows app; not on a phone's browser, where it can't run -->
    {#if isWeb && !/Android|iPhone|iPad/i.test(navigator.userAgent)}
      <a class="row" href="https://github.com/iamaharsh/Tiffin/releases/latest" target="_blank" rel="noopener noreferrer">
        <span class="glyph"><Icon name="download" size={17} /></span>
        <span class="name">{tx('Download for Windows')}</span>
      </a>
    {/if}
    <!-- phone: which page of the sheet shows; the page's own controls stay in reach at the bottom, with Settings and the theme beside it -->
    <div class="pages" class:lib={page === 'library'}>
      <button type="button" aria-pressed={page === 'menu'} onclick={() => (page = 'menu')}><Icon name="grid" size={18} /><span>{tx('More')}</span></button>
      <button type="button" aria-pressed={page === 'library'} onclick={() => (page = 'library')}><Icon name="book" size={18} /><span>{tx('Library')}</span></button>
    </div>
    <div class="foot-row">
      <button class="row" class:sel={section === 'settings'} aria-current={section === 'settings' ? 'page' : undefined} onclick={() => onsection('settings')}>
        <span class="glyph"><Icon name="gear" size={17} /></span>
        <span class="name">{tx('Settings')}</span>
      </button>
      <button type="button" class="mode" aria-label={tx('Switch to {nextLook} mode', { nextLook })} title={tx('Switch to {nextLook} mode', { nextLook })} onclick={flipTheme}>
        <Icon name={look.dark ? 'sun' : 'moon'} size={17} />
      </button>
    </div>
    <!-- phone: sits right over the bar's More button, so More, tapped again, closes the sheet (and never flips the theme by accident) -->
    <button type="button" class="shut" aria-label={tx('Close menu')} title={tx('Close menu')} onclick={onclose}><Icon name="close" size={18} /></button>
  </div>

  {#if ov?.locked}
    <p class="note" role="status"><Icon name="warn" size={15} /> {ov.locked}</p>
  {/if}
</nav>
<!-- outside the nav: the sidebar is its own layer (view-transition-name), so a menu inside it would sit under the page -->
{#if tabMenu}
  <Menu x={tabMenu.x} y={tabMenu.y} items={tabMenu.items} onclose={() => (tabMenu = null)} />
{/if}
{#if catMenu}
  <Menu x={catMenu.x} y={catMenu.y} items={catMenu.items} onclose={() => (catMenu = null)} />
{/if}
{#if naming}
  {@const n = naming}
  <Dialog title={n.renaming ? tx('Rename Category') : n.parent ? tx('New Subcategory in {parent}', { parent: n.parent }) : tx('New Category')} onclose={() => (naming = null)}>
    <form id="category-form" onsubmit={(e) => { e.preventDefault(); saveName(); }}>
      <!-- svelte-ignore a11y_autofocus -->
      <input bind:value={n.name} oninput={() => (n.error = undefined)} placeholder={n.parent ? tx('Cakes') : tx('Desserts')} aria-label={tx('Category name')} aria-invalid={!!n.error} aria-describedby={n.error ? 'category-error' : undefined} autofocus />
      {#if n.error}<p class="name-error" id="category-error" role="alert">{n.error}</p>{/if}
    </form>
    {#snippet actions()}
      <button class="btn" onclick={() => (naming = null)}>{tx('Cancel')}</button>
      <button class="btn primary" form="category-form" disabled={!n.name.trim() || savingName}>{n.renaming ? tx('Rename') : tx('Create')}</button>
    {/snippet}
  </Dialog>
{/if}
{#if deleting}
  {@const d = deleting}
  <Dialog title={tx('Delete “{name}”?', { name: d.name })} onclose={() => (deleting = null)}>
    <p class="confirm">
      {#if d.kids}{txn('Its {n} subcategory goes too.', 'Its {n} subcategories go too.', d.kids)} {/if}
      {#if d.count}{txn('The recipe in it stays in your library, just without this category.', 'The {n} recipes in it stay in your library, just without this category.', d.count)}{:else}{tx('It has no recipes.')}{/if}
    </p>
    {#snippet actions()}
      <button class="btn" onclick={() => (deleting = null)}>{tx('Cancel')}</button>
      <button class="btn danger" onclick={() => { ondeletecategory(d.path); deleting = null; }}>{tx('Delete Category')}</button>
    {/snippet}
  </Dialog>
{/if}

<style>
  .sidebar {
    view-transition-name: sidebar;
    display: flex;
    flex-direction: column;
    width: 244px;
    flex: none;
    height: 100%;
    background: var(--sidebar);
    border-inline-end: 1px solid var(--rule);
    padding: 10px 0 0;
  }
  /* the phone's sheet parts are not shown on a wide window (their rules are at the end of this block) */
  .grip, .pages, .settings-tile, .shut { display: none; }
  @media (min-width: 721px) and (not (prefers-reduced-transparency: reduce)) {
    :global(html.mica) .sidebar { background: color-mix(in srgb, var(--sidebar) 62%, transparent); }
  }
  ul { list-style: none; margin: 0; padding: 0 10px; }
  .sections { padding-bottom: 10px; border-bottom: 1px solid var(--rule); }
  .scroll { flex: 1; overflow-y: auto; padding-bottom: 16px; scrollbar-width: thin; }
  h2 {
    margin: 16px 20px 4px;
    font-size: 0.78125rem;
    color: var(--ink-3);
  }
  .row {
    position: relative;
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    min-height: 32px;
    padding: 0 10px;
    border-radius: 8px;
    text-align: start;
    color: var(--ink);
    transition: background-color 120ms ease-out;
  }
  .sections .row { min-height: 36px; font-weight: var(--w-semi); padding-inline-end: 36px; -webkit-touch-callout: none; user-select: none; touch-action: none; }
  .sections li { position: relative; }
  /* the tab menu button stays quiet: shown on hover, on keyboard focus anywhere in the row, and while its menu is open */
  .dots { position: absolute; inset-inline-end: 6px; top: 6px; display: grid; place-items: center; width: 24px; height: 24px; border-radius: 6px; color: var(--ink-2); opacity: 0; transition: opacity 120ms ease-out; }
  .sections li:hover .dots, .sections li:focus-within .dots, .sections li.menu-open .dots { opacity: 1; }
  .dots:hover { background: var(--rule-strong); color: var(--ink); }
  .dots :global(svg) { stroke-width: 2.4; }
  .sections.dragging .row { cursor: grabbing; }
  /* held: the row darkens over the hold time (its edges stay put, so a press near the side is never lost); lifted: bigger,
     outlined and floating, so it never looks like the selected tab */
  .sections li.holding .row { background: var(--rule-strong); transition: background-color 350ms linear; /* HOLD_MS */ }
  .sections li.lifted { z-index: 1; }
  .sections li.lifted .row { background: var(--card); box-shadow: var(--shadow-float), 0 0 0 2px var(--accent); transform: scale(1.04); transition: transform 140ms var(--ease-out); }
  .sections.dragging .dots { opacity: 0; }
  /* no hover on a touch screen: the button is always there to find */
  @media (hover: none) { .dots { opacity: 1; } }
  .row:hover { background: var(--sidebar-hover); }
  .row:active { background: var(--rule-strong); }
  .row.sel { background: var(--accent); color: #fff; }
  .row.sel .glyph, .row.sel .count { color: rgba(255, 255, 255, 0.85); }
  .sections .row.sel { background: var(--card); color: var(--ink); box-shadow: var(--shadow-card); }
  .tile {
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    border-radius: 7px;
    color: #fff;
    flex: none;
    box-shadow: inset 0 -1px 0 rgba(0, 0, 0, 0.15), inset 0 1px 0 rgba(255, 255, 255, 0.25);
  }
  .tile :global(svg) { stroke-width: 1.9; }
  .glyph { display: grid; place-items: center; width: 20px; color: var(--ink-2); flex: none; }
  .swatch { width: 11px; height: 11px; border-radius: 3px; box-shadow: inset 0 0 0 1px rgba(0, 0, 0, 0.1); }
  .row.sel .swatch { box-shadow: 0 0 0 1.5px #fff; }
  .name { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .count { font-size: 0.875rem; color: var(--ink-3); }
  .badge {
    min-width: 20px;
    height: 20px;
    padding: 0 6px;
    border-radius: 10px;
    font-size: 0.8125rem;
    line-height: 20px;
    text-align: center;
    color: #fff;
    background: var(--tile-browser);
    animation: badge-in 360ms var(--ease-spring);
  }
  @keyframes badge-in { from { transform: scale(0.4); opacity: 0; } }
  .cat { position: relative; }
  .cats-head { display: flex; align-items: center; justify-content: space-between; margin-block: 16px 4px; margin-inline: 0 14px; }
  .cats-head h2 { margin-block: 0 0; margin-inline: 20px 0; }
  .cat-find { display: flex; align-items: center; gap: 8px; min-height: 34px; margin: 4px 12px 6px; padding-block: 0 0; padding-inline: 10px 4px; border-radius: 9px; color: var(--ink-3); background: var(--well); box-shadow: inset 0 0 0 1px var(--rule); }
  .cat-find:focus-within { background: var(--card); box-shadow: 0 0 0 3px var(--focus), inset 0 0 0 1px var(--accent); }
  .cat-find input { flex: 1; min-width: 0; min-height: 32px; padding: 0; border: 0; background: transparent; box-shadow: none; color: var(--ink); font: inherit; font-size: 0.84375rem; outline: none; }
  .cat-find .clear { display: grid; place-items: center; width: 28px; height: 28px; border-radius: 7px; color: var(--ink-3); }
  .cat-find .clear:hover { color: var(--ink); background: var(--sidebar-hover); }
  @media (pointer: coarse) { .cat-find { min-height: 44px; } .cat-find input { min-height: 40px; font-size: 1rem; } .cat-find .clear { width: 40px; height: 40px; } }
  .no-match { margin: 4px 14px; font-size: 0.8125rem; color: var(--ink-3); }
  .add { display: grid; place-items: center; width: 24px; height: 24px; border-radius: 6px; color: var(--ink-3); }
  .add:hover { background: var(--sidebar-hover); color: var(--ink); }
  @media (pointer: coarse) { .add { width: 44px; height: 44px; } }
  .empty { display: flex; flex-direction: column; align-items: flex-start; gap: 8px; margin: 4px 12px; padding: 12px; border-radius: 10px; border: 1px dashed var(--rule); font-size: 0.8125rem; line-height: 1.4; color: var(--ink-3); }
  .empty p { margin: 0; }
  .empty-add { display: inline-flex; align-items: center; gap: 6px; padding: 4px 10px; border-radius: 7px; font-size: 0.8125rem; font-weight: var(--w-semi); color: var(--accent); background: var(--well); }
  .empty-add:hover { background: var(--sidebar-hover); }
  .name-error { margin: 8px 0 0; font-size: 0.8125rem; color: var(--warn); }
  .confirm { margin: 0; font-size: 0.875rem; line-height: 1.45; color: var(--ink-2); }
  .disclose {
    position: absolute;
    inset-inline-start: -8px;
    top: 7px;
    z-index: 1;
    display: grid;
    place-items: center;
    width: 18px;
    height: 18px;
    border-radius: 4px;
    color: var(--ink-3);
    transition: transform 200ms var(--ease-out);
  }
  .disclose.open { transform: rotate(calc(90deg * var(--dir))); }
  .disclose:hover { color: var(--ink); }
  .cat:has(.sel) .disclose { color: var(--ink-2); }
  /* subcategories open by animating the row height (grid 0fr → 1fr) */
  .kids {
    display: grid;
    grid-template-rows: 0fr;
    padding: 0;
    transition: grid-template-rows 240ms var(--ease-out), opacity 200ms ease-out;
    opacity: 0;
  }
  .kids.open { grid-template-rows: 1fr; opacity: 1; }
  .kids-inner { overflow: hidden; padding: 0; }
  .sub { padding-inline-start: 40px; min-height: 28px; font-size: 0.84375rem; }
  .foot { margin-top: auto; padding: 8px 10px; border-top: 1px solid var(--rule); }
  .foot .row.sel { background: var(--card); color: var(--ink); box-shadow: var(--shadow-card); }
  .foot a.row { text-decoration: none; }
  .foot-row { display: flex; gap: 4px; }
  .mode { display: grid; place-items: center; flex: none; width: 32px; height: 32px; border-radius: 8px; color: var(--ink-2); transition: background-color 120ms ease-out; }
  .mode:hover { background: var(--sidebar-hover); color: var(--ink); }
  .mode:active { background: var(--rule-strong); }
  @media (pointer: coarse) { .foot .row, .mode { min-height: 44px; } .mode { width: 44px; } }
  .note {
    display: flex;
    gap: 8px;
    margin: 0;
    padding: 10px 16px;
    border-top: 1px solid var(--rule);
    font-size: 0.78125rem;
    color: var(--warn);
    background: var(--warn-wash);
  }
  .note :global(svg) { flex: none; margin-top: 1px; }

  /* Phone: the sidebar is a bottom sheet pulled up from More, so what you tap sits under the thumb (a right hand reaches all of it, and
     a left hand too). Two pages, switched at the bottom: the sections as big tiles, and the recipe library. The grip pulls it shut. */
  @media (max-width: 720px) {
    .sidebar {
      position: fixed;
      inset: auto 0 0;
      z-index: 30;
      width: auto;
      height: min(76dvh, 560px); /* low, so even the top row of tiles is a short reach for the thumb; the same on both pages, so the bottom row never moves */
      padding: 0;
      border: 0;
      border-radius: 16px 16px 0 0;
      overflow: hidden;
      -webkit-tap-highlight-color: transparent;
      transform: translateY(100%);
      visibility: hidden;
      transition: transform 260ms var(--ease-out), visibility 0s linear 260ms;
    }
    .sidebar.open { transform: translateY(var(--pull, 0px)); visibility: visible; transition-delay: 0s; box-shadow: var(--shadow-float); }
    .sidebar.pulling { transition: none; }
    .grip { display: block; flex: none; position: relative; height: 30px; touch-action: none; }
    .grip::before { content: ''; position: absolute; top: 11px; inset-inline: 0; margin-inline: auto; width: 40px; height: 5px; border-radius: 3px; background: var(--ink-3); opacity: 0.4; }
    .sections.off, .scroll.off { display: none; }
    :global(html.typing) .foot { display: none; } /* the keyboard is up: the list gets the room */

    /* page 1: every section as a tile, filling the sheet */
    .sections {
      flex: 1 1 auto;
      min-height: 0;
      display: grid;
      grid-template-columns: repeat(3, minmax(0, 1fr));
      grid-auto-rows: 1fr; /* equal rows that fill the sheet, and grow when a label wraps or the text size is up */
      gap: 10px;
      padding: 2px max(16px, env(safe-area-inset-right)) 12px max(16px, env(safe-area-inset-left));
      border-bottom: 0;
      overflow-y: auto;
      overscroll-behavior: contain;
    }
    .sections li { display: flex; }
    .sections .row {
      flex: 1;
      flex-direction: column;
      justify-content: center;
      gap: 8px;
      min-height: 84px;
      padding: 8px 6px;
      border-radius: 14px;
      background: var(--card);
      box-shadow: inset 0 0 0 1px var(--rule);
      text-align: center;
      font-size: 0.8125rem;
      line-height: 1.2;
      touch-action: pan-y; /* the sheet still scrolls when the tiles don't fit; a lifted tile holds that off (see the touchmove listener) */
      transition: transform 100ms ease-out, background-color 120ms ease-out;
    }
    .sections .row:active { transform: scale(0.97); }
    .sections .row.sel { background: var(--card); box-shadow: inset 0 0 0 2px var(--accent); }
    .sections .tile { width: 44px; height: 44px; border-radius: 12px; }
    .sections .tile :global(svg) { width: 22px; height: 22px; }
    .settings-tile .tile { background: var(--well); color: var(--ink-2); box-shadow: inset 0 0 0 1px var(--rule-strong); } /* plain, not a colour of its own: it is no section */
    .sections .name { flex: none; max-width: 100%; white-space: normal; overflow: visible; overflow-wrap: anywhere; text-wrap: balance; }
    .sections .badge { position: absolute; top: 6px; inset-inline-end: 8px; }
    /* no corner button on a tile: a long press lifts it (and, let go in place, opens this menu); the button stays for a screen reader and, focused, for the keyboard */
    .sections .dots { width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
    .sections .dots:focus-visible { width: 28px; height: 28px; clip-path: none; background: var(--card); box-shadow: inset 0 0 0 1px var(--rule-strong); }

    /* page 2: the recipe library, shelves as tiles and the rest as roomy rows */
    .scroll { flex: 1 1 auto; min-height: 0; padding: 0 max(16px, env(safe-area-inset-right)) 12px max(16px, env(safe-area-inset-left)); overscroll-behavior: contain; }
    .scroll > h2:first-child { display: none; } /* the page switch already says Library */
    .scroll h2 { margin: 16px 4px 6px; }
    .scroll ul { padding: 0; }
    .scroll .row { min-height: 48px; padding: 0 12px; gap: 12px; border-radius: 12px; font-size: 0.9375rem; }
    .scroll .glyph { width: 24px; }
    .scroll .count { font-size: 0.9375rem; }
    .shelves { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 8px; margin-top: 4px; }
    .shelves .row { flex-direction: column; justify-content: center; gap: 4px; min-height: 80px; padding: 8px 6px; border-radius: 14px; background: var(--card); box-shadow: inset 0 0 0 1px var(--rule); text-align: center; font-size: 0.8125rem; line-height: 1.2; }
    .shelves .row.sel { background: var(--accent); box-shadow: none; }
    .shelves .name { flex: none; max-width: 100%; white-space: normal; overflow-wrap: anywhere; }
    .shelves .count { font-size: 0.8125rem; }
    .cats-head { margin-inline: 0; }
    .cats-head h2 { margin: 0 4px; }
    .add { width: 44px; height: 44px; border-radius: 12px; }
    .cat-find { margin-inline: 0; }
    .cat { display: flex; align-items: center; }
    .cat .row { flex: 1; min-width: 0; }
    .disclose { position: static; flex: none; width: 40px; height: 48px; border-radius: 12px; }
    .disclose :global(svg) { width: 14px; height: 14px; }
    .cat:not(:has(.disclose)) .row { margin-inline-start: 40px; }
    .scroll .sub { min-height: 44px; padding-inline-start: 52px; font-size: 0.9375rem; }

    /* the bottom row, where the thumb rests: the page switch, the theme and Close (Settings is the grid's last tile) */
    .foot { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; margin-top: 0; padding: 10px max(16px, env(safe-area-inset-right)) calc(10px + env(safe-area-inset-bottom)) max(16px, env(safe-area-inset-left)); }
    .foot a.row { order: -1; flex: 1 1 100%; width: auto; }
    .foot-row { display: contents; }
    .pages { display: grid; grid-auto-flow: column; grid-auto-columns: 1fr; flex: 1 1 0; min-width: 0; position: relative; padding: 3px; border-radius: 14px; background: var(--well); box-shadow: inset 0 0 0 1px var(--rule-strong); }
    .pages::before {
      content: '';
      position: absolute;
      top: 3px;
      bottom: 3px;
      inset-inline-start: 3px;
      width: calc(50% - 3px);
      border-radius: 11px;
      background: var(--pill);
      box-shadow: 0 1px 2px rgba(0, 0, 0, 0.12), 0 0 0 0.5px var(--rule-strong);
      transition: transform 260ms var(--ease-spring);
    }
    .pages.lib::before { transform: translateX(calc(100% * var(--dir))); }
    .pages button { position: relative; display: flex; align-items: center; justify-content: center; gap: 6px; min-width: 0; min-height: 42px; padding: 0 8px; border-radius: 11px; color: var(--ink-2); font-size: 0.875rem; font-weight: var(--w-semi); transition: color 120ms ease-out; }
    .pages button[aria-pressed='true'] { color: var(--ink); }
    .pages button span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
    .foot-row .row { display: none; }
    .mode, .shut { flex: none; display: grid; place-items: center; width: 48px; min-height: 48px; border-radius: 14px; background: var(--card); box-shadow: inset 0 0 0 1px var(--rule); color: var(--ink-2); }
    .shut:active, .mode:active { background: var(--rule-strong); }
    .mode :global(svg), .shut :global(svg) { width: 22px; height: 22px; }
  }
  @media (max-width: 720px) and (prefers-reduced-motion: reduce) { .sidebar, .pages::before { transition: none; } }
</style>
