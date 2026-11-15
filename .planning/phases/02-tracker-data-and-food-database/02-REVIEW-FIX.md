---
phase: 02-tracker-data-and-food-database
fixed_at: 2026-11-15T00:00:00Z
review_path: .planning/phases/02-tracker-data-and-food-database/02-REVIEW.md
iteration: 1
findings_in_scope: 8
fixed: 8
skipped: 0
status: all_fixed
---

# Phase 2: Code Review Fix Report

**Fixed at:** 2026-11-15
**Source review:** .planning/phases/02-tracker-data-and-food-database/02-REVIEW.md
**Iteration:** 1

**Summary:**
- Findings in scope: 8 (CR-01..03, WR-01..05; the four Info findings are out of scope)
- Fixed: 8
- Skipped: 0

**Verification ran in the main checkout** (`workflow.use_worktrees` is `false`, so no worktree was created). `cargo test -j 2 --all-targets` in `app/` (130 passed, 2 ignored), `cargo test -j 2 --lib` in `desktop/src-tauri/` (31 passed), `npm run check` in `desktop/` (0 errors).

## Fixed Issues

### CR-01: Saving a My Food silently overwrites another food, or leaves duplicates

**Files modified:** `app/src/nutrition.rs`, `desktop/src-tauri/src/settings.rs`
**Commit:** 3a8769f
**Applied fix:** Added `nutrition::check_my_food_name`, called inside `mutate` in the `save_my_food` command (after the reload), which refuses a name another food has with a full-sentence message the form already shows. `nutrition::save_my_food` now finds the slot by id only when the food has an id, and by name only for a new food (id 0), so a rename can no longer land on another food. The inbox keeps replace-by-name on purpose. New test `a_food_name_never_lands_on_another_food`.
**Status:** fixed: requires human verification (logic change)

### CR-02: Amount rounded to 1 decimal before the calories are computed

**Files modified:** `app/src/foods/mod.rs`
**Commit:** dae4316
**Applied fix:** `amount()` uses the typed amount as typed; only an amount converted from another unit is rounded (and that rounded value is what goes back in the box). Grams are rounded for display only, nutrients come from the unrounded grams, and a tiny amount such as 0.04 g keeps its values. Updated the old 3.14 -> 3.1 assertion and added 0.25 serving and 0.04 g cases.
**Status:** fixed: requires human verification (logic change)

### CR-03: Inbox food with a non-finite number writes null into library.json

**Files modified:** `app/src/inbox.rs`, `desktop/src-tauri/src/importing.rs`
**Commit:** 784c85b
**Applied fix:** The inbox reader's `nutrient` closure drops non-finite results ("nan", "inf", 1e39), so a bad serving weight rejects the food and a bad nutrient is unknown. `take_inbox` now runs `check_food` on an inbox food before saving and reports the problem as a note, like the form. New test `non_finite_food_numbers_are_unknown`.
**Status:** fixed

### WR-01: Retry-After trusted without a bound

**Files modified:** `app/src/foods/off.rs`
**Commit:** 436dc61
**Applied fix:** New `retry_after()` clamps the header to 1..3600 seconds (default 60), and `Limiter::block` uses `saturating_add`. Test covers missing, junk, 0, u64::MAX and an overflowing block.
**Status:** fixed

### WR-02: Negative or absurd Open Food Facts values accepted as ready to save

**Files modified:** `app/src/foods/off.rs`
**Commit:** 7cf28c3
**Applied fix:** `num()` treats negative values as unknown. `is_suspect` now also flags over 900 kcal, over 40,000 mg sodium, and fiber or sugar over 100 g, so those products open the form instead of saving straight away. Extended `off_suspect_values_are_flagged`.
**Status:** fixed

### WR-03: A non-finite f32 in a diary entry makes the month file unreadable

**Files modified:** `app/src/tracker/journal.rs`
**Commit:** f73032e
**Applied fix:** `save_key` parses the text it is about to write back as the file's type and refuses the save (change stays pending, good file untouched, nothing quarantined) if that fails. New test `a_month_that_would_not_read_back_is_not_written`. Rejecting non-finite values where an entry is built is left for the Phase 3 commands, which do not exist yet.
**Status:** fixed

### WR-04: Restore can replace the diary, then fail to save the library

**Files modified:** `desktop/src-tauri/src/lib.rs`, `desktop/src-tauri/src/settings.rs`
**Commit:** 5d537f5
**Applied fix:** Added `replace_library_then`, which runs a step after `library.json` is saved under the same lock (`replace_library` now calls it with a no-op). `restore_file` does the diary swap in that step, so a failed library save leaves the diary alone. If the diary step then fails, the error starts "Your recipes were restored, but the diary was not." New test `a_failed_library_save_leaves_the_diary_alone` (forced by a directory in the library's temp file path).
**Status:** fixed: requires human verification (ordering change)

### WR-05: Race in FoodDetail.load after a Metric/US toggle

**Files modified:** `desktop/src/lib/FoodDetail.svelte`
**Commit:** 96fb9fa
**Applied fix:** The first amount fetch uses `amountSeq` instead of `loadSeq`, so a superseded `load` no longer drops the answer. No JS test framework exists; `npm run check` is clean.
**Status:** fixed

## Skipped Issues

None.

---

_Fixed: 2026-11-15_
_Fixer: Claude (gsd-code-fixer)_
_Iteration: 1_
