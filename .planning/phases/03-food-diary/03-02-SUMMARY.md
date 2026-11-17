---
phase: 03-food-diary
plan: 02
subsystem: tracker
tags: [rust, tauri, diary, journal, undo, format-migration]
status: complete

requires:
  - phase: 03-food-diary
    provides: tracker::diary (add, day_view, from_food), recipe_detail_in, mutate_journal
provides:
  - journal undo slot and rollback of failed writes (Journal::set_undo/take_undo/discard_unsaved)
  - delete, edit, move, copy, set_complete, add_all, planned in tracker::diary
  - entry:<day>:<uid> key behind food_detail and food_amount (frozen basis)
  - seven new diary Tauri commands
  - month files in JOURNAL_FORMAT 2 with a forced history copy before an upgrade
affects: [03-03, 03-04]

actuals:
  tokens: 31000
  tasks: 3
  commits: 3
plan_head_before: 945ae6d876f0d1cff72bee14e36125fe1024ab94
plan_head_after: e984f50e528f9ed0d64bbae725a2e20a67f27d73

tech-stack:
  added: []
  patterns:
    - "The undo slot lives on Journal and follows the last good save; mutate_journal discards unsaved changes on any error"
    - "Edits measure against the entry's own frozen basis through entry_detail, never a live food"

key-files:
  created: []
  modified:
    - app/src/tracker/journal.rs
    - app/src/tracker/diary.rs
    - app/src/foods/mod.rs
    - desktop/src-tauri/src/diary.rs
    - desktop/src-tauri/src/foods.rs
    - desktop/src-tauri/src/lib.rs

key-decisions:
  - "Undo is one slot on Journal, so a backup restore (new Journal) drops it; AppState has no undo field for the diary"
  - "JOURNAL_FORMAT is 2 (complete-day flags); PROFILE_FORMAT stays 1; month files are written as format 2 from now on"
  - "A format-1 month is copied byte for byte into journal/history before its first format-2 rewrite, outside the 6 h window; a failed copy refuses the write"
  - "D-11 applies to every entry: a quick add edits as portions of its one serving (overrides the UI-SPEC R-11 line)"
  - "A single add (log_food or quick_add) clears the pending undo"

requirements-completed: [DIARY-05, DIARY-08, DIARY-09, DIARY-10, TRK-04]
---

# Phase 3 Plan 02: Delete, edit, undo, copy, complete and planned meals Summary

**A failed diary write now leaves memory exactly as on disk, entries delete (soft), edit and move against their frozen basis with one-level undo, days and meals copy without replacing anything, days mark complete in format-2 month files, and today's planned meals log as one undo step.**

## What was built

- `journal.rs`: `DiaryUndo { day, before, added }`, the `undo`/`saved_undo` slots, `set_undo`, `take_undo`, `discard_unsaved`; `JOURNAL_FORMAT = 2`, `PROFILE_FORMAT = 1`, `JournalMonth.complete`; `month_mut` stamps the format; `read_file` takes the format to check; `copy_to_history` is the shared copy-and-prune helper; the `DiaryEntry.basis` doc now says "per one unit (one serving)".
- `diary.rs` (crate): `NOT_THERE`, `delete`, `undo`, `entry_detail`, `edit`, `add_all`, `copy`, `set_complete`, `day_number`, `PlannedMeal`, `planned`; `DayView` gained `complete`, `previous_day_count`, `planned_count`; a quick add reads "Quick add" at 1 and "Quick add × n" otherwise. `foods::GONE` is now `pub`.
- Desktop `diary.rs`: `delete_entry`, `undo_diary`, `edit_entry`, `copy_entries`, `set_day_complete`, `planned_meals`, `log_planned`, with testable helpers `remove`, `undo_last`, `change`, `copy_in`, `mark_complete`, `planned_for`, `log_planned_in`. `view()` fills `planned_count` for today. `foods.rs` `detail_of` routes `entry:<day>:<uid>`. `lib.rs`: `mutate_journal` runs `discard_unsaved` on any error; seven handlers registered.

## Wire shapes (03-04 mirrors these)

```text
Changed   { view: DayView, name: string }                         // delete_entry, edit_entry
Undone    { day: "YYYY-MM-DD", view: DayView }                    // undo_diary: day = the day the change was made on, view = the viewed day
Copied    { view: DayView, count: number }                        // copy_entries, log_planned
Pick      { meal_id: number, servings: number }                   // log_planned input, snake_case keys
PlannedMeal { meal_id, name, slot: "Breakfast"|"Lunch"|"Dinner"|"Snack", slot_label: "Breakfast"|"Lunch"|"Dinner"|"Snacks",
              kcal: number|null, loggable: bool, note: string|null }
DayView   { ...03-01 fields, complete: bool, previous_day_count: number, planned_count: number }
```

Command arguments (camelCase from TS): `delete_entry(day, today, uid)`, `undo_diary(day, today)`, `edit_entry(day, today, uid, amount, unit, slot)`, `copy_entries(from, day, today, slot: MealType|null)`, `set_day_complete(day, today, complete)` returns `DayView`, `planned_meals(today)` returns `PlannedMeal[]`, `log_planned(today, picks)`. `food_detail`/`food_amount` accept the key `entry:<day>:<uid>`. `planned_count` is 0 except on today's view.

Refusal sentences: "That entry isn't in the diary any more.", "Undo isn't available after another change.", "Pick another day to copy from.", "There's nothing to copy from that day.", "Pick at least one meal to log.", "Pick each meal only once.", "That planned meal isn't in the plan any more.", "No recipe linked. Add it by hand.", and the GONE sentence for a recipe gone since listing.

**Month files are now written as format 2.** A format-1 build opens them read-only and leaves them out of its backup. The first save over a format-1 month first copies its exact old bytes to `journal/history/<month>-<secs>.json`.

## Tests

Passing, named in the plan: `tracker::journal::tests::{failed_change_is_not_kept_in_memory, undo_slot_follows_the_last_good_save, format_1_month_loads_and_is_written_as_format_2, complete_days_round_trip, format_upgrade_is_copied_inside_the_snapshot_window, format_upgrade_refused_when_its_copy_fails, profile_keeps_its_own_format}`; `tracker::diary::tests::{delete_hides_and_undo_restores_the_same_entry, undo_removes_only_what_was_added, edit_keeps_the_frozen_basis, entry_detail_offers_grams_oz_and_the_logged_unit, move_changes_only_the_meal, quick_add_entry_edits_its_portions_and_meal, edit_refuses_bad_amounts_and_units, copy_adds_new_uids_and_keeps_values, copy_never_removes_and_undo_removes_only_copies, copy_of_one_meal_goes_to_the_same_meal, copy_refuses_same_day_and_empty_source, complete_flag_shows_in_the_view, previous_day_count_counts_live_entries, planned_meals_list_in_meal_order_with_notes}`; desktop `diary::tests::{delete_then_undo_puts_the_entry_back, a_refused_change_keeps_the_pending_undo, failed_write_leaves_the_day_as_saved, an_add_clears_the_pending_undo, edit_then_undo_restores_amount_and_meal, copy_then_undo_removes_only_the_copies, log_planned_is_one_undo_step, log_planned_refuses_bad_picks, complete_toggle_writes_only_the_journal}` and `foods::tests::entry_key_measures_against_the_frozen_basis`.

Full suites (`cargo test --lib --tests`): `app` 189 passed (2 ignored, as before), `desktop/src-tauri` 54 passed. Every test used its own temp folder; `%APPDATA%\RecipeBox` was never opened. The existing `newer_month_is_not_rewritten`, `snapshots_once_per_window_and_pruned` and `profile_follows_the_same_rules` pass; the last one now compares with `PROFILE_FORMAT`.

## Deviations from Plan

**1. [Scope] `foods::GONE` made `pub`** (was `pub(crate)` after 03-01) so the desktop `detail_of` can answer a malformed `entry:` key with the same sentence.

**2. [Process] TDD RED was not run separately**, as in 03-01 (the plan type is `execute`; Rust tests naming new symbols fail at compile time). Tests were written with each task and committed with it.

**3. [Rule 2 - Robustness] `entry_detail` treats every `per_100g` entry as weighed** even if its grams were never stored (it offers g and oz, and only adds the logged unit when a weight per unit is known). The plan's wording would have read such an entry's per-100 g basis as a per-serving one.

**4. [Rule 2 - Robustness] `log_planned` also refuses a recipe with an empty uid** (the GONE sentence), so a legacy recipe can never be logged as `FoodRef::Recipe("")`, and a name-only pick answers "No recipe linked. Add it by hand." instead of a generic error.

No other deviations. No stubs.

## Known Stubs

None.

## Threat Flags

None. No new network endpoint, auth path or file location. The one new on-disk change is the history copy of a format-1 month file inside the existing `journal/history` folder (T-03-11 mitigation).

## Self-Check: PASSED

- Files present: `app/src/tracker/journal.rs`, `app/src/tracker/diary.rs`, `desktop/src-tauri/src/diary.rs`, `desktop/src-tauri/src/foods.rs`, `desktop/src-tauri/src/lib.rs`.
- Commits present: f48ecb3, 66a7613, e984f50.
