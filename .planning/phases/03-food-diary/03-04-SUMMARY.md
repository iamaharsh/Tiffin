---
phase: 03-food-diary
plan: 04
subsystem: desktop-ui
tags: [svelte, tauri, diary, undo, edit-entry, copy, planned-meals]
status: complete

requires:
  - phase: 03-food-diary
    provides: 03-02 commands (delete_entry, undo_diary, edit_entry, copy_entries, set_day_complete, planned_meals, log_planned, entry: keys) and 03-03 DiaryPage and Add Food dialog
provides:
  - entry rows as buttons with Delete, one pending undo (toast and Ctrl+Z), cleared by a single add
  - Edit Entry dialog (amount, unit, meal against the frozen basis, Delete Entry)
  - Copy Yesterday / Copy the Previous Day, Copy {Meal} to Today, Mark Day Complete, More menu, empty-day actions
  - Log Today's Planned Meals dialog
affects: []

actuals:
  tokens: 5100
  tasks: 3
  commits: 3
plan_head_before: ec5966eb3f68d0e88d8350bfed997b454564eba9
plan_head_after: 3b282342436fcee24cde38b14b04855587e7cb57

tech-stack:
  added: []
  patterns:
    - "The page holds one pending undo { until }; offer(msg) sets it and shows the 10 s Undo toast, undo() runs api.undoDiary and applies the answer to the viewed day"
    - "A host that keeps its own buttons reads FoodDetail.current() instead of using the actions slot"

key-files:
  created:
    - desktop/src/lib/EditEntryDialog.svelte
    - desktop/src/lib/PlannedMealsDialog.svelte
  modified:
    - desktop/src/lib/DiaryPage.svelte
    - desktop/src/lib/FoodDetail.svelte
    - desktop/src/lib/api.ts

key-decisions:
  - "A single add (Add Food or Quick Add) clears the page's pending undo and, if its toast was still showing, replaces it with a plain Added {name} note, mirroring the crate's take_undo"
  - "Edit Entry saves exactly what FoodDetail.current() shows for every entry; the dialog holds no amount or unit of its own, so a quick add keeps its portions on a move"
  - "The message is Moved only when the meal changed and the amount and unit equal the first loaded ones; otherwise Updated"

requirements-completed: [DIARY-05, DIARY-08, DIARY-09, DIARY-10]
---

# Phase 3 Plan 04: Delete, edit, undo, copy, complete and planned meals on the Diary page Summary

**Entry rows are buttons that open Edit Entry or delete with Delete, every change shows a 10 s Undo toast (Ctrl+Z too), and the page can copy a day or a meal, mark a day complete and log today's planned meals as one batch.**

## What was built

- **Task 1 (3069969)**: `api.ts` types `Changed`, `Undone` and wrappers `deleteEntry`, `undoDiary`. DiaryPage entry rows are `<button class="entry" data-uid>`; Delete calls `remove()`, which sets the view, offers `Deleted {name}` and moves focus to the next row, else the previous one, else the meal's Add Food button (`data-add`). `pending`, `offer()`, `undo()` and `show()` added; `undo()` always shows the crate's returned view and says "Put back" or "Put back on {date}" when the change was made on another day. Ctrl+Z / Cmd+Z runs it only inside the window, with no `dialog[open]` and focus outside input, select and textarea. The `onlogged` handler sets `pending = null` and replaces a live Undo toast with "Added {name}". `dateText` became `dateOf(key)`.
- **Task 2 (1801cfb)**: `editEntry`, `FoodDetail.current()` and `EditEntryDialog.svelte`: title is the entry name, `FoodDetail` with `entry:{day}:{uid}` and no tag branch, the frozen-values note, a labelled Meal `Segmented` (Snack shown as Snacks), Delete Entry (ghost, `--heart`), Discard Edits, Save Changes, a busy guard and an inline `role="alert"` write failure. The page opens it from a row (focus returns to the row, or the Add Food button when the row is gone).
- **Task 3 (3b28234)**: `DayView.complete/previous_day_count/planned_count`, `Copied`, `PlannedMeal`, `PlannedPick`, `copyEntries`, `setDayComplete`, `plannedMeals`, `logPlanned`. DiaryPage: Mark Day Complete toggle (`aria-pressed`, check icon, accent wash), a More menu (Copy Yesterday or Copy the Previous Day, disabled when the day before is empty; Log Today's Planned Meals… on today when planned), a `--ok` check beside the date with the hidden ", day complete", a Copy {Meal} to Today icon button on other days, and empty-day actions. `PlannedMealsDialog.svelte`: checklist with servings, notes, slot tags, "Log {n} Meals" with `aria-disabled` at zero, "Nothing is planned for today." with Back to Diary only.

## Deviations from Plan

**1. [Rule 3 - Blocking] The wire type `Pick` is named `PlannedPick` in api.ts.** A type named `Pick` shadows TypeScript's built-in `Pick<T, K>` used elsewhere in the file (`api.ts` line 257) and broke `npm run check`. Shape unchanged: `{ meal_id: number; servings: number }`.

**2. [Minor] The "Added {name}" note after an add is shown only when the Undo toast was still inside its 10 s window** (the plan says "when pending was set"); an expired pending is cleared silently so no redundant note appears.

**3. [Minor] Stale-answer guards.** A delete, copy or complete toggle applies its returned view only when the viewed day is still the day it was made on. Not in the plan; costs one comparison.

No other deviations. No stubs.

## Verification

- `npm run check`: 0 errors, 0 warnings after each task; `npm run build` succeeds. Every grep gate in the three tasks prints its expected count, including the three guard mutations at 0.
- The cargo guard was not re-run: no Rust was touched.
- The three human checks were NOT run (no window was driven in this session).

## Human checks open for end-of-phase UAT (each on a `--data-dir` copy)

1. **Delete and undo**: Delete on a focused row, toast Undo, Ctrl+Z, Ctrl+Z from another day ("Put back on {date}"), Ctrl+Z in a field and after 11 s, delete then add a food (toast replaced by "Added {name}", Ctrl+Z does nothing), focus after each delete.
2. **Edit Entry**: figures stay on the frozen basis after a My Food edit, unit switches, Save as Updated or Moved with Undo, a quick add at Amount 2 and a move to Dinner keeping x 2, Esc discards, Delete Entry.
3. **Speed features**: Copy Yesterday from the empty box and the More menu, Copy {Meal} to Today from a past day, planned dialog (name-only meal disabled, Log 1 Meal, Undo as one step, nothing planned), Mark Day Complete, disabled copy when the day before is empty.
4. The end-of-phase UI review (web-design-guidelines plus Impeccable audit) over DiaryPage, AddFoodDialog, QuickAddDialog, EditEntryDialog and PlannedMealsDialog is still to do.

## UI-SPEC copy

No declared copy changed. The planned-meal row note and "{n} kcal per serving" line follow the spec; a checkbox `aria-label` "Log {name}" was added (not in the spec).

## Known Stubs

None.

## Threat Flags

None. Names are interpolated as text; no raw HTML tag in the new files; Ctrl+Z is gated as T-03-18 requires; `busy` and `writing` flags cover T-03-20.

## Self-Check: PASSED

- Files present: EditEntryDialog.svelte, PlannedMealsDialog.svelte, DiaryPage.svelte, FoodDetail.svelte, api.ts.
- Commits present: 3069969, 1801cfb, 3b28234.
