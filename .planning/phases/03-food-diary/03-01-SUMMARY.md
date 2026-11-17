---
phase: 03-food-diary
plan: 01
subsystem: tracker
tags: [rust, tauri, diary, journal, foods, nutrition]
status: complete

requires:
  - phase: 02-tracker-data-and-food-database
    provides: journal month files, Day::parse, foods::detail/amount/search, mutate_journal
provides:
  - tracker::diary (log, frozen entries, totals, day view, quick add, recent/frequent history)
  - recipes as foods (recipe:<uid> key, servings, grams only with a known weight)
  - five diary Tauri commands and their first TypeScript wrappers
affects: [03-02, 03-03, 03-04]

actuals:
  tokens: 14100
  tasks: 3
  commits: 3
plan_head_before: 8548cf6da4bd455cd48f2bcda808afa20d4247f8
plan_head_after: 4fcbca471433aa05d077f4a4b8e8172cde48c6f6

tech-stack:
  added: []
  patterns:
    - "Diary writes go only through mutate_journal; the food is resolved before the journal lock"
    - "Totals fold Nutrients::ZERO with plus (unknown carries); net carbs folded separately (D-16)"

key-files:
  created:
    - app/src/tracker/diary.rs
    - desktop/src-tauri/src/diary.rs
  modified:
    - app/src/tracker/mod.rs
    - app/src/foods/mod.rs
    - app/src/nutrition.rs
    - desktop/src-tauri/src/foods.rs
    - desktop/src-tauri/src/lib.rs
    - desktop/src/lib/api.ts

key-decisions:
  - "My Foods get no uid: FoodRef::MyFood keeps the name; a rename keeps the old name in aliases so history still resolves"
  - "Recipe weight is known only when nutrition was not typed by hand and every ingredient line weighed (nutrition::recipe_grams)"
  - "When per_100g is false, basis is for ONE unit and the entry holds amount of them (03-02 fixes the journal.rs field doc)"
  - "Recent and frequent foods: 8 each over the last 60 days, frequent excludes recent, quick adds never listed"
  - "Quick-add calorie warning threshold is 3000 kcal in one entry"

requirements-completed: [DIARY-02, DIARY-03, DIARY-04, DIARY-06, DIARY-07, FOOD-03, TRK-04]
---

# Phase 3 Plan 01: Diary rules and commands Summary

**Diary entries are logged into journal month files with their nutrition frozen at log time, read back as four meals with unknown-preserving totals, and fed by database foods, My Foods, recipes, quick adds and a local recent/frequent search, all without ever touching library.json.**

## What was built

- `app/src/tracker/diary.rs` (new): `NewEntry`, `from_food`, `quick`, `add`, `new_uid`, `entry_nutrients`, `net_carbs`, `Totals`, `EntryView`, `SlotView`, `DayView`, `day_view`, `quick_add_warning`, `History`, `history`.
- `foods`: `RecipeFood`, `recipe_detail`, `search_with` (recipes plus a logged-before tie bonus), `FoodDetail.per_serving/warning/note`, a weightless-serving path in `amount`, row builders made `pub(crate)`.
- `nutrition`: `recipe_grams`; `save_my_food` keeps a renamed food's old name in `aliases`.
- `desktop/src-tauri/src/diary.rs` (new): `diary_day`, `log_food`, `quick_add`, `quick_add_check`, `diary_foods` over `&Shared` helpers (`day_of`, `log`, `quick`, `foods_for`). `foods.rs` gained `recipe_foods`, `recipe_detail_in`, and `detail_of` now routes `recipe:<uid>`.
- `api.ts`: `Section` + `'diary'`, `FoodTag` + `'Recipe' | 'Quick Add'`, `Totals`/`EntryView`/`SlotView`/`DayView`/`Logged`, `diaryDay`, `logFood`, `localDay`.

## Wire shapes (03-03 mirrors these)

```text
DayView   { day, prev, next: "YYYY-MM-DD"; is_today: bool; totals: Totals; slots: SlotView[4] }
SlotView  { slot: "Breakfast"|"Lunch"|"Dinner"|"Snack"; label: "Breakfast"|"Lunch"|"Dinner"|"Snacks"; totals: Totals; entries: EntryView[] }
EntryView { uid, name, tag: "USDA"|"Canada"|"My Food"|"Open Food Facts"|"Recipe"|"Quick Add", amount_text,
            calories, protein, carbs, fat: number|null }   // display-rounded
Totals    { calories, protein, carbs, fat, fiber, net_carbs: number|null }
Logged    { view: DayView, name: string }
DiaryFoods{ recent: FoodRow[], frequent: FoodRow[], rows: FoodRow[], online_ready: bool }
```

Command arguments (camelCase from TS): `diary_day(day, today)`, `log_food(day, today, slot, key, amount, unit)`, `quick_add(day, today, slot, label, calories, protein, carbs, fat)`, `quick_add_check(calories)` returns `string | null`, `diary_foods(q, today)`. `FoodDetail` (the existing `food_detail` wire type) now also carries `warning: string | null` and `note: string | null`; `api.ts` `FoodDetail` does not mirror them yet (03-03). The api.ts wrappers for `quick_add`, `quick_add_check` and `diary_foods` are not added yet (03-03 adds them with their screens).

`log_food` resolves the food (`detail_of`: database, My Food, opened online product or recipe) before the journal lock is taken, and never reaches the network.

## Test notes

- Second ingredient line used in `recipe_weight_known_only_when_every_line_weighs`: `100 g rice` (the `rice` alias, Rice, white, long-grain, regular, raw); with `200 g chicken breast` the weight is about 300 g. Small-amount line used: `salt and pepper to taste`; skipped line: `3 widgets`.
- Passing tests added: `tracker::diary::tests::{day_totals_carry_unknown, net_carbs_counts_unreported_fiber_as_zero, late_evening_entry_files_on_its_local_day, day_view_lists_four_slots_in_order, logged_values_stay_frozen, amounts_and_bad_days_are_refused, recipe_logs_by_serving_with_unknowns, quick_add_blank_macros_stay_unknown, quick_add_needs_calories, recent_and_frequent_foods, renamed_my_food_keeps_its_history}`; `foods::tests::{recipe_detail_offers_grams_only_with_a_weight, recipes_join_the_search, unknown_calories_warn}`; `nutrition::tests::{recipe_weight_known_only_when_every_line_weighs, renaming_a_my_food_keeps_the_old_name_as_an_alias}`; desktop `diary::tests::{logging_a_food_writes_only_the_journal, logging_a_recipe_freezes_its_serving, quick_add_writes_only_the_journal, diary_foods_lists_history_and_ranked_rows}` and `foods::tests::recipes_are_listed_and_opened_as_foods` (extra).
- Full suites: `app` 168 passed (2 ignored, as before), `desktop/src-tauri` 44 passed; `npm run check` reports 0 errors. Every test used its own temp folder; `%APPDATA%\RecipeBox` was never opened.

## Deviations from Plan

**1. [Ordering] The My Food rename-alias change landed in the Task 2 commit.** `save_my_food` and its test are Task 3 items in the plan, but they were written together with `nutrition::recipe_grams` (same file). Nothing else is affected.

**2. [Rule 1 - Bug] The new rename test polluted the estimator's global My Foods.** `save_my_food` sets the global used by `nutrition::calculate`, so an early version of the test (alias "protein") made `the_old_mistakes_are_fixed` fail under parallel test runs. Fixed in the test: odd names (`Zxq ...`) and `set_my_foods(&[])` at the end. No production change.

**3. [Process] TDD RED was a build failure, not a failing assertion.** In Rust the planned tests name symbols that don't exist yet, so the RED run (Tasks 2 and 3) was a compile error, and `gsd_run check tdd-red-evidence` does not apply to `cargo test` output. RED and GREEN were not committed separately (the plan type is `execute`, one commit per task; this is the documented Rust gap in `tdd.md`).

**4. [Scope] `foods::GONE` was made `pub(crate)`** so `from_food` reuses the existing sentence instead of copying it.

## Known Stubs

None.

## Threat Flags

None. No new network endpoint, auth path or file location; every diary write is journal-only (T-03-02) and the day, amount, unit and key are checked before any month is touched (T-03-01).

## Self-Check: PASSED

- Files present: `app/src/tracker/diary.rs`, `desktop/src-tauri/src/diary.rs`.
- Commits present: e5f4dae, 09e8c07, 4fcbca4.
