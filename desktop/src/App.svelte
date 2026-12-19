<script lang="ts">
  import { tx, txn } from './lib/i18n.svelte';
  import { tick } from 'svelte';
  import { fly } from 'svelte/transition';
  import { prefersReducedMotion } from 'svelte/motion';
  import Sidebar from './lib/Sidebar.svelte';
  import BottomNav from './lib/BottomNav.svelte';
  import RecipeList from './lib/RecipeList.svelte';
  import RecipeDetail from './lib/RecipeDetail.svelte';
  import RecipeEditor from './lib/RecipeEditor.svelte';
  import CookMode from './lib/CookMode.svelte';
  import TimerTray from './lib/TimerTray.svelte';
  import Segmented from './lib/Segmented.svelte';
  import Icon from './lib/Icon.svelte';
  import Menu, { type MenuItem } from './lib/Menu.svelte';
  import Dialog from './lib/Dialog.svelte';
  import MealDialog from './lib/MealDialog.svelte';
  import GroceryDialog from './lib/GroceryDialog.svelte';
  import ImportPage from './lib/ImportPage.svelte';
  import ReviewPage from './lib/ReviewPage.svelte';
  import GroceriesPage from './lib/GroceriesPage.svelte';
  import PantryPage from './lib/PantryPage.svelte';
  import FoodsPage from './lib/FoodsPage.svelte';
  import DiaryPage from './lib/DiaryPage.svelte';
  import HomePage from './lib/HomePage.svelte';
  import ReportsPage from './lib/ReportsPage.svelte';
  import TargetsPage from './lib/TargetsPage.svelte';
  import BodyPage from './lib/BodyPage.svelte';
  import { targetsDirty } from './lib/targets.svelte';
  import PlanPage from './lib/PlanPage.svelte';
  import NewRecipeDialog from './lib/NewRecipeDialog.svelte';
  import SettingsPage from './lib/SettingsPage.svelte';
  import UpdateBanner from './lib/UpdateBanner.svelte';
  import BackupBanner from './lib/BackupBanner.svelte';
  import { armBack, pushLayer } from './lib/back';
  import { update, checkForUpdate, holdsUnsaved } from './lib/updates.svelte';
  import { loadAccount, syncAccount } from './lib/sync.svelte';
  import * as api from './lib/api';
  import { copyRich, recipeText } from './lib/copy';
  import type { Card, Detail, Draft, Overview, Review, Section } from './lib/api';

  // Per-viewer conveniences only; the library itself lives in Rust.
  const remembered = (k: string) => { try { return localStorage.getItem(k); } catch { return null; } };
  const remember = (k: string, v: string) => { try { localStorage.setItem(k, v); } catch { /* private mode */ } };

  let ov: Overview | null = $state(null);
  let section: Section = $state('home');
  /** which Settings tab opens (another page can ask for one) */
  let settingsTab: 'sync' | 'backup' | 'history' | 'trackers' | 'online' | 'agent' | 'appearance' | 'about' = $state('sync');
  let backupBanner: { refreshStatus: () => Promise<void> } | undefined = $state();
  let view = $state('all');
  let search = $state('');
  let sort = $state(Number(remembered('sort') ?? -1));
  let mode: 'grid' | 'list' = $state(remembered('mode') === 'list' ? 'list' : 'grid');
  let foodUnits: 'metric' | 'us' = $state(remembered('foodUnits') === 'us' ? 'us' : 'metric');
  let cards: Card[] = $state([]);
  let entering = $state(true);
  let open: Detail | null = $state(null);
  let heroId: number | null = $state(null);
  let editing: { id: number; draft: Draft } | null = $state(null);
  let cooking: Detail | null = $state(null);
  let logIntent: 'food' | 'exercise' | 'weight' | null = $state(null); // Home's + button: what the Diary opens on arrival
  let navOpen = $state(false); // the sidebar drawer, at phone width
  let toast = $state('');
  let toastOk = $state(false);
  let toastAction: { label: string; run: () => void } | null = $state(null);
  let menu: { x: number; y: number; items: MenuItem[] } | null = $state(null);
  let mealFor: { id: number; name: string } | null = $state(null);
  // On a phone the Import page is tucked away in More, so "New recipe" asks how first (a link, pasted text or a blank recipe); a PC goes straight to the editor.
  let choosingNew = $state(false);
  const newRecipe = () => (matchMedia('(max-width: 720px), (pointer: coarse)').matches ? (choosingNew = true) : startEdit(0));
  let groceryFor: { id: number; name: string } | null = $state(null);
  let confirmDelete: { ids: number[]; what: string } | null = $state(null);
  // something to say about the library file: recovered, replaced behind our back, or damaged (blocks until a choice)
  let notice: api.Notice | null = $state(null);
  let savedVersions: api.SavedVersion[] = $state([]);
  let savedBackups: api.SavedVersion[] = $state([]);
  let recovering = $state(false);
  let backupPicker: HTMLInputElement | undefined = $state();
  // imported recipes waiting for review; `review` is the one on screen
  let review: Review | null = $state(null);
  let queue: Review[] = $state([]);
  // days the Meals page asked Groceries to make a list for
  let planFor: [number, number] | null = $state(null);
  let scrolled = $state(false);
  let scroller: HTMLElement;
  let searchBox: HTMLInputElement | undefined = $state();
  let savedScroll = 0;
  let seq = 0;
  let toastTimer = 0;

  const viewNames: Record<string, string> = $derived({
    all: tx('All Recipes'), recent: tx('Most Recent'), top: tx('Top Rated'),
    favorites: tx('Favorites'), uncategorized: tx('Uncategorized'), trash: tx('Trash'),
  });
  const title = $derived(view.startsWith('cat:') ? view.slice(4).split('/').join(' › ') : viewNames[view]);
  const sortNames = $derived([tx('Name'), tx('Rating'), tx('Newest'), tx('Oldest')]);
  const setSort = (v: number) => { sort = v; load(); };
  // the same four choices behind one button, for a toolbar too narrow to show them side by side
  function sortMenu(e: MouseEvent) {
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    menu = { x: r.left, y: r.bottom + 6, items: sortNames.map((label, i) => ({ label, checked: i === Math.max(sort, 0), run: () => setSort(i) })) };
  }

  /** Show a note at the bottom: an error, or (ok) a confirmation, optionally with an Undo-style action. `stay` keeps it until dismissed. */
  function fail(msg: string, ok = false, action: { label: string; run: () => void } | null = null, stay = false) {
    toast = msg;
    toastOk = ok;
    toastAction = action;
    clearTimeout(toastTimer);
    if (!stay) toastTimer = window.setTimeout(() => (toast = ''), action ? 10000 : 6000); // stay: until Dismiss
  }
  const note = (msg: string, action: { label: string; run: () => void } | null = null) => fail(msg, true, action);

  /** the tab Tiffin opens on is applied once, at start, and only while nothing has moved the window off the first page yet */
  let launched = false;
  async function refresh() {
    try {
      ov = await api.overview();
      if (!launched) {
        launched = true;
        if (section === 'home' && api.tabNames[ov.launch]) section = ov.launch;
      }
      if (sort < 0) sort = ov.sort;
      await load();
      // assign only: reading `notice` here would make the effect that calls refresh() depend on it
      const n = await api.pendingNotice();
      if (n) {
        if (n.kind === 'damaged') [savedVersions, savedBackups] = await Promise.all([api.snapshots(), api.backups()]);
        notice = n;
      }
    } catch (e) {
      fail(String(e));
    }
  }

  async function load() {
    const mine = ++seq; // a slower older answer never replaces a newer one
    const got = await api.list(view, search, Math.max(sort, 0));
    if (mine === seq) cards = got;
  }

  const nameOf = (p: string) => p.split(/[\\/]/).pop() ?? p;
  const folderOf = (p: string) => p.slice(0, Math.max(p.lastIndexOf('\\'), p.lastIndexOf('/')));

  /** One of the ways out of a damaged library. On success the lock is gone; on failure the dialog stays. */
  async function recover(job: () => Promise<string>) {
    if (recovering) return; // the buttons use aria-disabled, not disabled, so keyboard focus stays on them; this guard does the blocking
    recovering = true;
    try {
      const msg = await job();
      notice = null;
      note(msg);
      await refresh();
    } catch (e) {
      fail(String(e));
    }
    recovering = false;
  }
  async function chooseBackupFile(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const f = input.files?.[0];
    input.value = '';
    if (f) {
      try {
        const text = await f.text();
        recover(() => api.restoreBackup(null, text));
      } catch (e) {
        fail(String(e));
      }
    }
  }

  /** Run a page change as a view transition (photo grows from its card), or plainly. */
  async function transition(update: () => Promise<void> | void) {
    if (!document.startViewTransition || prefersReducedMotion.current) {
      await update();
      return;
    }
    await document.startViewTransition(async () => {
      await update();
      await tick();
    }).finished;
  }

  /** Run a change, then show the library (and the open recipe) as they are now. */
  async function act(job: Promise<unknown>, msg = '', action: { label: string; run: () => void } | null = null) {
    try {
      await job;
      if (msg) note(msg, action);
    } catch (e) {
      fail(String(e));
    }
    await refresh();
    if (open) {
      const id = open.card.id;
      open = await api.recipe(id, 1, 'original').catch(() => null);
    }
  }

  function trash(ids: number[], name: string) {
    if (open && ids.includes(open.card.id)) back(false);
    act(api.setTrashed(ids, true), tx('Moved “{name}” to Trash', { name }), { label: tx('Undo'), run: () => act(api.setTrashed(ids, false), tx('Put back')) });
  }

  async function deleteForever(ids: number[]) {
    confirmDelete = null;
    if (open && ids.includes(open.card.id)) await back(false);
    try {
      const n = await api.deleteForever(ids);
      note(txn('Deleted {n} recipe for good', 'Deleted {n} recipes for good', n));
    } catch (e) {
      fail(String(e));
    }
    await refresh();
  }

  /** A recipe as formatted text, at its saved servings and units (the open recipe's own Copy button copies it as shown). */
  async function copyRecipe(id: number) {
    try {
      const t = recipeText(await api.recipe(id, 1, 'original'));
      await copyRich(t.plain, t.html);
      note(tx('Copied the recipe'));
    } catch (e) {
      fail(tx('Couldn\'t copy the recipe: {String}', { String: String(e) }));
    }
  }

  /** The right-click menu for a recipe (the classic app's, in its order). */
  function recipeMenu(c: Card, x: number, y: number) {
    const items: MenuItem[] = c.in_trash
      ? [
          { label: tx('Put Back'), icon: 'back', run: () => act(api.setTrashed([c.id], false), tx('Put “{name}” back', { name: c.name })) },
          'sep',
          { label: tx('Delete Forever…'), icon: 'trash', danger: true, run: () => (confirmDelete = { ids: [c.id], what: `“${c.name}”` }) },
        ]
      : [
          ...(open?.card.id === c.id ? [] : [{ label: tx('Open'), run: () => openById(c.id) }]),
          { label: tx('Edit'), icon: 'pencil', run: () => startEdit(c.id) },
          'sep',
          { label: tx('Copy Recipe'), icon: 'copy', run: () => copyRecipe(c.id) },
          { label: tx('Duplicate'), icon: 'copy', run: () => act(api.duplicate(c.id), tx('Made a copy of “{name}”', { name: c.name })) },
          'sep',
          { label: tx('Add to Grocery List…'), icon: 'cart', run: () => (groceryFor = { id: c.id, name: c.name }) },
          { label: tx('Add to Meal Plan…'), icon: 'calendar', run: () => (mealFor = { id: c.id, name: c.name }) },
          { label: c.favorite ? tx('Remove from Favorites') : tx('Add to Favorites'), icon: 'heart', run: () => act(api.setFavorite(c.id, !c.favorite)) },
          { label: c.pinned ? tx('Unpin') : tx('Pin to Sidebar'), icon: 'pin', run: () => act(api.setPinned(c.id, !c.pinned)) },
          'sep',
          { label: tx('Move to Trash'), icon: 'trash', danger: true, run: () => trash([c.id], c.name) },
        ];
    menu = { x, y, items };
  }

  async function openById(id: number) {
    if (busyEditing()) return;
    parkReview();
    section = 'recipes';
    try {
      const d = await api.recipe(id, 1, 'original');
      if (!open) savedScroll = scroller.scrollTop;
      open = d;
      scroller.scrollTop = 0;
    } catch (e) {
      fail(String(e));
    }
  }

  // ---- importing ----
  /** A recipe read from the web, pasted text or the inbox, waiting to be checked and saved. */
  function queueReview(rv: Review, show: boolean) {
    if (show && !review) {
      review = rv;
      scroller.scrollTop = 0;
    } else queue = [...queue, rv];
  }
  /** Leaving the review page keeps the recipe waiting on the Browser page instead of losing it. */
  function parkReview() {
    if (review) {
      queue = [review, ...queue];
      review = null;
    }
  }
  function nextReview() {
    review = queue[0] ?? null;
    queue = queue.slice(1);
    scroller.scrollTop = 0;
  }
  async function reviewSaved(id: number, msg: string) {
    review = null;
    await refresh();
    if (queue.length) {
      nextReview();
      note(tx('{msg}. {v} more to review.', { msg, v: queue.length + 1 }));
    } else {
      note(msg);
      await openById(id);
    }
  }
  async function pollInbox() {
    if (document.hidden) return;
    try {
      const got = await api.takeInbox();
      got.notes.forEach((n) => note(n));
      const launch = await api.launchNotes();
      if (launch.length) fail(launch.join(' '), false, null, true);
      if (got.notes.length) refresh();
      for (const rv of got.reviews) {
        const show = section === 'browser' && !editing && !cooking;
        queueReview(rv, show);
        if (!show) note(tx('“{name}” arrived in the inbox', { name: rv.recipe.name || tx('A recipe') }), { label: tx('Review'), run: () => { section = 'browser'; if (!review) nextReview(); } });
      }
    } catch {
      /* the next poll tries again */
    }
  }
  $effect(() => {
    if (api.noDesktop) return;
    const t = window.setInterval(pollInbox, 3000);
    return () => clearInterval(t);
  });

  // Sync with the shared folder when the app opens and every 5 minutes (only if it's set up).
  // A failure is reported once, not every time it retries.
  let syncFailed = false;
  async function autoSync() {
    try {
      const msg = await api.autoSync();
      if (msg != null) {
        syncFailed = false;
        await refresh();
      }
    } catch (e) {
      if (!syncFailed) fail(tx('Sync didn’t work: {e}', { e: String(e) }));
      syncFailed = true;
    }
  }
  $effect(() => {
    if (api.noDesktop) return;
    autoSync();
    const t = window.setInterval(autoSync, 5 * 60_000);
    return () => clearInterval(t);
  });

  // Sync with a Tiffin account when the app opens, every 5 minutes, and whenever the window is shown or hidden (so a
  // change made here is sent before the person picks up another device). Nothing happens while signed out.
  let accountFailed = false;
  async function accountSync() {
    try {
      if (await syncAccount()) await refresh();
      accountFailed = false;
    } catch (e) {
      if (!accountFailed) fail(tx('Sync didn’t work: {e}', { e: String(e) }));
      accountFailed = true;
    }
  }
  $effect(() => {
    loadAccount().then(accountSync);
    const t = window.setInterval(accountSync, 5 * 60_000);
    document.addEventListener('visibilitychange', accountSync);
    return () => { clearInterval(t); document.removeEventListener('visibilitychange', accountSync); };
  });

  // A quiet update check 5 s after launch; a failure shows nothing and the next launch tries again.
  $effect(() => {
    if (api.noDesktop) return;
    const t = setTimeout(() => checkForUpdate(false), 5000);
    return () => clearTimeout(t);
  });
  // An open editor, a recipe under review or imported recipes waiting hold an update install back.
  holdsUnsaved(() => editing !== null || review !== null || queue.length > 0);
  // The Targets draft outlives its page, so an install waits for it even while the page is closed.
  holdsUnsaved(targetsDirty);
  // Rust enforces it where the install runs; this also runs on mount, so a reload clears a stale value.
  $effect(() => {
    if (api.noDesktop) return;
    api.setUnsaved(update.unsaved).catch((e) => fail(String(e)));
  });

  const busyEditing = () => (editing ? (fail(tx('Save or cancel the recipe you’re editing first.')), true) : false);

  async function startEdit(id: number) {
    try {
      const draft = await api.draft(id);
      if (!open) savedScroll = scroller.scrollTop;
      editing = { id, draft };
      scroller.scrollTop = 0;
    } catch (e) {
      fail(String(e));
    }
  }

  async function saved(id: number) {
    const isNew = editing?.id === 0;
    editing = null;
    try {
      open = await api.recipe(id, 1, 'original');
    } catch (e) {
      open = null;
      fail(String(e));
    }
    scroller.scrollTop = 0;
    fail(isNew ? tx('Recipe added') : tx('Changes saved'), true);
    await refresh();
  }

  async function chooseView(v: string) {
    if (busyEditing()) return;
    parkReview();
    section = 'recipes';
    if (open) await back(false);
    view = v;
    search = '';
    entering = true;
    await load();
    scroller.scrollTop = 0;
    setTimeout(() => (entering = false), 700);
  }

  async function openRecipe(c: Card) {
    let d: Detail;
    try {
      d = await api.recipe(c.id, 1, 'original');
    } catch (e) {
      return fail(String(e));
    }
    savedScroll = scroller.scrollTop;
    entering = false;
    heroId = c.id;
    await tick();
    await transition(() => {
      heroId = null;
      open = d;
      scroller.scrollTop = 0;
    });
  }

  async function back(animated = true) {
    if (!open) return;
    const id = open.card.id;
    const go = async () => {
      open = null;
      heroId = id;
      await tick();
      scroller.scrollTop = savedScroll;
    };
    if (animated) await transition(go);
    else await go();
    heroId = null;
  }

  // Phone: back closes the newest of these, then goes to the start tab, and only from there leaves (back.ts). A layer is registered
  // while its thing is on screen. Each flag is a boolean, so a reloaded `open` doesn't move its layer above a newer dialog.
  const isOpen = $derived(open !== null);
  const isEditing = $derived(editing !== null);
  const isCooking = $derived(cooking !== null);
  const isReviewing = $derived(review !== null);
  $effect(() => { if (navOpen) return pushLayer(() => (navOpen = false)); });
  $effect(() => { if (isOpen) return pushLayer(() => back(false)); });
  $effect(() => { if (isEditing) return pushLayer(() => window.dispatchEvent(new Event('tiffinback'))); }); // the editor asks before discarding
  $effect(() => { if (isCooking) return pushLayer(() => (cooking = null)); });
  $effect(() => { if (isReviewing) return pushLayer(parkReview); }); // the recipe waits on the Browser page, as when you leave by a tab
  /** A tab was chosen (bottom bar, drawer, or back). */
  const goSection = (s: Section) => { if (!busyEditing()) { parkReview(); planFor = null; section = s; scroller.scrollTop = 0; navOpen = false; } };
  function backToStart() {
    const start: Section = ov && api.tabNames[ov.launch] ? ov.launch : 'home';
    if (section === start) return false;
    goSection(start);
    return true;
  }
  function backHint() {
    const m = tx('Press back again to leave Tiffin');
    note(m);
    setTimeout(() => { if (toast === m) toast = ''; }, 2500); // as long as the second press counts
  }
  $effect(() => armBack(backToStart, backHint));
  // Phone: the on-screen keyboard takes half the screen, so the tab bar steps aside while a field has focus.
  $effect(() => {
    const field = (e: Event) => e.target instanceof HTMLElement && e.target.matches('input:not([type=checkbox],[type=radio],[type=range]), textarea');
    const on = (e: Event) => { if (field(e)) document.documentElement.classList.add('typing'); };
    const off = () => document.documentElement.classList.remove('typing');
    // The keyboard's own hide key leaves the field focused, so no focusout comes. The page growing back by a keyboard's height says
    // it is gone: the tabs return and the field lets go, so the next tap on it counts as a fresh focus (and brings the keyboard back).
    const vv = window.visualViewport;
    const sized: EventTarget = vv ?? window;
    const height = () => vv?.height ?? innerHeight;
    let was = height();
    const resized = () => {
      const now = height();
      if (now > was + 100 && document.documentElement.classList.contains('typing')) { off(); (document.activeElement as HTMLElement | null)?.blur(); }
      was = now;
    };
    document.addEventListener('focusin', on);
    document.addEventListener('focusout', off);
    sized.addEventListener('resize', resized);
    return () => { document.removeEventListener('focusin', on); document.removeEventListener('focusout', off); sized.removeEventListener('resize', resized); };
  });
  // Phone: a swipe right from the left edge opens the menu drawer (a swipe left closes it).
  $effect(() => {
    let x0 = 0, y0 = 0, edge = false;
    const start = (e: TouchEvent) => { const t = e.touches[0]; x0 = t.clientX; y0 = t.clientY; edge = t.clientX <= 40; };
    const end = (e: TouchEvent) => {
      const t = e.changedTouches[0], dx = t.clientX - x0, dy = Math.abs(t.clientY - y0);
      if (!matchMedia('(max-width: 720px)').matches || dy > Math.abs(dx) / 1.5) return;
      if (!navOpen && edge && dx > 60 && open === null && editing === null && cooking === null) navOpen = true;
      else if (navOpen && dx < -60) navOpen = false;
    };
    document.addEventListener('touchstart', start, { passive: true });
    document.addEventListener('touchend', end, { passive: true });
    return () => { document.removeEventListener('touchstart', start); document.removeEventListener('touchend', end); };
  });
  function keys(e: KeyboardEvent) {
    if (e.key === 'Escape' && navOpen) { navOpen = false; return; }
    if (editing || cooking || review || menu || section !== 'recipes') return; // those pages handle their own keys
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'n' && section === 'recipes') {
      e.preventDefault();
      startEdit(0);
    } else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'f') {
      e.preventDefault();
      if (open) back(false);
      searchBox?.focus();
      searchBox?.select();
    } else if (e.key === 'Escape') {
      if (open) back();
      else if (search) { search = ''; load(); }
    } else if (e.altKey && e.key === 'ArrowLeft') {
      back();
    }
  }

  $effect(() => { refresh(); });
  $effect(() => { if (sort >= 0) remember('sort', String(sort)); remember('mode', mode); remember('foodUnits', foodUnits); });
  setTimeout(() => (entering = false), 900);
</script>

<svelte:window onkeydown={keys} onmouseup={(e) => { if (e.button === 3 && !editing && !cooking) back(); }} />

<div class="app">
  <Sidebar
    {ov}
    {section}
    {view}
    waiting={queue.length + (review ? 1 : 0)}
    drawer={navOpen}
    onsection={goSection}
    onview={(v) => { navOpen = false; chooseView(v); }}
    onpinned={(id) => { navOpen = false; openById(id); }}
    onorder={async (order) => { try { await api.setSidebarOrder(order); ov = await api.overview(); } catch (e) { fail(String(e)); } }}
    onlaunch={async (tab) => { try { await api.setLaunchPage(tab); ov = await api.overview(); note(tx('Tiffin will open on {v}.', { v: api.tabNames[tab] })); } catch (e) { fail(String(e)); } }}
    onpinnedmenu={async (id, x, y) => { try { recipeMenu((await api.recipe(id, 1, 'original')).card, x, y); } catch (e) { fail(String(e)); } }}
    onnewrecipe={() => { if (busyEditing()) return; parkReview(); navOpen = false; section = 'recipes'; newRecipe(); }}
    onaddcategory={async (parent, name) => { try { await api.addCategory(parent, name); ov = await api.overview(); return null; } catch (e) { return String(e); } }}
    onrenamecategory={async (path, name) => {
      try {
        const p = await api.renameCategory(path, name);
        if (view === 'cat:' + path || view.startsWith('cat:' + path + '/')) view = 'cat:' + p + view.slice(4 + path.length);
        ov = await api.overview();
        await load();
        return { path: p };
      } catch (e) {
        return { error: String(e) };
      }
    }}
    ondeletecategory={async (path) => {
      try {
        await api.deleteCategory(path);
        if (view === 'cat:' + path || view.startsWith('cat:' + path + '/')) view = 'all';
        ov = await api.overview();
        await load();
        note(tx('Category deleted. Its recipes are still in your library.'));
      } catch (e) {
        fail(String(e));
      }
    }}
  />

  <main bind:this={scroller} onscroll={() => (scrolled = scroller.scrollTop > 4)}>
    {#if api.isWeb}
      <BackupBanner
        bind:this={backupBanner}
        hidden={section === 'settings' && settingsTab === 'backup'}
        onerror={fail}
        onnote={note}
        onopenbackup={() => { if (!busyEditing()) { parkReview(); planFor = null; settingsTab = 'backup'; section = 'settings'; scroller.scrollTop = 0; } }}
      />
    {:else}
      <UpdateBanner />
    {/if}
    {#if editing}
      <div class="content">
        {#key editing}
          <RecipeEditor
            id={editing.id}
            initial={editing.draft}
            categories={ov?.categories ?? []}
            onsaved={saved}
            oncancel={() => { editing = null; if (!open) tick().then(() => (scroller.scrollTop = savedScroll)); }}
            onerror={fail}
            onnote={(m) => fail(m, true)}
          />
        {/key}
      </div>
    {:else if review}
      <div class="content">
        {#key review}
          <ReviewPage
            initial={review}
            categories={ov?.categories ?? []}
            waiting={queue.length}
            onsaved={reviewSaved}
            ondiscard={() => { nextReview(); if (!review) note(tx('Discarded')); }}
            onerror={fail}
            onnote={note}
          />
        {/key}
      </div>
    {:else if section === 'browser'}
      <div class="content">
        <ImportPage
          {queue}
          onreview={(rv) => queueReview(rv, true)}
          onopen={(i) => { review = queue[i]; queue = queue.filter((_, j) => j !== i); scroller.scrollTop = 0; }}
          onsetupagent={() => { settingsTab = 'agent'; section = 'settings'; scroller.scrollTop = 0; }}
          onerror={fail}
          onnote={note}
        />
      </div>
    {:else if section === 'groceries'}
      <GroceriesPage plan={planFor} onerror={fail} onnote={note} />
    {:else if section === 'meals' && ov}
      <PlanPage
        today={ov.today}
        categories={ov.categories}
        onopen={openById}
        onplan={(f, t) => { planFor = [f, t]; section = 'groceries'; }}
        onerror={fail}
        onnote={note}
      />
    {:else if section === 'settings'}
      <SettingsPage bind:tab={settingsTab} onchanged={refresh} onbackup={() => backupBanner?.refreshStatus()} onerror={fail} onnote={note} />
    {:else if section === 'pantry'}
      <PantryPage onerror={fail} onnote={note} />
    {:else if section === 'foods'}
      <FoodsPage bind:units={foodUnits} onchanged={refresh} onerror={fail} onnote={note} />
    {:else if section === 'home'}
      <HomePage onerror={fail} ongoto={(s, log) => { if (!busyEditing()) { parkReview(); planFor = null; if (log) logIntent = log; section = s; scroller.scrollTop = 0; } }} />
    {:else if section === 'reports'}
      <ReportsPage onerror={fail} ongoto={(s) => { if (!busyEditing()) { parkReview(); planFor = null; section = s; scroller.scrollTop = 0; } }} />
    {:else if section === 'diary'}
      <DiaryPage bind:intent={logIntent} units={foodUnits} onerror={fail} onnote={note} ongoto={(s) => { if (!busyEditing()) { parkReview(); planFor = null; section = s; scroller.scrollTop = 0; } }} />
    {:else if section === 'targets'}
      <TargetsPage onerror={fail} onnote={note} />
    {:else if section === 'body'}
      <BodyPage onerror={fail} onnote={note} />
    {:else if section !== 'recipes'}
      <!-- a page whose data hasn't loaded yet shows nothing, rather than falling through to the recipe list -->
    {:else}
      <header class="toolbar" class:scrolled>
        {#if open}
          <button class="back" onclick={() => back()}><Icon name="back" size={18} /> {title}</button>
        {:else}
          <div class="heading">
            <h1>{title}</h1>
            <span class="count num">{txn('{n} recipe', '{n} recipes', cards.length)}</span>
          </div>
          <div class="tools">
            <Segmented label={tx('Layout')} options={['grid', 'list'] as ('grid' | 'list')[]} value={mode} onchange={(m) => (mode = m)}>
              {#snippet item(m)}<Icon name={m} size={16} /><span class="sr">{m === 'grid' ? tx('Grid') : tx('List')}</span>{/snippet}
            </Segmented>
            {#if view !== 'recent' && view !== 'top'}
              {@const sorted = tx('Sorted by {name}', { name: sortNames[Math.max(sort, 0)] })}
              <div class="sortfull">
                <Segmented label={tx('Sort by')} title={tx('Sort by')} options={[0, 1, 2, 3]} value={Math.max(sort, 0)} status={(i) => tx('Sorted by {name}', { name: sortNames[i] })} onchange={setSort}>
                  {#snippet item(i)}{sortNames[i]}{/snippet}
                </Segmented>
              </div>
              <button class="icon sortmenu" aria-label={sorted} title={sorted} aria-haspopup="menu" onclick={sortMenu}><Icon name="sort" size={17} /></button>
            {/if}
            {#if view === 'trash' && cards.length}
              <button class="empty-trash" onclick={() => (confirmDelete = { ids: cards.map((c) => c.id), what: cards.length === 1 ? `“${cards[0].name}”` : tx('all {length} recipes in the Trash', { length: cards.length }) })}>{tx('Empty Trash')}</button>
            {/if}
            <button class="new" onclick={newRecipe} title={tx('New recipe (Ctrl+N)')}><Icon name="plus" size={17} /><span class="sr">{tx('New recipe')}</span></button>
            <label class="search">
              <Icon name="search" size={16} />
              <input bind:this={searchBox} bind:value={search} oninput={(e) => { search = e.currentTarget.value; load(); }} placeholder={tx('Search')} aria-label={tx('Search recipes')} spellcheck="false" />
              {#if search}<button class="clear" aria-label={tx('Clear search')} onclick={() => { search = ''; load(); searchBox?.focus(); }}><Icon name="close" size={13} /></button>{/if}
            </label>
          </div>
        {/if}
      </header>

      <div class="content">
        {#if open}
          {#key open}
            <RecipeDetail
              initial={open}
              onchanged={refresh}
              onerror={fail}
              onnote={(m) => note(m)}
              onedit={() => startEdit(open!.card.id)}
              oncook={(d) => (cooking = d)}
              onmenu={(x, y) => recipeMenu(open!.card, x, y)}
              onreview={() => api.reviewExisting(open!.card.id).then((rv) => { review = rv; scroller.scrollTop = 0; }, (e) => fail(String(e)))}
              onrestore={() => act(api.setTrashed([open!.card.id], false), tx('Put back'))}
              ondelete={() => (confirmDelete = { ids: [open!.card.id], what: `“${open!.card.name}”` })}
            />
          {/key}
        {:else if cards.length}
          <RecipeList {cards} {mode} {entering} {heroId} onopen={openRecipe} onmenu={recipeMenu} />
        {:else if ov}
          <div class="empty">
            <h2>{search ? tx('Nothing matches “{search}”', { search }) : view === 'trash' ? tx('Trash is empty') : tx('No recipes here yet')}</h2>
            <p>{search ? tx('Search looks in names, ingredients, directions, notes and sources.') : tx('Recipes you file under this shelf show up here.')}</p>
          </div>
        {/if}
      </div>
    {/if}
  </main>

  <BottomNav {section} onsection={goSection} onmore={() => (navOpen = true)} />
  {#if navOpen}<button class="scrim" aria-label={tx('Close menu')} onclick={() => (navOpen = false)}></button>{/if}
</div>

{#if cooking}
  <CookMode d={cooking} onclose={() => (cooking = null)} onerror={fail} />
{/if}

<TimerTray />

{#if menu}<Menu x={menu.x} y={menu.y} items={menu.items} onclose={() => (menu = null)} />{/if}
{#if mealFor && ov}
  <MealDialog id={mealFor.id} name={mealFor.name} today={ov.today} onclose={() => (mealFor = null)} ondone={(m) => { mealFor = null; note(m); }} onerror={fail} />
{/if}
{#if choosingNew}
  <NewRecipeDialog
    onclose={() => (choosingNew = false)}
    onwrite={() => { choosingNew = false; startEdit(0); }}
    onreview={(rv) => { choosingNew = false; queueReview(rv, true); }}
  />
{/if}
{#if groceryFor}
  <GroceryDialog id={groceryFor.id} name={groceryFor.name} onclose={() => (groceryFor = null)} ondone={(m) => { groceryFor = null; note(m); }} onerror={fail} />
{/if}
{#if confirmDelete}
  {@const c = confirmDelete}
  <Dialog title={tx('Delete Forever?')} onclose={() => (confirmDelete = null)}>
    <p style="margin:0;color:var(--ink)">{tx('Delete {what} for good?', { what: c.what })}</p>
    <p class="fine">{api.noDesktop ? tx('If you change your mind, Version History in Settings can still roll back.') : tx('They’ll be removed from every synced device. If you change your mind, Version History in Settings can still roll back.')}</p>
    {#snippet actions()}
      <button class="btn" onclick={() => (confirmDelete = null)}>{tx('Cancel')}</button>
      <button class="btn danger" onclick={() => deleteForever(c.ids)}>{tx('Delete Forever')}</button>
    {/snippet}
  </Dialog>
{/if}

{#if notice?.kind === 'replaced'}
  <Dialog title={tx('Your library file was changed outside Tiffin')} onclose={() => (notice = null)}>
    <p class="msg">{tx('Another program changed or damaged the library file, so it couldn’t be read. It was kept as {nameOf} in {folderOf}, and the library you have open was saved in its place. Nothing shown here was lost.', { nameOf: nameOf(notice.kept), folderOf: folderOf(notice.kept) })}</p>
    {#snippet actions()}
      <button class="btn primary" onclick={() => (notice = null)}>{tx('OK')}</button>
    {/snippet}
  </Dialog>
{:else if notice?.kind === 'recovered'}
  <Dialog title={tx('Recovered from the backup copy')} onclose={() => (notice = null)}>
    {#if notice.kept}
      <p class="msg">{tx('The main library file was damaged. It was kept as {nameOf} in {folderOf}, and your library was opened from its backup copy. The most recent changes may be missing.', { nameOf: nameOf(notice.kept), folderOf: folderOf(notice.kept) })}</p>
    {:else}
      <p class="msg">{tx('The library file was missing, so Tiffin restored its backup copy. The most recent changes may be missing.')}</p>
    {/if}
    {#snippet actions()}
      <button class="btn primary" onclick={() => (notice = null)}>{tx('OK')}</button>
    {/snippet}
  </Dialog>
{:else if notice?.kind === 'damaged'}
  <!-- blocking: Esc, the backdrop and the back key leave it open, because nothing may be saved until a choice is made (so no X either) -->
  <Dialog title={tx('Your library file couldn’t be read')} closable={false} onclose={() => {}}>
    {#if notice.kept}
      <p class="msg">{tx('Your damaged library file was kept as {nameOf} in {folderOf}. Nothing is saved until you choose how to continue.', { nameOf: nameOf(notice.kept), folderOf: folderOf(notice.kept) })}</p>
    {:else}
      <p class="msg">{tx('Tiffin couldn’t make a safety copy of {file} yet, so the file is left exactly as it is. Each choice below tries the copy again first. Nothing is saved until you choose how to continue.', { file: notice.file })}</p>
    {/if}
    <div class="choices">
      {#if savedVersions.length}
        {@const v = savedVersions[0]}
        <button class="btn" aria-disabled={recovering} onclick={() => recover(() => api.rollback(v.path))}>{tx('Restore the Newest Saved Version ({when})', { when: v.when })}</button>
      {/if}
      {#if savedBackups.length}
        {@const b = savedBackups[0]}
        <button class="btn" aria-disabled={recovering} onclick={() => recover(() => api.restoreBackup(b.path))}>{tx('Restore the Newest Backup ({when})', { when: b.when })}</button>
      {/if}
      <button class="btn" aria-disabled={recovering} onclick={() => !recovering && backupPicker?.click()}>{tx('Choose a Backup File…')}</button>
      <input bind:this={backupPicker} type="file" accept=".recipebox" hidden onchange={chooseBackupFile} />
      <button class="btn" aria-disabled={recovering} onclick={() => recover(() => api.startEmpty())}>{tx('Start an Empty Library')}</button>
    </div>
    <p class="fine" role="status">{recovering ? tx('Restoring your library…') : ''}</p>
    {#snippet actions()}{/snippet}
  </Dialog>
{/if}

{#if toast}
  <div class="toast" class:ok={toastOk} role={toastOk ? 'status' : 'alert'} transition:fly={{ y: 16, duration: 220 }}>
    <Icon name={toastOk ? 'check' : 'warn'} size={17} />
    <span>{toast}</span>
    {#if toastAction}
      {@const a = toastAction}
      <button class="act" onclick={() => { toast = ''; a.run(); }}>{a.label}</button>
    {/if}
    <button aria-label={tx('Dismiss')} onclick={() => (toast = '')}><Icon name="close" size={14} /></button>
  </div>
{/if}

<style>
  .msg { margin: 0; color: var(--ink); overflow-wrap: anywhere; } /* file paths have no spaces to break at */
  .choices .btn[aria-disabled='true'] { opacity: 0.5; transform: none; pointer-events: none; }
  .choices { display: flex; flex-direction: column; gap: 8px; }
  .choices .btn { justify-content: flex-start; width: 100%; height: auto; min-height: 34px; padding-block: 7px; text-align: start; }
  .app { display: flex; height: 100%; }
  .scrim { display: none; }
  /* phone: tabs along the bottom, the sidebar is a drawer (see Sidebar.svelte) */
  @media (max-width: 720px) {
    .app { flex-direction: column; height: 100dvh; }
    main { scrollbar-gutter: auto; }
    .toolbar { padding: calc(8px + env(safe-area-inset-top)) max(16px, env(safe-area-inset-right)) 8px max(16px, env(safe-area-inset-left)); min-height: 56px; gap: 10px; }
    .toast { bottom: calc(72px + env(safe-area-inset-bottom)); }
    .toolbar { row-gap: 4px; }
    .toolbar .tools { flex-basis: 100%; justify-content: flex-start; }
    .scrim { display: block; position: fixed; inset: 0; z-index: 25; background: rgba(20, 14, 8, 0.45); }
  }
  main { flex: 1; min-width: 0; overflow-y: auto; position: relative; scrollbar-gutter: stable; background: var(--page); }

  /* the toolbar is a material: content scrolls under it, blurred */
  .toolbar {
    position: sticky;
    top: 0;
    z-index: 5;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 16px;
    container: toolbar / inline-size;
    min-height: 64px;
    padding: 8px 32px;
    background: var(--toolbar);
    backdrop-filter: blur(20px) saturate(170%);
    border-bottom: 1px solid transparent;
    transition: border-color 200ms ease-out;
  }
  .toolbar.scrolled { border-bottom-color: var(--rule); }
  /* the title is never squeezed: when the tools can't sit beside it they drop to their own line and fill it */
  .heading { display: flex; flex-wrap: wrap; align-items: baseline; column-gap: 12px; min-width: 0; flex: 999 0 auto; max-width: 100%; }
  h1 {
    margin: 0;
    font-family: var(--font-display);
    font-size: 1.5rem;
    font-weight: var(--w-bold);
    letter-spacing: -0.018em;
    text-wrap: balance; /* wraps only when the name is wider than its own row (a phone at a large text size) */
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .count { font-size: 1rem; color: var(--ink-3); white-space: nowrap; }
  .tools { display: flex; align-items: center; flex-wrap: wrap; row-gap: 8px; column-gap: 10px; justify-content: flex-end; min-width: 0; flex: 1 0 auto; max-width: 100%; }
  .sortfull { display: contents; }
  .sortmenu { position: relative; display: none; place-items: center; width: 34px; min-height: 30px; border-radius: 9px; color: var(--ink-2); background: var(--well); box-shadow: inset 0 0 0 1px var(--rule-strong); }
  .sortmenu:hover { color: var(--ink); }
  .sortmenu:active { transform: scale(0.94); }
  /* looks like the toggle beside it, takes a finger like any icon button: 44px tall to the touch */
  @media (pointer: coarse) { .sortmenu::after { content: ''; position: absolute; inset: -7px 0; } }
  /* the four sort choices fit beside the longest view name from about here, in every language; narrower, they fold into one button */
  @container toolbar (max-width: 53rem) {
    .sortfull { display: none; }
    .sortmenu { display: grid; }
  }

  .search {
    display: flex;
    align-items: center;
    gap: 6px;
    min-height: 30px;
    padding: 0 10px;
    border-radius: 9px;
    background: var(--well);
    box-shadow: inset 0 0 0 1px var(--rule);
    color: var(--ink-2);
    transition: box-shadow 150ms ease-out, background-color 150ms ease-out;
  }
  .search:focus-within { background: var(--card); box-shadow: 0 0 0 3px var(--focus), inset 0 0 0 1px var(--accent); }
  .search { flex: 1 1 140px; min-width: 140px; width: auto; }
  input {
    flex: 1;
    min-width: 0;
    border: 0;
    outline: none;
    background: none;
    color: var(--ink);
    font: inherit;
    font-size: 0.84375rem;
    caret-color: var(--accent);
  }
  input::placeholder { color: var(--ink-3); }
  .clear { display: grid; place-items: center; width: 18px; height: 18px; border-radius: 50%; background: var(--ink-3); color: var(--page); }
  .clear :global(svg) { stroke-width: 2.4; }

  .back {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    min-height: 32px;
    padding-block: 0 0; padding-inline: 6px 12px;
    margin-inline-start: -8px;
    border-radius: 8px;
    color: var(--accent-text);
    font-weight: var(--w-semi);
    transition: background-color 120ms ease-out;
  }
  .back:hover { background: var(--accent-wash); }
  .back:active { transform: scale(0.97); }

  .content { padding: 12px 32px 48px; }
  .empty { padding: 80px 0; text-align: center; color: var(--ink-2); }
  .empty h2 { margin: 0 0 6px; font-family: var(--font-display); font-size: 1.25rem; color: var(--ink); }
  .empty p { margin: 0; }

  @keyframes rise { from { opacity: 0; transform: translateY(10px); } }

  .toast {
    position: fixed;
    left: 50%;
    bottom: 24px;
    translate: -50% 0;
    z-index: 20;
    display: flex;
    align-items: center;
    gap: 10px;
    max-width: min(560px, calc(100vw - 32px));
    padding-block: 10px 10px; padding-inline: 14px 10px;
    border-radius: 12px;
    background: #2b2622;
    color: #f4efe9;
    font-size: 0.84375rem;
    box-shadow: var(--shadow-float);
  }
  .toast :global(svg) { flex: none; color: #f0b44c; }
  .toast.ok :global(svg) { color: var(--toast-ok); }
  .toast .act { width: auto; padding: 0 10px; font-weight: var(--w-semi); color: var(--toast-act); }
  .empty-trash {
    min-height: 30px;
    padding: 0 12px;
    border-radius: 9px;
    font-size: 0.8125rem;
    font-weight: var(--w-semi);
    color: var(--heart);
    background: color-mix(in srgb, var(--heart) 10%, transparent);
  }
  .empty-trash:hover { background: color-mix(in srgb, var(--heart) 18%, transparent); }
  .new {
    display: grid;
    place-items: center;
    width: 32px;
    height: 30px;
    border-radius: 9px;
    color: var(--accent-text);
    transition: background-color 120ms ease-out, transform 100ms ease-out;
  }
  .new:hover { background: var(--accent-wash); }
  .new:active { transform: scale(0.94); }
  .toast button { display: grid; place-items: center; width: 24px; height: 24px; border-radius: 6px; color: #c9c1b8; }
  .toast button:hover { background: rgba(255, 255, 255, 0.1); }
</style>
