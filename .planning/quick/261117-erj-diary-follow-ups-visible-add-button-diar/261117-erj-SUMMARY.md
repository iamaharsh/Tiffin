---
phase: quick-261117-erj
plan: 01
subsystem: diary
tags: [diary, meals, add-food, sidebar, svelte, tauri]
requires: []
provides:
  - "diary::eaten and diary::planned_rows in the recipe_box crate"
  - "Planned section first in the Add Food dialog"
  - "Eaten check on Meals calendar chips"
  - "Add to {Meal} as the pinned footer primary"
  - "Diary first in the sidebar"
affects: [desktop Add Food dialog, Meals calendar, sidebar]
key-files:
  modified:
    - app/src/tracker/diary.rs
    - desktop/src-tauri/src/diary.rs
    - desktop/src-tauri/src/meals.rs
    - desktop/src/lib/api.ts
    - desktop/src/lib/FoodSearch.svelte
    - desktop/src/lib/FoodDetail.svelte
    - desktop/src/lib/AddFoodDialog.svelte
    - desktop/src/lib/MealsPage.svelte
    - desktop/src/lib/Sidebar.svelte
decisions:
  - "Eaten is derived (a live diary entry from the meal's recipe on its day, one entry per meal, same slot first); nothing new is stored."
status: complete
completed: 2026-11-17
commits: 3
plan_head_before: f5eb8f8dd6f63351cdeaf96ea08a254c099f0e85
plan_head_after: 8c50df8aa3f4711115e5362b30330c05b78d9c7b
actuals:
  tokens: 14000
  tasks: 3
  commits: 3
---

# Phase quick-261117-erj Plan 01: Diary follow-ups Summary

Planned meals now lead the Add Food suggestions, the Meals calendar checks off meals the diary confirms, Add to {Meal} is the pinned footer primary, and Diary is the first sidebar item.

## Commits

- f0abdfa: Task 1, crate `eaten` and `planned_rows` with tests, `diary_foods(q, today, day, slot)`, Planned section in the dialog.
- d3c381c: Task 2, `MealOut.eaten` and the check on calendar chips.
- 8c50df8: Task 3, footer primary Add button (`aria-disabled` until a food is open), Done Adding secondary, Diary first.

## Verification

- `cargo test --lib tracker::diary` in `app/`: 27 passed, including `eaten_confirms_one_planned_meal_per_entry` and `planned_rows_lead_with_the_slot`.
- `cargo test --all-targets` in `app/`: 191 passed.
- `cargo test --lib` in `desktop/src-tauri`: 57 passed, including `diary_foods_lead_with_the_days_plan` (library.json bytes unchanged, no journal month file created by a read).
- `npm run check`: 0 errors, 0 warnings.
- No change to `app/src/model.rs` or `app/src/tracker/journal.rs`; no stored format changed. The new code only calls `Journal::month`.
- Not run: `cargo test --all-targets` for the desktop crate (lib tests only), and the `<human-check>` items for Tasks 2 and 3 (they need the running app).

## Deviations from Plan

**1. [Rule 3 - Blocking] FoodSearch prop `slot` renamed `mealSlot`**
- **Found during:** Task 1 (`npm run check`)
- **Issue:** Svelte rejects `slot=` on a component ("slot attribute must be a static value").
- **Fix:** The FoodSearch prop is `mealSlot`; AddFoodDialog passes `mealSlot={slot}`. The api.ts and Tauri command still use `slot`.
- **Files modified:** desktop/src/lib/FoodSearch.svelte, desktop/src/lib/AddFoodDialog.svelte
- **Commit:** f0abdfa

## UI review

Skipped as instructed; the orchestrator will offer web-design-guidelines and impeccable to the owner separately.

## Known Stubs

None.

## Threat Flags

None. The two new reads (`diary_foods`, `meals`) stay local and never mark a journal month dirty.

## Self-Check: PASSED

Commits f0abdfa, d3c381c and 8c50df8 are on the branch; the modified files exist.
