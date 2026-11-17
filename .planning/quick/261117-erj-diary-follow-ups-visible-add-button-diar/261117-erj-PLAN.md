---
phase: quick-261117-erj
plan: 01
type: execute
wave: 1
depends_on: []
files_modified:
  - app/src/tracker/diary.rs
  - desktop/src-tauri/src/diary.rs
  - desktop/src-tauri/src/meals.rs
  - desktop/src/lib/api.ts
  - desktop/src/lib/FoodSearch.svelte
  - desktop/src/lib/FoodDetail.svelte
  - desktop/src/lib/AddFoodDialog.svelte
  - desktop/src/lib/MealsPage.svelte
  - desktop/src/lib/Sidebar.svelte
autonomous: true
requirements: [DIARY-02, FOOD-03, DIARY-10]

estimate:
  tokens: 80000
  raw_tokens: 80000
  tasks: 3
  confidence: low

must_haves:
  truths:
    - "Before anything is typed, the Add Food dialog lists Planned first: the recipes planned in the Meals planner for the diary day being viewed, with the meal being added to first and then the rest of that day's plan in meal order. Recent and Frequent follow."
    - "A planned recipe that the diary already shows as eaten that day is not listed under Planned, and a Planned row is never repeated under Recent or Frequent."
    - "On the Meals calendar, a planned meal shows a check (with screen-reader text) when that day's diary has a live entry logged from its recipe. Each diary entry confirms one planned meal, same meal slot first."
    - "In the Add Food dialog, Add to {Meal} is the primary button at the right of the pinned footer and can be seen without scrolling at 720x520. Done Adding is a plain secondary button beside it. With no food open, Add is aria-disabled and does nothing. Enter in the Amount box still adds."
    - "Diary is the first sidebar item, Recipes second, and the rest keep their order."
    - "Nothing is stored in a new way: no new field and no format change. Reading suggestions and the calendar never writes library.json or a journal month."
  artifacts:
    - path: app/src/tracker/diary.rs
      provides: "eaten() planned-meal confirmation and planned_rows() Add Food suggestions, with unit tests"
      contains: "pub fn planned_rows"
    - path: desktop/src-tauri/src/diary.rs
      provides: "DiaryFoods.planned; diary_foods takes day and slot"
      contains: "planned_rows"
    - path: desktop/src-tauri/src/meals.rs
      provides: "MealOut.eaten"
      contains: "diary::eaten"
    - path: desktop/src/lib/FoodSearch.svelte
      provides: "Planned section before Recent; chosen() for the host's own Add button"
      contains: "export function chosen"
    - path: desktop/src/lib/AddFoodDialog.svelte
      provides: "Add to {label} as the footer primary"
    - path: desktop/src/lib/MealsPage.svelte
      provides: "eaten check on calendar chips"
      contains: "m.eaten"
    - path: desktop/src/lib/Sidebar.svelte
      provides: "Diary first in sections"
  key_links:
    - from: desktop/src-tauri/src/diary.rs
      to: app/src/tracker/diary.rs
      via: "foods_for calls diary::planned_rows under the AppState lock"
      pattern: "diary::planned_rows"
    - from: desktop/src-tauri/src/meals.rs
      to: app/src/tracker/diary.rs
      via: "meals command calls diary::eaten for the in-range meals"
      pattern: "diary::eaten"
    - from: desktop/src/lib/FoodSearch.svelte
      to: desktop/src/lib/api.ts
      via: "api.diaryFoods(text, today, day, slot)"
      pattern: "diaryFoods\\(text, today, day, slot\\)"
    - from: desktop/src/lib/AddFoodDialog.svelte
      to: desktop/src/lib/FoodSearch.svelte
      via: "footer Add button reads search.chosen()"
      pattern: "chosen\\(\\)"
---

<objective>
Diary follow-ups the owner asked for after the Phase 03 UAT, before Phase 4. There are four changes:
1. Add Food suggestions start with the day's meal plan. Planned comes first (the meal slot being added to first), then Recent, then Frequent. Recipes already eaten that day are left out.
2. The Meals calendar shows a check on planned meals that the diary confirms were eaten.
3. In the Add Food dialog, the Add to {Meal} button moves to the primary spot in the pinned footer, so it is always visible. Done Adding becomes the secondary button.
4. Diary becomes the first sidebar item, above Recipes.

Purpose: logging a planned meal should take one click, the add button should never be hidden below the fold, and the plan should show what was actually eaten.

How the "eaten" link works: a planned meal counts as eaten when the same day has a live diary entry whose frozen source is `FoodRef::Recipe(uid)` for the meal's recipe. Each entry confirms one meal, and an entry in the same slot is matched first. Nothing new is stored, so there is no format change and no migration (data-safety constraint).

Output: two crate functions with tests, shell wiring and tests, one api.ts change, and Svelte changes in five components.
</objective>

<execution_context>
@~/.claude/gsd-core/workflows/execute-plan.md
@~/.claude/gsd-core/templates/summary.md
</execution_context>

<context>
@.planning/STATE.md
@.claude/CLAUDE.md
@app/src/tracker/diary.rs
@desktop/src-tauri/src/diary.rs
@desktop/src-tauri/src/meals.rs
@desktop/src/lib/AddFoodDialog.svelte
@desktop/src/lib/FoodSearch.svelte
@desktop/src/lib/FoodDetail.svelte

<interfaces>
Live code at planning time (HEAD f5eb8f8). Use these as they are; do not explore further.

app/src/tracker/diary.rs:
- `pub fn day_number(day: &str) -> Result<i32, String>` turns `YYYY-MM-DD` into the number `Meal.day` counts in. Its inverse is `civil_from_days(n) -> (i32, u32, u32)` from crate::model. `shift()` shows the `{y:04}-{m:02}-{dd:02}` formatting.
- `pub fn planned(meals: &[Meal], day: i32, recipe: impl Fn(u64) -> Option<(String, Option<Nutrients>)>) -> Vec<PlannedMeal>` is the closure-lookup pattern to follow. It sorts by `(MealType::ALL position, id)`.
- `pub fn history(j: &mut Journal, today: &str, mine, online, recipes: &[RecipeFood]) -> Result<History, String>`. `History { recent: Vec<FoodRow>, frequent: Vec<FoodRow> }`.
- `fn resolve(..)` maps `FoodRef::Recipe(uid)` to `recipes.iter().find(|r| &r.uid == uid).map(foods::recipe_row)`.
- `Journal::month(&mut self, m: &str) -> Result<&JournalMonth, String>` is a read only (it marks nothing dirty). `month_mut` marks the month dirty and must NOT be used by the new code.
- `DiaryEntry { uid, day: String, slot: MealType, deleted_at: Option<u64>, source: FoodRef, .. }`.
- `pub struct NewEntry { name, source: FoodRef, grams: Option<f32>, amount: f32, unit: String, basis: Nutrients, per_100g: bool }`.
- `pub fn add(j, day: &str, slot, e: NewEntry, now: u64) -> Result<String, String>`.
- Test module: `tdir(name)`, `Journal::open(dir)`, `keys(&[FoodRow]) -> Vec<String>`. `delete(j, day, uid, now)` exists for the deleted-entry case.

app/src/foods/mod.rs: `pub struct RecipeFood { pub uid: String, pub name: String, pub per_serving: Option<Nutrients> }`. `pub(crate) fn recipe_row(&RecipeFood) -> FoodRow` gives key `recipe:<uid>`.
model: `Meal { id: u64, day: i32, kind: MealType, recipe_id: Option<u64>, name, .. }` (Default). `Library::recipe(id) -> Option<&Recipe>` (Recipe has `uid: String`).

desktop/src-tauri/src/diary.rs:
- `foods_for(shared, off, q, today) -> Result<DiaryFoods, String>` builds `recipes` (live recipes with a uid, from `crate::foods::recipe_foods`) and `history` inside one lock block, then `logged` from history, then `search_with`.
- `diary_foods(state, off, q: String, today: String)` is the Tauri command (already registered).
- Test helpers: `tdir`, `with_my_food`, `lib_bytes(&Path)`, `plan_today(&shared, today) -> (Recipe a, Recipe b)` plans a=Lunch id 101, b=Dinner id 102, and a name-only Snack id 103, in memory only. `log(&shared, &off, day, today, slot, key, amount, unit)` logs `recipe:<uid>` keys too.

desktop/src-tauri/src/meals.rs: `MealOut { #[serde(flatten)] meal: Meal, label, photo, seed }`. The `meals(state, from, to) -> Vec<MealOut>` command takes `state.lock().unwrap()` (not mut) and builds from `lib.meals` filtered by range.

desktop/src/lib/api.ts:
- line 74 `export type Meal = { id; day; kind; recipe_id; name; modified; label; photo; seed }`
- line 231 `export type DiaryFoods = { recent; frequent; rows; online_ready }`
- line 233 `export const diaryFoods = (q: string, today: string) => invoke<DiaryFoods>('diary_foods', { q, today });`
- `export type MealType = 'Breakfast' | 'Lunch' | 'Dinner' | 'Snack';`

Svelte:
- FoodSearch props are `{ us, onerror, onadd, actions, onenter, layout = 'page', today = '' }`. In the dialog layout it captures recent and frequent once per open (the `history` flag). `detail` is bound to FoodDetail and typed `{ focusAmount: () => void }`. `open: { key; name } | null` is $state.
- FoodDetail has `const chosen = $derived(...)`, which is the Info with the chosen amount and unit, or null while loading. It exports `focusAmount()` and `current()`, and renders the `actions` snippet below the nutrition section (the reason the Add button has to be scrolled to).
- AddFoodDialog's footer (Dialog `actions` snippet) holds Quick Add… (`.quick { margin-right: auto }`) and Done Adding.
- Primary-last footer convention: QuickAddDialog puts `btn` first and `btn primary` last.
- aria-disabled pattern: PlannedMealsDialog line 82 uses `aria-disabled={cond ? 'true' : undefined}` with a guard in the handler and the style `.btn[aria-disabled='true'] { opacity: 0.5; }`.
- Sidebar.svelte line 18: `const sections` has recipes first and diary fifth.
- MealsPage.svelte line 208: the `chip(m, big)` snippet is used by the month, week and day views. Icon `check` exists, Icon is aria-hidden, the global `.sr` class is in app.css line 209, and `--ok` is a colour token for both light and dark.
</interfaces>
</context>

<tasks>

<task type="tracer">
  <name>Task 1: End-to-end "planned meals lead the Add Food suggestions" (crate eaten + planned_rows, shell, api, dialog)</name>
  <files>app/src/tracker/diary.rs, desktop/src-tauri/src/diary.rs, desktop/src/lib/api.ts, desktop/src/lib/FoodSearch.svelte, desktop/src/lib/AddFoodDialog.svelte</files>
  <behavior>
    Crate test eaten_confirms_one_planned_meal_per_entry (day D = 2026-03-10, uid_of = id to "r{id}"):
    - Recipe 1 planned at Lunch (meal 1) and Dinner (meal 2), with one entry at Dinner on D: only meal 2 is eaten (same slot matched first).
    - Recipe 2 planned at Breakfast (meal 3), with an entry at Snack on D: meal 3 is eaten (any slot on the second pass).
    - Recipe 3 planned (meal 4), logged on 2026-03-11 only: not eaten.
    - Recipe 4 planned (meal 5), logged on D and then deleted: not eaten.
    - Meal 6 has no recipe: not eaten.
    - Recipe 5 planned on 2026-04-01 (meal 7), logged that day: eaten (the other month is read).
    - Sorted result is [2, 3, 7].
    Crate test planned_rows_lead_with_the_slot. Meals on D: Lunch r1 (id 1), Dinner r2 (id 2), Breakfast r3 (id 3, logged at Breakfast on D), Snack with no recipe (id 4), Dinner r2 again (id 5), Lunch r9 (id 6, not in recipes), and Lunch r1 on the next day (id 7). recipes = [r1, r2, r3].
    - slot Dinner gives keys [recipe:r2, recipe:r1].
    - slot Breakfast gives [recipe:r1, recipe:r2] (r3 is eaten, so skipped).
    - day "2026-02-30" gives Err.
    Shell test diary_foods_lead_with_the_days_plan (plan_today on 2026-03-10; recipe b logged on 2026-03-09):
    - foods_for("", "2026-03-10", "2026-03-10", Dinner).planned has keys [recipe:b, recipe:a], and recent does not contain recipe:b.
    - After recipe a is logged into Lunch on 2026-03-10, planned is [recipe:b].
    - For day 2026-05-01, planned is empty and no journal/2026-05.json exists.
    - library.json bytes are unchanged across the reads.
  </behavior>
  <action>
Write the crate tests first (they fail), then implement. Logic stays in the crate, per CLAUDE.md.

Crate (app/src/tracker/diary.rs, next to `planned`):

(a) `pub fn eaten(j: &mut Journal, meals: &[&Meal], uid_of: impl Fn(u64) -> Option<String>) -> Vec<u64>` returns the ids of the meals the diary confirms were eaten (order not significant). For each distinct `Meal.day`:
- Format the day number as `YYYY-MM-DD` with `civil_from_days`, using a small private helper with the same formatting as `shift`.
- Read the month with `j.month(&text[..7])`. Never call `month_mut`, so nothing is marked dirty. If the month returns Err (locked or newer), skip it; it confirms nothing.
- Pool that day's live entries (`deleted_at` is None and `e.day == text`) whose source is `FoodRef::Recipe(uid)`, as (uid, slot) pairs.
- Pair one-to-one over that day's meals in meal order (MealType::ALL position, then id), in two passes:
  1. Pair a meal with a pooled entry that has the same recipe uid and the same slot.
  2. Pair each meal still unpaired with any pooled entry that has the same uid.
- A paired entry leaves the pool.

The result: a recipe planned twice and logged once gets one check, and a dinner-planned recipe logged at lunch still counts. A meal with no recipe_id, or whose uid_of returns None, is never eaten. Put this rule in a `///` doc comment and say no stored link is needed.

(b) `pub fn planned_rows(j: &mut Journal, day: &str, slot: MealType, meals: &[Meal], recipes: &[RecipeFood], uid_of: impl Fn(u64) -> Option<String>) -> Result<Vec<FoodRow>, String>`:
- Call `day_number(day)?`. A bad date is Err, and nothing is read.
- Take the meals whose day equals it and drop the ids `eaten` returns (pass `&uid_of`).
- Order by (kind != slot, MealType::ALL position, id). The meal being added to comes first, then the rest of the day in meal order.
- Map recipe_id, then uid_of, then the RecipeFood with that uid, then `foods::recipe_row`. Skip anything that does not resolve: `recipes` holds only live recipes with a uid, so trashed and gone recipes drop out.
- Keep each key once.

(c) Add the two tests from <behavior> to the existing `mod tests`:
- Build recipe entries with `add(&mut j, day, slot, NewEntry { name, source: FoodRef::Recipe(uid), grams: None, amount: 1.0, unit: "serving".into(), basis: Nutrients::default(), per_100g: false }, at)`.
- Build meals with `Meal { id, day: day_number(..).unwrap(), kind, recipe_id, ..Default::default() }`.
- Build recipes with `RecipeFood { uid, name, per_serving: None }`.

Shell (desktop/src-tauri/src/diary.rs):
- `DiaryFoods` gets `planned: Vec<FoodRow>`.
- `foods_for` gets `day: &str, slot: MealType` after `today`. Inside the existing lock block, after `history`, call `diary::planned_rows(&mut st.journal, day, slot, &st.lib.meals, &recipes, |id| st.lib.recipe(id).map(|r| r.uid.clone()))?`. These are disjoint field borrows of `st`.
- After `logged` is built from history (so search ranking does not change), drop the planned keys from `history.recent` and `history.frequent` with `retain`, so no row is listed twice.
- The `diary_foods` command gets `day: String, slot: MealType` and passes them through. The command is already registered.
- Update both `foods_for` calls in `diary_foods_lists_history_and_ranked_rows` to pass day "2026-03-10" and slot `MealType::Snack`, and assert `planned` is empty there.
- Add `diary_foods_lead_with_the_days_plan` as described in <behavior>, using `plan_today`, `log` with `format!("recipe:{}", uid)` keys, and `lib_bytes`.

Frontend:
- api.ts: `DiaryFoods` gets `planned: FoodRow[]`. `diaryFoods` becomes `(q: string, today: string, day: string, slot: MealType)` and invokes `diary_foods` with `{ q, today, day, slot }`. Its doc comment says planned, recent and frequent are returned when q is empty.
- FoodSearch.svelte:
  - Add the optional props `day = ''` and `slot = 'Breakfast'`, typed `day?: string; slot?: MealType`, both dialog-layout only, documented like `today`. Import the MealType type.
  - Add `let planned: FoodRow[] = $state([])` and set it in the same once-per-open branch that sets recent and frequent. Keep that rule so rows never jump under the cursor. A planned recipe added during this visit stays listed until the dialog is reopened, which is deliberate.
  - Call `api.diaryFoods(text, today, day, slot)`.
  - In the results snippet's `dialog && !trimmed` branch, render a "Planned" section before Recent, with the same markup as Recent: an `h2 class="caps mine"` with the `.num` count, then a `ul class="rows"` of rowItem.
  - Leave the empty-history hint as it is.
  - Update the component's top comment to "planned, recent and frequent foods before typing".
- AddFoodDialog.svelte: pass `{day}` and `{slot}` to FoodSearch.
  </action>
  <verify>
    <automated>cargo test --manifest-path app/Cargo.toml --lib tracker::diary && cargo test --manifest-path app/Cargo.toml --lib tracker::diary 2>&1 | grep -cE "tracker::diary::tests::(eaten_confirms_one_planned_meal_per_entry|planned_rows_lead_with_the_slot) \.\.\. ok" && cargo test --manifest-path desktop/src-tauri/Cargo.toml --lib diary::tests:: && cargo test --manifest-path desktop/src-tauri/Cargo.toml --lib diary::tests:: 2>&1 | grep -cE "diary::tests::(diary_foods_lists_history_and_ranked_rows|diary_foods_lead_with_the_days_plan) \.\.\. ok" && npm --prefix desktop run check</automated>
    Gates: crate new-test count [HEAD=0 EXPECT==2]; shell test count [HEAD=1 EXPECT==2]; `grep -c "planned" desktop/src/lib/FoodSearch.svelte` [HEAD=0 EXPECT>=3].
  </verify>
  <done>Both crate tests and both shell tests pass, and the rest of the crate and shell diary tests still pass. `npm run check` is clean. When the Add Food dialog opens on a day with a meal plan, it lists Planned (slot first) above Recent and Frequent, with no duplicates and no eaten recipes.</done>
</task>

<task type="auto">
  <name>Task 2: Eaten check on Meals calendar chips</name>
  <files>desktop/src-tauri/src/meals.rs, desktop/src/lib/api.ts, desktop/src/lib/MealsPage.svelte</files>
  <action>
Reuse the crate's `eaten` from Task 1. Write no new matching rule.

- desktop/src-tauri/src/meals.rs:
  - Import `recipe_box::tracker::diary`, and add `eaten: bool` to `MealOut`.
  - In the `meals` command, take the lock as mutable (`let mut s = state.lock().unwrap(); let st = &mut *s;`) and collect the in-range meals once as `Vec<&Meal>`.
  - Call `diary::eaten(&mut st.journal, &range, |id| st.lib.recipe(id).map(|r| r.uid.clone()))` once, and set `eaten: ids.contains(&m.id)` while building each MealOut from `range`.
  - Keep the label, photo and seed logic and the sort as they are.
  - The return type stays `Vec<MealOut>` because eaten cannot fail. A trashed recipe still matches by uid, since its diary entry is real.
- desktop/src/lib/api.ts: add `eaten: boolean` to the `Meal` type.
- desktop/src/lib/MealsPage.svelte:
  - In the `chip` snippet, after the `.mname` span, when `m.eaten` render `<span class="eaten">` holding `<Icon name="check" size={13} />` and `<span class="sr">Eaten, logged in the diary</span>`. Icon is aria-hidden, so the sr text is what a screen reader announces.
  - When eaten, add " · eaten (in the diary)" to the button title after the name, before the Alt+arrow hint.
  - Add the style `.eaten { display: inline-flex; flex: none; color: var(--ok); }`. Use the token; do not hard-code a colour.
  - One snippet covers the month (small) chips and the week and day (big) chips.
  </action>
  <verify>
    <automated>cargo test --manifest-path desktop/src-tauri/Cargo.toml --lib && grep -c "diary::eaten" desktop/src-tauri/src/meals.rs && grep -c "m.eaten" desktop/src/lib/MealsPage.svelte && npm --prefix desktop run check</automated>
    Gates: `diary::eaten` in meals.rs [HEAD=0 EXPECT==1]; `m.eaten` in MealsPage.svelte [HEAD=0 EXPECT>=1].
    <human-check>Plan a recipe for today in Meals, use Log Today's Planned Meals in the Diary, then open Meals: that chip shows a green check in month, week and day views. A planned meal not yet logged has no check. Plan the same recipe for lunch and dinner and log it once at dinner: only dinner is checked.</human-check>
  </verify>
  <done>The shell compiles and its tests pass. Calendar chips show the check only for meals the diary confirms, and screen readers hear "Eaten, logged in the diary". Nothing is written to library.json or the journal.</done>
</task>

<task type="auto">
  <name>Task 3: Add to {Meal} as the footer primary, and Diary first in the sidebar</name>
  <files>desktop/src/lib/FoodDetail.svelte, desktop/src/lib/FoodSearch.svelte, desktop/src/lib/AddFoodDialog.svelte, desktop/src/lib/Sidebar.svelte</files>
  <action>
(a) Sidebar.svelte: move the diary tuple to the top of the `sections` array, so Diary is first and Recipes second. Change nothing else; the buttons, aria-current and tiles are unchanged, so keyboard and ARIA behaviour stay the same.

(b) FoodDetail.svelte: next to `current()`, add `export function food(): Info | null` returning `chosen`. Doc comment: the open food with the amount and unit now chosen, or null while loading, for a host that keeps its own Add button.

(c) FoodSearch.svelte: widen the `detail` binding's type to `{ focusAmount: () => void; food: () => Info | null }`. Add `export function chosen(): Info | null` that returns `detail?.food() ?? null` when a food is open and null otherwise, with a one-line doc comment.

(d) AddFoodDialog.svelte:
- Delete the `add` snippet and stop handing it to FoodSearch's actions prop, so the panel no longer holds an Add button.
- Keep `onenter={addFood}` so Enter in the Amount box still adds.
- Widen the `search` binding's type with `chosen: () => Info | null`.
- In the Dialog's actions snippet, keep this order:
  1. Quick Add… first, on the left (`.quick` margin-right auto).
  2. Done Adding as a plain `.btn` (secondary).
  3. A new last button, `type="button" class="btn primary"`, labelled `Add to {label}`, with `aria-disabled={search?.chosen() ? undefined : 'true'}`. Its onclick reads `search?.chosen()` and calls `addFood` only when that is non-null.
- Use aria-disabled, not disabled, so keyboard focus stays (the PlannedMealsDialog pattern). addFood's own busy guard stays.
- Svelte tracks the $state reads inside `chosen()`, so the disabled state follows the open food without extra wiring.
- Add `.btn[aria-disabled='true'] { opacity: 0.5; }` to the component's style.
- Update the top comment: the Add button is the footer's primary so it never scrolls away, and Done Adding is secondary.
- Do not touch Dialog.svelte. Its footer already stays pinned while the body scrolls, which is the existing 720x520 UAT criterion.
  </action>
  <verify>
    <automated>npm --prefix desktop run check && grep -A1 "const sections" desktop/src/lib/Sidebar.svelte | grep -c "'diary'" && grep -c "export function chosen" desktop/src/lib/FoodSearch.svelte && grep -c "export function food" desktop/src/lib/FoodDetail.svelte && ! grep -q "actions={add}" desktop/src/lib/AddFoodDialog.svelte</automated>
    Gates: Diary right after `const sections` [HEAD=0 EXPECT==1]; `export function chosen` [HEAD=0 EXPECT==1]; `export function food` [HEAD=0 EXPECT==1]; panel Add snippet handed to FoodSearch [HEAD=1 EXPECT==0].
    <human-check>Resize the window to 720x520 and open Diary, then Add Food to Breakfast. Add to Breakfast is the rightmost button in the footer, visible without scrolling, with Done Adding to its left. Before a food is picked it looks dimmed and clicking it does nothing. Pick a food, change the amount and press it: the food is added, the "Added … to Breakfast" status shows, and the search clears. Enter in the Amount box also adds. The sidebar shows Diary first and Recipes second, and Tab and Enter navigation still works.</human-check>
  </verify>
  <done>`npm run check` is clean and every grep gate holds. The add action is the visible footer primary in both the split and stacked layouts, Done Adding is secondary, and Diary heads the sidebar.</done>
</task>

</tasks>

<threat_model>
## Trust Boundaries

| Boundary | Description |
|----------|-------------|
| webview to Tauri command | `diary_foods` now takes `day` and `slot`, and `meals` reads the journal. Both carry values from the app's own UI. |
| journal files on disk | The new code reads month files that may be locked (newer format) or absent. |

## STRIDE Threat Register

| Threat ID | Category | Component | Severity | Disposition | Mitigation Plan |
|-----------|----------|-----------|----------|-------------|-----------------|
| T-erj-01 | Tampering | diary_foods `day`/`slot` args | low | mitigate | `planned_rows` calls `day_number`, which uses Day::parse, so a bad date is Err before any month is read. `slot` is the MealType enum, so serde refuses any other value. Covered by the Err case in planned_rows_lead_with_the_slot. |
| T-erj-02 | Tampering | eaten / planned_rows journal access (data safety) | medium | mitigate | The new code calls only `Journal::month`, never `month_mut`, so no month is marked dirty or rewritten. No new stored field and no format change. diary_foods_lead_with_the_days_plan asserts that library.json bytes are unchanged and that no journal/2026-05.json is created by a read. |
| T-erj-03 | Denial of service | `meals(from, to)` month reads | low | accept | The range comes from the app's own calendar grid (at most 6 weeks, 2-3 months). Journal caches months, and a month that will not open is skipped, not fatal. |
| T-erj-04 | Information disclosure | new reads | low | accept | Everything stays local. Nothing new reaches the network or leaves the data folder. |
| T-erj-SC | Tampering | npm/pip/cargo installs | low | accept | This plan installs no packages, so the package-legitimacy gate is not triggered. |
</threat_model>

<verification>
- Full suites: `cargo test --manifest-path app/Cargo.toml --all-targets && cargo test --manifest-path desktop/src-tauri/Cargo.toml --all-targets && npm --prefix desktop run check`
- Data safety: no change to `LIBRARY_FORMAT`, `JOURNAL_FORMAT` or any serde struct that is stored (`Meal`, `DiaryEntry`, `JournalMonth`). `git diff --stat` shows no change in app/src/model.rs or app/src/tracker/journal.rs.
- End-of-phase human checks (human_verify_mode end-of-phase): the `<human-check>` items in Task 2 and Task 3.
- After execution, the owner's global instruction asks for a UI review at the end of frontend work. Run `web-design-guidelines` and `/impeccable audit` on desktop/src/lib/AddFoodDialog.svelte, desktop/src/lib/FoodSearch.svelte, desktop/src/lib/MealsPage.svelte and desktop/src/lib/Sidebar.svelte, then merge the findings into one ranked list.
</verification>

<success_criteria>
- Opening Add Food lists Planned first: the slot-matching recipes, then the rest of that day's plan, with eaten ones left out and no duplicates in Recent or Frequent.
- Meals calendar chips show the eaten check for diary-confirmed meals. One entry confirms one meal, same slot first.
- Add to {Meal} is the pinned footer primary at 720x520, and Done Adding is secondary.
- Diary is the first sidebar item.
- All Rust tests and `npm run check` pass. No stored format changed.
</success_criteria>

<output>
Create `.planning/quick/261117-erj-diary-follow-ups-visible-add-button-diar/261117-erj-SUMMARY.md` when done
</output>
