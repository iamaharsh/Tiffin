# Phase 3: Food Diary - Context

**Gathered:** 2026-11-15
**Status:** Ready for planning

<domain>
## Phase Boundary

A daily food diary: a day split into Breakfast, Lunch, Dinner and Snacks. The user logs database foods, My Foods, quick-add calories and servings or grams of their own recipes, and sees per-meal and daily totals for calories, protein, carbs, fat, fiber and net carbs. Logged values are frozen, so later edits to a recipe, My Food or the food database never change past days (TRK-04). Speed features: recent and frequent foods before typing (FOOD-03), copy yesterday or one meal, log today's planned meals in one step, and mark a day complete.

Requirements: DIARY-01 to DIARY-10, FOOD-03, TRK-04. Not in this phase: calorie targets and "remaining" (Phase 4), exercise and body data (Phase 4), averages and reports that use complete days (Phase 5), barcode and label scanning.

Phase 2 is executed but its UAT (`02-UAT.md`, 12 checks) is still open. The owner chose to start Phase 3 first and verify Phase 2 later.

</domain>

<decisions>
## Implementation Decisions

### Carried forward (locked in Phase 2, ARCHITECTURE.md and STATE.md; do not re-open)
- Diary entries live in the journal month files (`tracker::journal`, `JournalMonth.entries`), never in `library.json`. Writes go through `mutate_journal` (desktop/src-tauri/src/lib.rs:384), which never saves the library.
- Each entry freezes its nutrition basis at log time (`DiaryEntry.basis: Nutrients`, plus grams, amount and unit); day and meal totals are computed on read, never stored.
- The shell sends the local calendar day to every diary command. The crate never uses `model::today()` for tracker data (TRK-02, `tracker::day::local_day`).
- An unknown nutrient shows "–" (aria-hidden dash plus visually hidden "not reported") and totals carry unknown through (`Nutrients::plus`). The one exception is net carbs (D-16).
- Units and amounts follow Phase 2 D-13 to D-15: the food's own serving first (else 100 g), only units that convert correctly, amounts to 1 decimal, kcal whole. The crate (`foods::amount`, `foods::portions`) does the maths; the UI does no nutrition maths.
- Recipes are referenced by `uid`, never by numeric id (ARCHITECTURE.md; `Meal.recipe_id` is the known cross-device mislink).

### Diary page and day navigation
- **D-01:** All four meals on one scrolling page, in order Breakfast, Lunch, Dinner, Snacks. Each section lists its entries and has an Add button.
- **D-02:** A day summary bar at the top (calories, protein, carbs, fat, fiber, net carbs) stays visible while scrolling. Each meal header shows that meal's subtotal. Phase 4 adds remaining calories to the same bar, so leave room for it.
- **D-03:** Previous and next arrows beside the date, a Today button shown when on another day, and clicking the date opens a calendar to jump to any day. Alt+Left and Alt+Right move a day. A new **Diary** sidebar entry (`Section` gains `'diary'`).

### Adding food
- **D-04:** Add opens a search dialog over the diary (the native `Dialog.svelte` pattern) that reuses the Foods page search and detail (amount, unit, live calories and macros). The add button names the meal ("Add to Lunch"). Esc closes it and the diary keeps its place.
- **D-05:** Before typing, the dialog shows recent foods first, then frequent foods, with My Foods and recipes mixed into both lists (FOOD-03). Typing switches to one ranked search over the database, My Foods, the Open Food Facts cache, recipes and recents. Online search stays on demand, as in Phase 2.
- **D-06:** After an add, the dialog stays open with the search cleared, so the next food goes into the same meal. A short line confirms it ("Added Oats to Breakfast"), and the totals behind the dialog update. Done or Esc closes it.
- **D-07:** Quick add is a button in the add dialog that opens a small form: calories (required), optional protein, carbs and fat, and an optional label ("Office cake"). Blank macros are unknown, not 0. The entry is `FoodRef::Custom`.

### Recipes and planned meals
- **D-08:** A recipe is logged by servings, default 1. The servings count comes from `Recipe::servings_count()`, so "4-6" reads as 4. Grams is offered only when the recipe's total weight is known from its matched ingredients; otherwise the gram unit is hidden, the same rule as other foods.
- **D-09:** A recipe with no nutrition, or with some unknown values, can still be logged. Known values count. Unknown values show "–" and make the matching totals unknown. A recipe with no estimate at all is logged with every value unknown and a note to calculate its nutrition. The frozen basis is the recipe's per-serving `Nutrients` at log time (`health::per_serving`).
- **D-10:** "Log today's planned meals" opens a review dialog listing today's planned meals. Each has a checkbox (on) and servings (1) and goes into its own meal slot. Log adds them all as one batch. Planned meals that are only a name, with no recipe, are listed but unchecked, with a note to add them by hand. `Meal.recipe_id` is resolved to the recipe's `uid` at log time; a meal whose recipe no longer exists is listed as unavailable.

### Edit, undo, copy, complete
- **D-11:** Clicking an entry opens a small dialog with amount, unit and meal (moving means picking another meal) and a Delete button. It reuses the amount and unit picker. The entry's frozen basis is kept; only the amount, unit and slot change.
- **D-12:** After a delete, move, edit, copy or batch log, an undo bar says what happened ("Deleted Oats. Undo") for about 10 seconds, and Ctrl+Z works while it shows. A batch (a copied day or meal, logged planned meals) undoes as one step. The journal needs its own undo, not the library's `AppState.undo`.
- **D-13:** "Copy yesterday" and a meal's "Copy to today" add copies next to what is already there; they never replace or delete. Copies get new `uid`s and keep the frozen values of the entries they copy.
- **D-14:** "Mark day complete" is a toggle with a check shown on the date. The day stays editable afterwards. Only complete days count in Phase 5 averages (DIARY-09); this phase only stores and shows the flag.
- **D-15:** Deletes are soft (`deleted_at`), matching the journal record shape, so undo restores the same entry.

### Net carbs (owner decision, deliberate exception to TRK-03)
- **D-16:** Net carbs = carbs − fiber, computed whenever carbs is known. An unreported fiber counts as 0 for net carbs only. Fiber itself still shows "–" and stays unknown in the fiber total. Net carbs is unknown only when carbs is unknown. The owner chose this on 2026-11-15 over the "–" recommendation, so many foods that report no fiber (raw chicken breast, for example) still show a net-carb figure. This exception is intended: verification and review must not flag it as a TRK-03 violation. It applies to the net-carbs figure only, never to any stored or displayed nutrient. — **Reversibility:** reversible — net carbs is computed on read and never stored.

### Claude's Discretion
- Whether net carbs gets a subtle hint when it includes foods with unknown fiber (tooltip or visually hidden text). Keep it quiet; no warning styling.
- How many recents and frequents to show, and how "frequent" is counted (for example the last 60 days).
- Exact undo window, toast placement and wording, and the empty-day and empty-meal copy.
- The calendar control (native date input versus a small custom picker), as long as it is keyboard accessible.
- Whether "Copy yesterday" lives in the day header, a menu, or the empty-day state.
- How a recipe's total weight is derived for D-08, and when to hide grams.
- `FoodRef::MyFood` currently holds the My Food's **name** (journal.rs:25), while ARCHITECTURE.md says to reference by uid. The planner decides whether My Foods need a uid now; renaming a My Food must not break recents or frequents.

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Diary data design
- `.planning/research/ARCHITECTURE.md` — journal month files, frozen entries, `FoodRef` source enum, `DayView` built in Rust, shell-supplied local day, diary command layout (`diary.rs`), the "log a food" data flow
- `.planning/research/PITFALLS.md` — known traps for diary and nutrition data
- `.planning/research/FEATURES.md` — feature expectations for the diary (MyFitnessPal and Cronometer comparison)
- `.planning/REQUIREMENTS.md` — DIARY-01 to DIARY-10, FOOD-03, TRK-04 (and TRK-03, with the D-16 exception)

### Prior phase decisions
- `.planning/phases/02-tracker-data-and-food-database/02-CONTEXT.md` — D-01 to D-16: Foods page, units and portions rules, My Food form, online search limits
- `.planning/phases/02-tracker-data-and-food-database/02-UI-SPEC.md` — the visual contract the diary should match (dash rendering, dialogs, spacing, type)
- `.planning/phases/02-tracker-data-and-food-database/02-08-SUMMARY.md` — recipe nutrition is now `Option<Nutrients>` with unknowns; pre-02-08 page imports may hold stored 0s
- `.planning/STATE.md` — owner decisions, the real-data gate (retire the pre-Phase-1 exe before a new build opens `%APPDATA%\RecipeBox`), and open todos

### Project rules
- `.claude/CLAUDE.md` — conventions: `Result<T, String>`, `write_atomic`, `mutate` helpers, Svelte 5 runes, CSS variables, `shortcut:` comments, logic in the `recipe_box` crate

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- `tracker::journal::{Journal, JournalMonth, DiaryEntry, FoodRef}` (app/src/tracker/journal.rs): the entry shape already exists (uid, day, slot, logged_at, modified, deleted_at, name, source, grams, amount, unit, basis). The diary logic goes in a new `tracker/diary.rs`.
- `tracker::day::{Day, local_day, is_month_key}`: day keys and month routing.
- `mutate_journal` (desktop/src-tauri/src/lib.rs:384): the write path for journal commands.
- `foods::search`, `foods::amount`, `foods::portions` (app/src/foods/mod.rs): ranked search and unit conversion for the add dialog.
- `model::Nutrients` with `plus`, `scaled`, `ZERO`: unknown-preserving totals.
- `health::per_serving(&Recipe)` and `Recipe::servings_count()`: the per-serving recipe basis for D-08 and D-09.
- `MealType` (Breakfast, Lunch, Dinner, Snack): the four diary slots, shared with the meal plan.
- Svelte: `Dialog.svelte` (native modal dialog), `FoodSearch.svelte`, `FoodDetail.svelte` (amount, unit, live figures, dash rendering), `FoodForm.svelte`, `Segmented.svelte`, `SourceTag.svelte`, `Sidebar.svelte`, `MealsPage.svelte` and `MealDialog.svelte` (the meal-plan data for D-10).

### Established Patterns
- Rust returns display-ready view structs (`DayView` with per-slot subtotals and day totals), mirrored by hand in `desktop/src/lib/api.ts`; the UI does no nutrition maths.
- Every Tauri command returns `Result<T, String>`; every `await api.*` call sits in `try`/`catch` with `fail(String(e))`.
- Library undo (`AppState.undo`) covers only grocery and pantry; the journal undo for D-12 is new.

### Integration Points
- New `desktop/src-tauri/src/diary.rs` command module, registered in the `invoke_handler`.
- `App.svelte` routing and `Sidebar.svelte` get the Diary section.
- The meal plan (`Library.meals`, `Meal.recipe_id`, `Meal.day` as `i32`) feeds D-10. `Overview.today` in the meal plan still uses the UTC day; ARCHITECTURE.md says to fix that when it is touched.

</code_context>

<specifics>
## Specific Ideas

- The look is MyFitnessPal and Cronometer style: the whole day on one page, a sticky summary bar, and an Add button per meal.
- Logging a three-item breakfast should take one dialog session, not three trips.

</specifics>

<deferred>
## Deferred Ideas

None. The discussion stayed within the phase scope.

</deferred>

---

*Phase: 03-food-diary*
*Context gathered: 2026-11-15*
