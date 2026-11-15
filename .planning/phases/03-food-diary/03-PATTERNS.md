# Phase 3: Food Diary - Pattern Map

**Mapped:** 2026-11-15
**Files analyzed:** 22 (9 new, 13 modified)
**Analogs found:** 22 / 22 (all analog paths are git-tracked source; none are capability mirrors)

## Facts the planner must not miss (code differs from ARCHITECTURE.md)

- `DiaryEntry.day` is a `String` (`YYYY-MM-DD`, validated by `Day::parse`), not `i32` (`app/src/tracker/journal.rs:41`). `Meal.day` is `i32` days since 1970 (`app/src/model.rs:409`). D-10 needs `model::civil_from_days` to turn a planned meal's day into a diary day string (`day.rs` already imports `civil_from_days, days_from_civil` from `model`).
- `MealType` has `Snack` (singular) in Rust and TS (`model.rs:390`, `api.ts:70`). The UI heading says "Snacks"; keep the enum, map the label in the view struct.
- `Nutrients` has no `net_carbs`. Compute it on read in `diary.rs` (D-16), never store it.
- `mutate_journal` exists and has `#[cfg_attr(not(test), allow(dead_code))] // first caller: the diary commands in Phase 3` (`desktop/src-tauri/src/lib.rs:383`). Remove that attribute when `diary.rs` calls it.
- `AppState.undo` is the library's grocery/pantry undo (`lib.rs:23`). The journal undo (D-12) is a new field on `AppState`, built where `AppState { lib, store, undo: None, journal }` is constructed (`lib.rs:637`) and in any test constructing it.
- `foods::search(q, &mine, &online)` and `foods::detail(key, ...)` know only `db:`, `my:`, `off:` keys (`app/src/foods/mod.rs:194, 362-381`). Recipes and recents (D-05) need a new key kind (for example `recipe:<uid>`) or a diary-side wrapper. `FoodRef::MyFood(String)` holds a name today (`journal.rs:24`); My Food rows use `my:<id>`. Planner decides uid vs name (CONTEXT discretion).

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match |
|-------------------|------|-----------|----------------|-------|
| `app/src/tracker/diary.rs` (new) | service (pure logic + totals) | CRUD + transform | `app/src/foods/mod.rs` (pure fns, view structs) + `app/src/tracker/day.rs` (tests style) | role-match |
| `app/src/tracker/mod.rs` (mod) | config | n/a | itself (2 `pub mod` lines) | exact |
| `app/src/tracker/journal.rs` (mod, if helpers/uid needed) | model/store | file-I/O | itself | exact |
| `app/src/foods/mod.rs` (mod: recipe key, recents) | service | request-response | itself (`detail`, `amount`) | exact |
| `desktop/src-tauri/src/diary.rs` (new) | controller (Tauri commands) | CRUD, request-response | `desktop/src-tauri/src/meals.rs` (write cmds + undo) and `foods.rs` (read cmds) | role-match |
| `desktop/src-tauri/src/lib.rs` (mod: `mod diary`, handler list, `AppState` undo field) | config/state | request-response | itself (`mutate_journal`, `undoable_with`) | exact |
| `desktop/src/lib/api.ts` (mod) | utility (typed invoke wrappers) | request-response | itself, lines 70-78, 173-192 | exact |
| `desktop/src/lib/DiaryPage.svelte` (new) | component (page) | request-response, event-driven (keys) | `MealsPage.svelte` (day nav, Menu, undo) + `FoodsPage.svelte` (props shape) | role-match |
| `desktop/src/lib/AddFoodDialog.svelte` (new) | component (dialog) | request-response | `FoodsPage.svelte` (hosts `FoodSearch` with `actions` snippet) | exact |
| `desktop/src/lib/QuickAddDialog.svelte` (new) | component (dialog form) | request-response | `GroceryDialog.svelte` / `MealDialog.svelte` (small `Dialog` forms) | role-match |
| `desktop/src/lib/EditEntryDialog.svelte` (new) | component (dialog) | CRUD | `FoodDetail.svelte` (amount/unit) + `Segmented.svelte` + `MealDialog.svelte` | role-match |
| `desktop/src/lib/PlannedMealsDialog.svelte` (new) | component (dialog, checklist) | batch | `ApplyMenuDialog.svelte` | role-match |
| `desktop/src/App.svelte` (mod) | component (shell/router) | request-response | itself, lines 33, 461-462 | exact |
| `desktop/src/lib/Sidebar.svelte` (mod) | component | n/a | itself, line 22 | exact |
| `desktop/src/lib/FoodSearch.svelte` (mod: `layout` prop, recents) | component | request-response | itself | exact |
| `desktop/src/lib/FoodDetail.svelte` (mod: recipe/unknown lines, frozen-basis variant) | component | request-response | itself | exact |
| `desktop/src/lib/SourceTag.svelte` (mod: `Recipe`, `Quick Add`) | component | n/a | itself | exact |
| `desktop/src/lib/Dialog.svelte` (mod: `large`, flex sheet, `.btn` moved out) | component | n/a | itself | exact |
| `desktop/src/app.css` (mod: tokens, global `.btn`) | config (styles) | n/a | itself, lines 20-100 | exact |
| `DESIGN.md` (mod: add `--tile-diary`) | docs | n/a | itself | exact |
| Rust tests in `diary.rs` / `desktop/src-tauri/src/diary.rs` | test | n/a | `journal.rs:428-487`, `foods.rs:167-200` | exact |
| `app/src/selftest.rs` (optional) | test | n/a | itself | exact |

---

## Pattern Assignments

### `app/src/tracker/diary.rs` (new; service, CRUD + transform)

**Analogs:** `app/src/tracker/journal.rs` (types, journal API), `app/src/tracker/day.rs` (module doc, test helpers), `app/src/foods/mod.rs` (view structs with `Option<f32>` and `display` rounding).

**Module header and imports** (copy from `journal.rs:1-12`, `day.rs:1-6`):
```rust
//! The diary: logging, editing, copying and totals ... (one or two sentences, `//!` block)

use crate::model::{now_secs, MealType, Nutrients};
use crate::tracker::day::Day;
use crate::tracker::journal::{DiaryEntry, FoodRef, Journal};
use serde::Serialize;
```
Dependency rule (ARCHITECTURE.md line 39): `tracker` must not import `Library`. The Tauri layer passes in the My Food slice and a recipe's per-serving `Nutrients` (`health::per_serving`, `app/src/health.rs:24`).

**Journal access API to build on** (`journal.rs:218-228, 245`):
```rust
pub fn month(&mut self, m: &str) -> Result<&JournalMonth, String>      // read, locks only that month
pub fn month_mut(&mut self, m: &str) -> Result<&mut JournalMonth, String> // marks dirty; saved by save_dirty
pub fn save_dirty(&mut self) -> Result<(), String>                      // called by mutate_journal, not by you
```
Route a day to its file with `Day::parse(s)?` then `day.month()` (`day.rs:14, 33`). Validate the day string at the start of every public fn (`Day::parse` returns the user-readable error).

**Frozen entry shape** to fill at log time (`journal.rs:37-59`): `uid, day, slot, logged_at, modified, deleted_at, name, source, grams, amount, unit, basis, per_100g`. `basis` is per 100 g when `per_100g`, else for the whole `amount`. Build `basis` from `foods::amount(...)`/`FoodDetail.per100` (`foods/mod.rs:388-405`), and from `health::per_serving` for recipes (whole serving, `per_100g: false`). Quick add: `FoodRef::Custom`, `per_100g: false`, `grams: None`.

**Unknown-preserving totals** (`model.rs:208-230`): start a total from `Nutrients::ZERO` and fold with `Nutrients::plus`; unknown carries through (TRK-03). Soft-deleted entries (`deleted_at.is_some()`) are skipped on read. Do the D-16 net carbs as a separate computed value:
```rust
// carbs known -> carbs - fiber.unwrap_or(0); carbs unknown -> None
fn net_carbs(n: &Nutrients) -> Option<f32> { n.carbs_g.map(|c| c - n.fiber_g.unwrap_or(0.0)) }
```
Add a `// D-16:` comment so review does not flag it as a TRK-03 violation.

**View struct pattern** (copy shape from `foods/mod.rs:39-54` `FoodRow`, `300-305` `Amount`): `#[derive(Serialize)]`, `Option<f32>` for unknown, values already rounded through `foods::display` (`foods/mod.rs:57`, kcal whole, rest 1 decimal). `DayView` fields per UI-SPEC section "Carried into the data": `day`, `today`, `complete`, `totals`, `slots[4] { slot, label, totals, entries[] { uid, name, tag, amount_text, calories, protein, carbs, fat } }`, `previous_day_count`, `planned_count`. The crate formats `amount_text`; the UI does no maths.

**Error style** (`CLAUDE.md`, `journal.rs:205`): `Result<_, String>`, full-sentence messages, a shared `const` for repeated text (`const GONE`-style, e.g. `foods/mod.rs:278 BAD_AMOUNT`).

**New uid:** `Library::new_uid` is the `{secs}-{id}-{len}` scheme and ARCHITECTURE.md says not to use it for journal records (128-bit random). Check for an existing random-id helper in `storage.rs`/`journal.rs` before adding one; if none, add one small `new_uid()` here with a `shortcut:` comment if it is not truly random.

**Complete-day flag (D-14):** `JournalMonth` has no field for it (`journal.rs:64-69`). Adding one (for example `complete: Vec<String>` with `#[serde(default)]`) is additive but, per the `JOURNAL_FORMAT` doc (`journal.rs:14-17`), bump `JOURNAL_FORMAT` only if an older build would lose the data when it re-saves. An older build ignoring `complete` and re-saving would drop it, so this is a bump case. Flag this to the planner as a decision.

**Tests** (copy `journal.rs:428-487`): `tdir` helper, `Journal::open(tdir)`, push, `save_dirty()`, reopen and compare, `let _ = fs::remove_dir_all(&d)`. Cover: totals carry unknown, net carbs (fiber unknown counts 0, carbs unknown gives None), 23:30 local day files in the right month (`day.rs:62-75`), copy yields new uids and the same `basis`, copy never removes, soft delete then restore.

---

### `desktop/src-tauri/src/diary.rs` (new; Tauri commands)

**Analogs:** `desktop/src-tauri/src/meals.rs` (write commands, `Result<_, String>`, undo returning removed items), `foods.rs` (read commands, `Shared` first arg, tests).

**Imports and header** (`meals.rs:1-5`, `foods.rs:1-10`):
```rust
//! The Diary page commands: ... Rules live in `recipe_box::tracker::diary`.

use crate::{mutate_journal, Shared};
use recipe_box::model::{self, MealType};
use recipe_box::tracker::diary;
use serde::Serialize;
```

**Read command** (`meals.rs:17-37`, `foods.rs:119-123`): `state: tauri::State<Shared>` first, lock, build the view, return. A read of a journal month needs `&mut Journal` (`month(&mut self)`), so lock with `.lock().unwrap()` (project convention) and go through `st.journal`. Never hold the lock over a network call (ARCHITECTURE.md line 134).

**Write command** (use `mutate_journal`, never `mutate`; `lib.rs:380-390`):
```rust
#[tauri::command]
pub(crate) fn delete_entry(state: tauri::State<Shared>, day: String, uid: String) -> Result<DayView, String> {
    mutate_journal(&state, |st| {
        diary::delete(&mut st.journal, &day, &uid)?;
        diary::day_view(&mut st.journal, &st.lib, &day, &today)
    })
}
```
Every command takes the shell's local `day` (and `today`) as arguments; never `model::today()` (CONTEXT carried-forward, `day.rs:3`). Return the refreshed `DayView` so the page swaps state in one call.

**Recipe logging:** read the recipe from `st.lib.recipes` by `uid`, build per-serving `Nutrients` with `recipe_box::health::per_serving`, then write to `st.journal`, all inside one `mutate_journal` closure (ARCHITECTURE.md line 134). Planned meals: `Meal.recipe_id` is resolved to the recipe uid here, at log time (D-10); `lib.recipe(id)` is the lookup used in `meals.rs:26`.

**Undo (D-12):** model on `undoable_with` / `undo_groceries` (`grocery.rs:232-243, 361-371`): before a change, stash what is needed to reverse it in a new `AppState` field (for example `journal_undo: Option<JournalUndo>`), set it after success, and have `undo_diary` `.take().ok_or("Undo isn't available after another change.")?` it. Keep the exact refusal sentence. One level, a batch is one step (R-06). The undo restores by `uid` and flips `deleted_at`, so a deleted entry comes back as the same entry (D-15). Undo of a day other than the viewed one returns enough for the page to say "Put back on {date}".
```rust
// grocery.rs:361-371 shape to copy
#[tauri::command]
pub(crate) fn undo_diary(state: tauri::State<Shared>) -> Result<..., String> {
    mutate_journal(&state, |st| {
        let u = st.journal_undo.take().ok_or("Undo isn't available after another change.")?;
        ...
    })
}
```
Note `mutate` sets `st.undo = None` on any library change (`lib.rs:339`); journal undo is independent, so do not clear it there.

**Registration:** add `mod diary;` after `mod foods;` (`lib.rs:4-10`), and each command in `tauri::generate_handler![...]` (`lib.rs:739-815`) as `diary::name,` beside `meals::*`.

**Tests** (`foods.rs:167-200`): `tdir` helper, `crate::load_state(d.to_path_buf())` for state, `Mutex::new(...)`, then call the inner fns directly (not the `tauri::State` wrapper); assert `library.json` bytes are unchanged and the snapshot count is unchanged after a diary write (`foods.rs:194-195` pattern), which proves the "never saves the library" rule.

---

### `desktop/src-tauri/src/lib.rs` (modified)

Edits: `mod diary;` (`lib.rs:4-10` list), remove the `allow(dead_code)` on `mutate_journal` (`:383`), add the journal undo field to `AppState` (`:19-26`) and to its constructor (`:637`), append commands to `generate_handler!` (`:739-815`). Do not add feature code to `lib.rs` (ARCHITECTURE.md line 132). `Overview.today` still uses the UTC day (CONTEXT integration points); fix only if touched.

---

### `desktop/src/lib/api.ts` (modified)

**Pattern** (`api.ts:70-78`, `173-192`): one-liner wrappers, snake_case command names, camelCase argument keys, types mirrored by hand with `type` aliases.
```ts
export type MealType = 'Breakfast' | 'Lunch' | 'Dinner' | 'Snack';
export const removeMeals = (ids: number[], from: number | null = null, to: number | null = null) => invoke<Meal[]>('remove_meals', { ids, from, to });
export type FoodTag = 'My Food' | 'USDA' | 'Canada' | 'Open Food Facts';
export const foodDetail = (key: string, us: boolean) => invoke<FoodDetail>('food_detail', { key, us });
```
Changes: `Section` (`:45`) gains `'diary'`; `FoodTag` (`:174`) gains `'Recipe'` (and `'Quick Add'` for entry tags); add `DayView`, `DiaryEntryView`, wrappers `diaryDay(day, today)`, `addEntry`, `quickAdd`, `editEntry`, `deleteEntry`, `copyDay`, `copyMeal`, `logPlanned`, `setDayComplete`, `undoDiary`, and an entry-measure command (UI-SPEC last paragraph). Nutrients stay `number | null`.

---

### `desktop/src/lib/DiaryPage.svelte` (new; page)

**Analogs:** `FoodsPage.svelte` (props contract), `MealsPage.svelte` (day navigation, Menu, undo, `svelte:window` keys).

**Props shape** (`FoodsPage.svelte:8-14`):
```ts
let { units = $bindable('metric'), onchanged, onerror, onnote }: {
  units?: 'metric' | 'us';
  onchanged?: () => void;
  onerror: (m: string) => void;
  onnote: (m: string, action?: { label: string; run: () => void } | null) => void;
} = $props();
```
Diary takes `foodUnits` (not bindable needed), `onerror`, `onnote`, `onchanged`.

**Undo toast** (`MealsPage.svelte:101-110`): the exact call shape for D-12.
```ts
async function remove(ids: number[], from: number | null = null, to: number | null = null) {
  try {
    const gone = await api.removeMeals(ids, from, to);
    if (gone.length) onnote(`Removed ${gone[0].name}`, { label: 'Undo', run: () => act(api.restoreMeals(gone), 'Put back') });
  } catch (e) { onerror(String(e)); }
  await load();
}
```
Success word after undo is "Put back" (UI-SPEC section 7).

**Menu** (`MealsPage.svelte:7, 30, 179-186, 243, 367`): `import Menu, { type MenuItem } from './Menu.svelte'`; keep `let menu: { x: number; y: number; items: MenuItem[] } | null = $state(null)`; items `{ label, icon, run }` (add `disabled` for Copy Yesterday with no entries); render `{#if menu}<Menu x={menu.x} y={menu.y} items={menu.items} onclose={() => (menu = null)} />{/if}`. More button: `<button class="icon" aria-label="More diary actions" aria-haspopup="menu" onclick={moreMenu}><Icon name="more" size={18} /></button>` (`:243`).

**Keys** (`MealsPage.svelte:206`): `<svelte:window onkeydown={keys} />`. Ignore the key when a `<dialog>[open]` exists or focus is in input/select/textarea (UI-SPEC section 2). Alt+Left/Right and Ctrl+Z only.

**Out-of-order guard** (`FoodSearch.svelte:40-53`, `FoodDetail.svelte:37-56`): `const mine = ++seq; ... if (mine === seq) ...` for every day load. `try { await api.* } catch (e) { onerror(String(e)); }` on every call.

**Date text:** `new Date(y, m - 1, d)` from the day key parts, never `Date.parse`. Local day sent to commands comes from local date parts, never `toISOString()`.

**Totals dash** (`FoodSearch.svelte:164`): copy the snippet for an unknown figure.
```svelte
{#snippet val(x: number | null)}{#if x == null}<span aria-hidden="true">–</span><span class="sr">not reported</span>{:else}{x}{/if}{/snippet}
```
For totals use the longer hidden text "not reported for some foods" plus a `title` (UI-SPEC typography rules).

**Styles:** `container-type: inline-size` on `.diary`, one `@container (min-width: 640px)`; only the spacing scale from UI-SPEC (no 5, 6, 10, 12, 14px). Use `var(--card)`, `var(--shadow-card)`, `var(--toolbar)`, `var(--tile-diary)`, never literal colours.

---

### `desktop/src/lib/AddFoodDialog.svelte` (new)

**Analog:** `FoodsPage.svelte` lines 67-end (hosts `FoodSearch` and fills the `actions` snippet).

**Core pattern:** `FoodSearch` already exposes `actions?: Snippet<[Info]>` and `onadd`, `refresh()` (`FoodSearch.svelte:12, 55`). Render it inside `<Dialog large title="Add Food to {meal}" onclose=...>` and pass one `actions` snippet with the primary `Add to {Meal}` button, shaped like:
```svelte
{#snippet actions(d: FoodDetail)}
  <button class="btn primary" onclick={() => add(d)}>Add to {meal}</button>
{/snippet}
```
`FoodDetail` owns amount/unit state internally; the dialog needs the chosen amount and unit back. Read `FoodDetail.svelte:70-end` before writing (not excerpted here): add a bindable or an `onadd(amount, unit)` hook rather than duplicating its measure logic. Enter in Amount adds (UI-SPEC section 4 keyboard loop).

**Dialog footer** (`Dialog.svelte:25`): the `actions` snippet is the footer. Quick Add left (`margin-right: auto`), Done Adding right. Inline write error uses `role="alert"` with `--warn-wash` (UI-SPEC section 10).

**Dialog closes keep focus:** native `<dialog>`; `Dialog.svelte:9-12` calls `showModal()` in `$effect` and `el.close()` on cleanup. Return focus to the opener button yourself on close.

---

### `desktop/src/lib/FoodSearch.svelte` (modified: `layout` prop, recents, no nested dialog)

Existing pieces to extend (do not rewrite): props at `:12`, `wideQuery` media-query at `:31-38` (this is the viewport breakpoint the review flagged; `layout='dialog'` replaces it with a container query and stacked mode), `search('')` on mount at `:65-68` (empty query lists My Foods; D-05 puts Recent then Frequent first), the `.empty`/`.minehead` empty-state block at `:209-230`, status line at `:192-200` (the add confirmation "Added {name} to {Meal}" reuses this slot). Keep `layout='page'` byte-for-byte behaviour. Placeholder and `aria-label` become "Search foods and recipes" in dialog layout (`:174-175`). Gate "Showing the best 50" on `trimmed` (`:159`).

---

### `desktop/src/lib/QuickAddDialog.svelte`, `EditEntryDialog.svelte`, `PlannedMealsDialog.svelte` (new)

**Analogs to read before writing:** `GroceryDialog.svelte` and `MealDialog.svelte` (small forms inside `Dialog`), `ApplyMenuDialog.svelte` (checklist plus batch result, called from `MealsPage.svelte:369` with `onclose`/`ondone(msg)`/`onerror`), `Segmented.svelte` (used as `<Segmented label="View" options={[...]} value={view} onchange={...}>` at `MealsPage.svelte:240`). They were not excerpted here; the executor reads them first.

**Dialog usage contract** (`Dialog.svelte:6`): `title`, `onclose`, `children`, `actions`, `wide`. Inputs, `.btn`, `.label`, `.check`, `.fine` come from the dialog's `.sheet :global` rules (`:51-93`). Props style: inline-typed `$props()`, optional callbacks `onsomething?:` called with `?.()` (CLAUDE.md).

**Failure handling:** `try { ... } catch (e) { onerror(String(e)); }` plus the inline `role="alert"` notice, because the toast sits behind a modal.

---

### `desktop/src/lib/Dialog.svelte` (modified)

**Current** (`Dialog.svelte:6, 42, 46-49`): props `wide = false`, `class:wide`, `dialog.wide { width: min(560px, ...) }`, `.sheet { display: flex; flex-direction: column; gap: 14px; ...}`, `.body { display: flex; ... }`.
Changes: add `large = false` + `class:large` + `dialog.large { width: min(760px, calc(100vw - 32px)); }`; make `.sheet` fill the dialog's own `max-height` with `.body { min-height: 0; overflow-y: auto }`; move the `.btn` family (`:52-73`) to `app.css` as global rules with `--on-accent` and `--btn-edge` instead of `#fff` and `rgba(0,0,0,0.15)` and weight 600; add `.btn.ghost`. Grep `\.btn` once afterwards (`ImportPage`, `RecipeEditor` have local `.btn`).

---

### `desktop/src/app.css` (modified)

Token blocks to extend, matching existing format (`app.css:45-51` tiles, `:40-42` state colours, dark overrides near `:85-100`):
```css
--tile-foods: #6a9a1f;
--tile-meals: #8e5bd9;
```
Add `--tile-diary: #0F9AB8` (same in dark), `--on-accent: #ffffff`, `--btn-edge: rgba(0, 0, 0, 0.15)`; set `color-scheme: light dark` on `:root` if absent (the date picker relies on it).

---

### `desktop/src/App.svelte`, `Sidebar.svelte` (modified)

**App.svelte** (`:21, 33, 461-462`): add `import DiaryPage from './lib/DiaryPage.svelte';` beside `FoodsPage`, and a branch:
```svelte
{:else if section === 'foods'}
  <FoodsPage bind:units={foodUnits} onchanged={refresh} onerror={fail} onnote={note} />
{:else if section === 'diary'}
  <DiaryPage units={foodUnits} onchanged={refresh} onerror={fail} onnote={note} />
```
`fail(msg, ok, action)` and `note(msg, action)` are at `:80-87`; the action toast already lasts 10 s (`:85`), so no new undo bar. `keys()` (`:368`) already returns early outside Recipes; confirm it before adding anything.
**Sidebar.svelte** (`:22`): insert `['diary', 'Diary', 'list'],` directly after `['foods', 'Foods', 'flame'],`.

---

## Shared Patterns

### Journal writes never touch the library
**Source:** `desktop/src-tauri/src/lib.rs:380-390` (`mutate_journal`)
**Apply to:** every diary write command.
```rust
pub(crate) fn mutate_journal<T>(state: &Shared, f: impl FnOnce(&mut AppState) -> Result<T, String>) -> Result<T, String> {
    let mut guard = state.lock().unwrap();
    let st = &mut *guard;
    let out = f(st)?;
    st.journal.save_dirty()?;
    Ok(out)
}
```
Anti-pattern from CLAUDE.md: do not lock `Shared` and write the store directly, and do not use `mutate` (it saves `library.json`).

### Local day from the shell
**Source:** `app/src/tracker/day.rs:14-26, 38-46`
**Apply to:** all diary fns and commands. Parse with `Day::parse`; file by `Day::month()`; never `model::today()`.

### Unknown stays unknown
**Source:** `app/src/model.rs:189-230` (`Nutrients::plus`, `scaled`, `ZERO`), `foods/mod.rs:57` (`display` rounding)
**Apply to:** totals, entry rows, recipe basis. Dash rendering: `FoodSearch.svelte:164`.

### Command error shape
**Source:** `meals.rs:47-58`: `Result<_, String>`, `.ok_or("That meal isn't in the plan any more.")?`, full sentences, shared constant for repeated text (`GONE`, `lib.rs:30`).

### Frontend call shape
**Source:** `FoodDetail.svelte:62-70`: sequence guard plus `try/catch` into `onerror(String(e))`. `localStorage` in `try/catch` (`App.svelte` `remember`).

### Test scaffolding
**Source:** `journal.rs:428-440` and `foods.rs:172-183`: `tdir(name)` under `std::env::temp_dir()` with the process id, `let _ = fs::remove_dir_all(&d)` first and last.

---

## No Analog Found

| File / feature | Role | Data Flow | Reason |
|----------------|------|-----------|--------|
| Journal undo state (`AppState.journal_undo`) | state | event-driven | Only the library's grocery/pantry undo exists (`grocery.rs:232-243`); copy its take/set shape but the stored payload is new (soft-delete flips, copied uids) |
| Recipe rows in food search / recents and frequents (`foods` + `diary`) | service | transform | `foods::search` has no recipe or history input today; extend with a new key kind and a recents list built from journal months (last 60 days, UI-SPEC R-10) |
| Sticky summary bar + container queries (`DiaryPage`) | component | n/a | No page uses `position: sticky` with container queries; `MealsPage.svelte` uses viewport media queries (the Phase 2 review flagged this). Follow UI-SPEC sections 2 and "Spacing Scale" |
| Native date picker (`showPicker()`) | component | event-driven | No `<input type="date">` in the app; UI-SPEC R-03 gives the recipe |
| Journal complete-day flag | model | file-I/O | `JournalMonth` has only `entries`; field plus a `JOURNAL_FORMAT` decision (see above) |

## Metadata

**Analog search scope:** `app/src/tracker/`, `app/src/foods/mod.rs`, `app/src/model.rs`, `app/src/health.rs`, `desktop/src-tauri/src/{lib,meals,foods,grocery}.rs`, `desktop/src/App.svelte`, `desktop/src/lib/{api.ts,Dialog,FoodSearch,FoodDetail,FoodsPage,MealsPage,Sidebar}.svelte|ts`, `desktop/src/app.css`
**Files scanned:** ~20 (files over 2000 lines not involved; `lib.rs` and `foods/mod.rs` read by targeted ranges)
**Not read (executor must, before writing):** `GroceryDialog.svelte`, `MealDialog.svelte`, `ApplyMenuDialog.svelte`, `Segmented.svelte`, `Menu.svelte`, `SourceTag.svelte`, `FoodDetail.svelte` lines 70-end, `app/src/foods/portions.rs`
**Tracked-source gate:** all paths above are under `app/` and `desktop/` (tracked); `app/src/tracker/*` confirmed by `git ls-files`.
**Pattern extraction date:** 2026-11-15
