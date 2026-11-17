# Phase 4: Targets, Exercise and Body - Pattern Map

**Mapped:** 2026-11-17
**Files analyzed:** 27 (13 new, 14 modified)
**Analogs found:** 26 / 27 (the SVG chart has no analog)

All analog paths are git-tracked source under `app/`, `desktop/src-tauri/src/` and `desktop/src/lib/` (no gitignored mirrors).

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match |
|---|---|---|---|---|
| `app/src/tracker/goals.rs` (new) | service (pure engine) | transform | `app/src/tracker/diary.rs` (`quick`, `day_view`) | role-match |
| `app/src/tracker/exercise.rs` (new) | service | CRUD (journal) | `app/src/tracker/diary.rs` (`add`, `copy`, `delete`, `undo`, `edit`) | exact |
| `app/src/tracker/body.rs` (new) | service | CRUD + transform | `app/src/tracker/diary.rs` | role-match |
| `app/data/mets.tsv` (new) | data | compiled-in table | `app/data/foods.tsv` via `app/src/nutrition.rs:151-160` | exact |
| `app/tools/build_mets.py` (new) | utility | batch | `app/tools/build_foods.py` | exact |
| `app/src/tracker/journal.rs` (mod) | model/storage | file-I/O | itself (`DiaryEntry`, `JournalMonth`, `Profile`, bundle fns) | exact |
| `app/src/tracker/diary.rs` (mod) | service | CRUD | itself (`day_view`, `copy`, `undo`) | exact |
| `app/src/tracker/mod.rs` (mod) | config | n/a | itself | exact |
| `desktop/src-tauri/src/goals.rs` (new) | controller (Tauri cmds) | request-response | `desktop/src-tauri/src/diary.rs` | exact |
| `desktop/src-tauri/src/exercise.rs` (new) | controller | request-response | `desktop/src-tauri/src/diary.rs` | exact |
| `desktop/src-tauri/src/body.rs` (new) | controller | request-response | `desktop/src-tauri/src/diary.rs` | exact |
| `desktop/src-tauri/src/diary.rs` (mod) | controller | request-response | itself (`view`) | exact |
| `desktop/src-tauri/src/lib.rs` (mod) | config | registry | itself (`mod diary;`, `invoke_handler` at ~790-899) | exact |
| `desktop/src/lib/api.ts` (mod) | client | request-response | itself (lines 204-235) | exact |
| `desktop/src/lib/TargetsPage.svelte` (new) | component (page) | request-response | `DiaryPage.svelte` (shell) + `timers.svelte.ts` (draft module) | role-match |
| `desktop/src/lib/targets.svelte.ts` (new) | store (runes) | state | `desktop/src/lib/timers.svelte.ts` | role-match |
| `desktop/src/lib/MacroEditor.svelte` (new) | component | request-response | `EditEntryDialog.svelte` + `Segmented.svelte` usage | partial |
| `desktop/src/lib/BodyPage.svelte` (new) | component (page) | request-response | `DiaryPage.svelte` | role-match |
| `desktop/src/lib/LineChart.svelte` (new) | component | transform | none | no analog |
| `desktop/src/lib/Meter.svelte` (new) | component | render | `desktop/src/lib/Stars.svelte` (props + aria) | partial |
| `desktop/src/lib/AddExerciseDialog.svelte` (new) | component (dialog) | request-response | `AddFoodDialog.svelte` | exact |
| `desktop/src/lib/EditExerciseDialog.svelte` (new) | component (dialog) | request-response | `EditEntryDialog.svelte` | exact |
| `desktop/src/lib/NewActivityDialog.svelte`, `TemplateDialog.svelte`, `LogWeightDialog.svelte`, measurement dialogs (new) | component (dialog) | request-response | `QuickAddDialog.svelte` / `EditEntryDialog.svelte` | role-match |
| `desktop/src/lib/DiaryPage.svelte` (mod) | component | request-response | itself | exact |
| `desktop/src/lib/Sidebar.svelte`, `App.svelte`, `SourceTag.svelte`, `Icon.svelte`, `app.css` (mod) | component/config | n/a | themselves | exact |
| `journal.rs` backup/restore tests (mod) | test | file-I/O | existing tests in `journal.rs` and `storage.rs` (~1180) | exact |
| `app/src/selftest.rs` (mod, optional) | test | n/a | itself | exact |

## Pattern Assignments

### `app/src/tracker/exercise.rs` and `body.rs` (service, journal CRUD)

**Analog:** `app/src/tracker/diary.rs`. Copy its shape function for function: validate day, `Day::parse`, mutate the month, return `(name, DiaryUndo)`, never touch the clock (`now` is a parameter).

**Imports and constants** (diary.rs:5-16):
```rust
use crate::tracker::day::Day;
use crate::tracker::journal::{DiaryEntry, DiaryUndo, Journal};
use serde::Serialize;
pub const BAD_AMOUNT: &str = "Enter an amount above 0.";
pub const NOT_THERE: &str = "That entry isn't in the diary any more.";
```
Reuse `diary::new_uid()` (diary.rs:19-30); do not write a second id generator.

**Add pattern** (diary.rs:89-98): day is checked before any month is touched.
```rust
pub fn add(j: &mut Journal, day: &str, slot: MealType, e: NewEntry, now: u64) -> Result<String, String> {
    put(j, &Day::parse(day)?, slot, e, now)
}
fn put(j: &mut Journal, d: &Day, slot: MealType, e: NewEntry, at: u64) -> Result<String, String> {
    let uid = new_uid();
    let entry = DiaryEntry { uid: uid.clone(), day: d.as_str().into(), /* ... */ logged_at: at, modified: at, deleted_at: None, /* ... */ };
    j.month_mut(d.month())?.entries.push(entry);
    Ok(uid)
}
```
For exercise push to `month_mut(..).exercise`, for body to `.body`.

**Finite-number validation** (diary.rs:45-48, 72-76): every exercise/body entry function must reject non-finite numbers (RESEARCH Pitfall 9, `Option<f64>` NaN round-trips as `None`).
```rust
if !amount.is_finite() || amount <= 0.0 { return Err(BAD_AMOUNT.into()); }
```

**Soft delete + undo** (diary.rs:253-260):
```rust
let d = Day::parse(day)?;
let e = live_entry(j, &d, uid)?;
let before = e.clone();
e.deleted_at = Some(now);
e.modified = now;
Ok((before.name.clone(), DiaryUndo { day: d.as_str().into(), before: vec![before], added: vec![] }))
```

**Undo restore** (diary.rs:263-275): extend this one function to restore `before_exercise`, `before_body` and drop `added_exercise`, `added_body` (RESEARCH Pattern 3). A restored entry gets a new `modified`.
```rust
for b in &u.before {
    let back = DiaryEntry { modified: now, ..b.clone() };
    match month.entries.iter_mut().find(|e| e.uid == back.uid) { Some(e) => *e = back, None => month.entries.push(back) }
}
month.entries.retain(|e| !u.added.contains(&e.uid));
```

**Edit pattern** (diary.rs:297-313): snapshot `before`, mutate frozen-basis fields only, `e.modified = now`. For exercise, recompute `est_kcal` from the FROZEN `basis` and `weight_kg` only while `kcal_override.is_none()`.

**Copy pattern** (diary.rs:113-126): extend `copy` to also copy live exercise rows of the source day with new uids and same frozen values:
```rust
let copies: Vec<DiaryEntry> = source.into_iter().map(|e| DiaryEntry { uid: new_uid(), day: t.as_str().into(), logged_at: now, modified: now, deleted_at: None, ..e }).collect();
j.month_mut(t.month())?.entries.extend(copies);
```

**Tests:** copy the `tdir` + `Journal::open` harness (diary.rs:527-532, 551-560):
```rust
fn tdir(name: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("rb-diary-{}-{}", name, std::process::id())); let _ = fs::remove_dir_all(&d); fs::create_dir_all(&d).unwrap(); d }
let mut j = Journal::open(d.clone());
```

---

### `app/src/tracker/goals.rs` (service, pure transform)

**Analog:** `diary.rs` for style only (`Result<T, String>`, full-sentence constants, `#[derive(Serialize)]` display-ready structs such as `Totals`/`DayView` at diary.rs:329-420). There is no existing pure engine, so use RESEARCH "Safety Rules" and "Code Examples" for the maths.

**Constants as shared sentences** (diary.rs:15-16, 84-86): put each safety sentence in a `pub const` or a function in the crate so any future UI shows the same text.

**Display-ready struct** (diary.rs:330-338, 406-420): `#[derive(Serialize, Clone, Debug, PartialEq)]`, `Option<f32>` for unknown (never 0). `DayView` gains a `budget` field built in the crate and filled by `day_view`.

**Dated lookup:** RESEARCH Pattern 1 `target_for_day` (string compare on `YYYY-MM-DD`); skip records that fail `Day::parse`, never fatal.

**Weekday:** `model::weekday` (0 = Sunday) and `model::days_from_civil` already exist (diary.rs:6, 422-428 `shift`). Do not write date code.

---

### `app/src/tracker/journal.rs` (modify: formats, records, profile accessor, undo, bundle)

**Format bump** (journal.rs:14-21): `JOURNAL_FORMAT` 2 to 3, `PROFILE_FORMAT` 1 to 2, once, in 04-01. Keep the doc-comment convention: add a "3: ..." line.
```rust
pub const JOURNAL_FORMAT: u32 = 2;
pub const PROFILE_FORMAT: u32 = 1;
```

**Record shape** (journal.rs:50-72): new `ExerciseEntry` and `BodyEntry` copy `#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Default)] #[serde(default)]` plus `uid / day / logged_at / modified / deleted_at` with `#[serde(skip_serializing_if = "Option::is_none")]`.

**JournalMonth lists** (journal.rs:83-100): add beside `entries`/`complete`, keeping `Default` in step:
```rust
#[serde(skip_serializing_if = "BTreeSet::is_empty")]
pub complete: BTreeSet<String>,
// add: #[serde(skip_serializing_if = "Vec::is_empty")] pub exercise: Vec<ExerciseEntry>, same for body
```

**Profile** (journal.rs:102-113): grow with `#[serde(default)]` fields (`targets: Vec<TargetSet>`, units, custom measures, custom activities); update `Default`.

**DiaryUndo** (journal.rs:74-81): add `before_exercise`, `added_exercise`, `before_body`, `added_body`; the struct already derives `Default`, so existing `DiaryUndo { day, before, added }` literals need `..Default::default()` (diary.rs:108, 125, 259, 312 all construct it).

**Profile accessor fix** (journal.rs:294-304): `profile_mut` must stamp `p.format = PROFILE_FORMAT` (as `month_mut` does at line 290), and add a read-only `profile()` beside `month()` (journal.rs:280-283) that does not set `profile_dirty`.
```rust
pub fn month(&mut self, m: &str) -> Result<&JournalMonth, String> { self.ensure_month(m)?; Ok(&self.months[m]) }
pub fn month_mut(&mut self, m: &str) -> Result<&mut JournalMonth, String> {
    self.ensure_month(m)?; self.dirty.insert(m.into());
    let month = self.months.get_mut(m).unwrap();
    month.format = JOURNAL_FORMAT; Ok(month)
}
```

**Backup/restore** (journal.rs:415-505): `bundle_from_disk`, `check_bundle`, `restore_bundle` serialise whole `JournalMonth` and `Profile` through serde, so new fields travel automatically. Work here is tests, not code. Copy existing test names/harness in `journal.rs` `#[cfg(test)]` (line 507+) and `storage.rs` `backup_round_trip_and_snapshots` (~1180). Update tests that pin `(PROFILE_FORMAT, JOURNAL_FORMAT) == (1, 2)` (RESEARCH Pitfall 1: `profile_keeps_its_own_format`, `format_1_month_loads_and_is_written_as_format_2`, `format_upgrade_is_copied_inside_the_snapshot_window`).

---

### `app/src/tracker/diary.rs` (modify: day_view, copy, previous_day_count)

**day_view** (diary.rs:430-448): build the budget from `j.profile().ok()` (so a locked profile leaves the diary working) and add exercise rows. `previous_day_count` (line 437) must count exercise too.
```rust
let previous_day_count = j.month(&prev[..7]).map_or(0, |m| m.entries.iter().filter(|e| e.deleted_at.is_none() && e.day == prev).count());
```
`DayView` (diary.rs:406-420) gains `exercise: ExerciseSection` and `budget: Option<Budget>`. Compute `remaining` from the rounded integers that print (Pitfall 5). Mirror each new field in `api.ts` `DayView` (line 209).

---

### `app/src/tracker/exercise.rs` MET table loader and `app/data/mets.tsv`

**Analog:** `app/src/nutrition.rs` lines 88, 151-160.
```rust
static DB: OnceLock<Db> = OnceLock::new();
fn db() -> &'static Db {
    DB.get_or_init(|| {
        let foods: Vec<DbFood> = include_str!("../data/foods.tsv").lines().filter_map(parse_row).collect();
```
Use `include_str!("../../data/mets.tsv")` from `app/src/tracker/` (path is relative to the source file), a `OnceLock<Vec<Met>>`, and a `parse_row` that returns `None` for `#` comment, blank or short rows (nutrition.rs:95 doc: "`None` for a comment, a blank line or a short row"). Search: a case-insensitive token `contains` over heading+description is enough (RESEARCH "Don't Hand-Roll").

### `app/tools/build_mets.py`

**Analog:** `app/tools/build_foods.py`: module docstring with sources, SHA-256, licence and `Usage:` line; run with `python -I`; assert counts. Add the asserts RESEARCH lists (row count, unique `id`, MET 1.0-23.0, ~20 spot checks, hand-fix list as data with PDF page comments).

---

### `desktop/src-tauri/src/goals.rs`, `exercise.rs`, `body.rs` (controllers)

**Analog:** `desktop/src-tauri/src/diary.rs`. Each command: a plain `pub(crate) fn` doing the work with `&Shared`, plus a thin `#[tauri::command]` wrapper taking `state: tauri::State<Shared>`.

**Imports and header** (diary.rs:1-9):
```rust
//! The Diary page commands: ... Every write goes through `mutate_journal` ...
use crate::{mutate_journal, AppState, Shared};
use recipe_box::model::{self, MealType};
use recipe_box::tracker::diary::{self, DayView};
use serde::{Deserialize, Serialize};
```

**Write command** (diary.rs:73-82, 134-141): `mutate_journal`, `take_undo()` for a single add or `set_undo(u)` for delete/edit/copy, answer with the whole re-built view.
```rust
mutate_journal(shared, |st| {
    st.journal.take_undo(); // a single add ends the pending undo (D-12)
    diary::add(&mut st.journal, day, slot, entry, model::now_secs())?;
    Ok(Logged { view: view(st, day, today)?, name })
})
```
```rust
mutate_journal(shared, |st| {
    let (name, u) = diary::delete(&mut st.journal, day, uid, model::now_secs())?;
    st.journal.set_undo(u);
    Ok(Changed { view: view(st, day, today)?, name })
})
```
Every exercise/body command takes `day` and `today` strings from the shell (TRK-02). `mutate_journal` (lib.rs:392-400) rolls back unsaved changes on any error, so never lock `Shared` and write directly.

**Read command** (diary.rs:57-59, 113-116): `shared.lock().unwrap()` then `view(&mut guard, day, today)`.

**Wire structs:** `#[derive(Serialize)] pub(crate) struct ...` named after the TS type (diary.rs:12-39).

**Reuse of `view()`** (diary.rs:48-55): extend so `diary::day_view` is the single place the budget and exercise rows are added; `undo_last` (diary.rs:144-150) stays the one undo command.

**Commands needing no journal write** (recalculate draft on Targets page, plausibility check): copy `quick_add_check` (diary.rs:128-132): `Result<_, String>`, reads and writes nothing.

**Registration** (lib.rs:5 `mod diary;`, lib.rs:790-899 `invoke_handler`): add `mod goals; mod exercise; mod body;` and list every command as `goals::name` beside `diary::undo_diary`. Command names `snake_case`.

---

### `desktop/src/lib/api.ts` (modify)

**Analog:** itself, lines 204-235. Hand-mirror each Rust view struct as a `type`, one-line `invoke` wrappers, args camelCase except as Tauri maps them (existing wrappers pass `{ day, today, slot, ... }`).
```ts
export type DayView = { day: string; prev: string; ...; planned_count: number };
export const diaryDay = (day: string, today: string) => invoke<DayView>('diary_day', { day, today });
export const reason = (e: unknown) => String(e).replace(/\.+$/, '');
export const localDay = (d = new Date()) => `${d.getFullYear()}-...`;
```
Line 45: `Section` gains `'targets' | 'body'`. Types stay `type`, not `interface`.

---

### `desktop/src/lib/AddExerciseDialog.svelte` (dialog, request-response)

**Analog:** `AddFoodDialog.svelte` (90 lines). Same props shape (`day, today, onclose, onlogged, onfailed, onerror`), `busy` guard, inline `failure` notice, `Dialog large`, `actions` snippet with a left-aligned secondary (`margin-right: auto`), `Done Adding`, and the primary with `aria-disabled`.

**Add and failure pattern** (AddFoodDialog.svelte:30-47):
```ts
async function addFood(d: Info) {
  if (busy) return;
  busy = true; failure = '';
  try {
    const r = await api.logFood(day, today, slot, d.key, d.amount, d.unit);
    onlogged(r.view, r.name);
    search?.clear();
    search?.confirm(`Added ${r.name} to ${label}`);
  } catch (e) {
    failure = `Couldn't save that change: ${api.reason(e)}. Your diary is unchanged, so try again.`;
    onfailed?.();
  } finally { busy = false; }
}
```

**Dialog shell and esc handling** (AddFoodDialog.svelte:50-66):
```svelte
<Dialog large title="Add Food to {label}" {onclose} oncancel={() => { if (!search?.escape()) onclose(); }}>
  ...
  {#if failure}<p class="notice" role="alert"><Icon name="warn" size={16} />{failure}</p>{/if}
  {#snippet actions()}
    <button type="button" class="btn quick" onclick={...}>Quick Add…</button>
    <button type="button" class="btn" onclick={onclose}>Done Adding</button>
    <button type="button" class="btn primary" aria-disabled={...? undefined : 'true'} onclick={...}>Add to {label}</button>
  {/snippet}
</Dialog>
```
Nested New Activity dialog: copy the `{#if quick}<QuickAddDialog ... />{/if}` pattern (lines 68-83). Search pane: model on `FoodSearch.svelte` (recents first, status line, two panes); exposing `clear/confirm/escape/chosen` via `bind:this` as at line 28.

**Style** (lines 85-90): `.notice` with `--warn-wash`/`--warn`, `.btn[aria-disabled='true'] { opacity: 0.5; }`.

### `desktop/src/lib/EditExerciseDialog.svelte`

**Analog:** `EditEntryDialog.svelte`. Copy props, `fail`, `save`/`remove` with `busy`, buttons `Delete Entry` (ghost, `margin-right: auto`, `--heart`), `Discard Edits`, `Save Changes`, and the frozen-values note (line 79: "Values are kept as they were when you logged this...").
```svelte
<Dialog title={entry.name} {onclose}>
  ...
  {#snippet actions()}
    <button type="button" class="btn ghost del" onclick={remove}>Delete Entry</button>
    <button type="button" class="btn" onclick={onclose}>Discard Edits</button>
    <button type="button" class="btn primary" onclick={save}>Save Changes</button>
  {/snippet}
</Dialog>
```
`.btn.ghost.del` style at EditEntryDialog.svelte:100-101.

### Log Weight, New Activity, Template, Log/Edit Measurement, Manage Measures dialogs

**Analog:** `QuickAddDialog.svelte` (small form dialog nested in Add Food: typed fields, inline failure) and `EditEntryDialog.svelte`. `Segmented` usage for unit pickers (EditEntryDialog.svelte:82-84):
```svelte
<Segmented label="Meal" options={meals} value={mealSlot} onchange={(v) => (mealSlot = v)}>
  {#snippet item(o)}{word(o)}{/snippet}
</Segmented>
```
`Segmented` props: `options, value, onchange, label, item, title?, status?`.

---

### `desktop/src/lib/TargetsPage.svelte` and `BodyPage.svelte` (pages)

**Analog:** `DiaryPage.svelte` (451 lines). Reuse:
- props `{ units?, onerror, onnote }` and `onnote(msg, { label: 'Undo', run })` for the 10 s undo toast.
- `seq` race guard, `show(v)`, `writeFailed`, `offer`, `undo` (DiaryPage.svelte:27-60):
```ts
const writeFailed = (e: unknown) => onerror(`Couldn't save that change: ${api.reason(e)}. Your diary is unchanged, so try again.`);
function offer(msg: string) { pending = { until: Date.now() + 10000 }; onnote(msg, { label: 'Undo', run: undo }); }
async function undo() {
  if (!pending || Date.now() > pending.until) return;
  pending = null;
  try { const r = await api.undoDiary(day, today); show(r.view); onnote(...); }
  catch (e) { onerror(`Couldn't undo that: ${api.reason(e)}. Your diary is unchanged.`); load(); }
}
```
- Local day: `const start = api.localDay();` (line 22). Page opens on today each time.
- Routing: `App.svelte:481` `{:else if section === 'diary'}<DiaryPage units={foodUnits} onerror={fail} onnote={note} />`; add `targets` and `body` branches above the `section !== 'recipes'` fallthrough.
- Sidebar: `Sidebar.svelte:18-27` tuple list `['diary','Diary','list']`; insert `['targets','Targets','target']`, `['body','Body','trend']` after Diary.

### `desktop/src/lib/targets.svelte.ts` (draft module)

**Analog:** `desktop/src/lib/timers.svelte.ts` (runes module with module-level `$state`). Follow its file-wide semicolon style and the comment style that explains why (it keeps state across page navigation).

### `desktop/src/lib/DiaryPage.svelte` (modify)

Summary bar cells, a fifth Exercise section, `Log Weight` header button, new prop `ongoto: (s: Section) => void`. Follow the existing runes and `onclick` attribute conventions, `.sr` labels, and the "every figure printed as the crate returned it" header comment (DiaryPage.svelte:12-13).

### `desktop/src/lib/SourceTag.svelte` (modify)

Widen `tag: FoodTag` to `FoodTag | string` (SourceTag.svelte:6); keep the globe rule for `Open Food Facts`.

### `Meter.svelte`

**Analog:** `Stars.svelte` (`let { ... }: { ... } = $props();`, inline-typed props, ARIA roles/labels via `role` + `aria-*`). Own scoped `<style>`, CSS variables only (`--well`, `--protein`, `--carbs`, `--fat`, `--warn`).

### `LineChart.svelte`

No analog (no chart exists). Use RESEARCH "Chart data contract" and UI-SPEC section 9. Only imports from `d3-scale`. Props are plain numbers/strings from the crate.

---

## Shared Patterns

### Journal write path
**Source:** `desktop/src-tauri/src/lib.rs:392-400` (`mutate_journal`) + `desktop/src-tauri/src/diary.rs:134-150`
**Apply to:** every command in `goals.rs`, `exercise.rs`, `body.rs` that changes data. Set `st.journal.set_undo(u)` for multi-step changes and `take_undo()` for single adds.

### Error handling
**Source:** `app/src/tracker/diary.rs:15-16, 45-48`
**Apply to:** all new crate functions. `Result<T, String>`, full-sentence messages as `pub const`, `is_finite()` guard on every f64 input. Frontend: every `await api.*` in `try/catch` with `api.reason(e)`; dialogs show the inline `.notice` (AddFoodDialog.svelte:41-43).

### Day handling (TRK-02)
**Source:** `app/src/tracker/day.rs`, `diary.rs:141` (`day_number`), `422-428` (`shift`)
**Apply to:** goals, exercise, body. Parse with `Day::parse`; use `month()` to pick the file; never read the clock inside the crate.

### Frozen values and unknown-is-not-zero
**Source:** `diary.rs:316-326` (`entry_nutrients`) and `Totals` (`Option<f32>`)
**Apply to:** exercise `est_kcal`, `weight_kg`, `remaining`. `None` renders as an en dash.

### Atomic data writes and format gate
**Source:** `journal.rs` `save_dirty`/`save_key`, `storage::write_atomic` (`restore_bundle`, journal.rs:484-491)
**Apply to:** nothing new to write; all persistence goes through `Journal`. Format bump covers snapshot-before-migration.

### Svelte conventions
**Source:** `EditEntryDialog.svelte`, `AddFoodDialog.svelte`
**Apply to:** all new components: runes (`$props`, `$state`, `$derived`), `onclick` attributes, typed props inline, `.btn`/`.btn.primary`/`.btn.ghost` from `Dialog.svelte`, 13px/14.5px type, CSS variables, `.sr` hidden labels.

## No Analog Found

| File | Role | Data Flow | Reason |
|------|------|-----------|--------|
| `desktop/src/lib/LineChart.svelte` | component | transform | No chart exists; use RESEARCH chart contract + `d3-scale` `scaleLinear` |
| Goal engine maths in `goals.rs` (BMR, floors, EWMA, regression, forecast) | service | transform | No pure numeric engine exists; use RESEARCH Safety Rules and Code Examples |
| `MacroEditor.svelte` mode-per-row editor | component | request-response | Only partial analogs (Segmented, form dialogs) |

## Metadata

**Analog search scope:** `app/src/tracker/`, `app/src/nutrition.rs`, `app/src/storage.rs` (backup refs), `app/tools/`, `desktop/src-tauri/src/`, `desktop/src/lib/`, `desktop/src/App.svelte`
**Files read:** journal.rs (partial), tracker/diary.rs (partial), desktop diary.rs, lib.rs (partial), AddFoodDialog, EditEntryDialog, Segmented (head), SourceTag, DiaryPage (head), api.ts (partial), Sidebar (partial), nutrition.rs (partial), build_foods.py (head)
**Pattern extraction date:** 2026-11-17
