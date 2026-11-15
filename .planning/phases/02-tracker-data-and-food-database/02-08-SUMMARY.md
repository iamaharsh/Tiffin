---
phase: 02-tracker-data-and-food-database
plan: 08
subsystem: nutrition
tags: [rust, svelte, nutrients, recipe-totals, trk-03, gap-closure]
requires:
  - phase: 02-tracker-data-and-food-database
    provides: Nutrients (Option values), DbFood::nutrients, ESTIMATOR_VERSION snapshot path (02-03)
provides:
  - Recipe.nutrition stored as Nutrients; an unreported value is left out of library.json
  - nutrition::calculate sums Nutrients::plus from Nutrients::ZERO; nothing counted gives all unknown
  - nutrition::hand_typed (blank box unknown, typed 0 stays 0)
  - ESTIMATOR_VERSION 4 (estimates redone once after the existing snapshot)
  - tracker export with blank CSV cell / missing JSON key for unknown
  - page import leaving a value the page does not give unknown
  - recipe page showing a dash plus hidden "not reported" for an unknown total
affects: [Phase 3 diary (recipe as a food), verification of TRK-03]
actuals:
  tokens: 5700
  tasks: 2
  commits: 2
plan_head_before: 005c90b4028d049f145191938deb20c48911a1f8
plan_head_after: ab4aae85739672abc9b8b50008d7c14bb86f4b78
commits: 2
tech-stack:
  added: []
  patterns:
    - a total starts from Nutrients::ZERO and adds with plus, so one unknown part makes that value unknown
    - a stored plain number loads as known (serde reads it into Option<f32>); stored values are never reinterpreted
key-files:
  created: []
  modified:
    - app/src/model.rs
    - app/src/nutrition.rs
    - app/src/importer.rs
    - app/src/health.rs
    - app/src/selftest.rs
    - app/src/foods/mod.rs
    - desktop/src-tauri/src/lib.rs
    - desktop/src-tauri/Cargo.toml
    - desktop/src-tauri/Cargo.lock
    - desktop/src/lib/api.ts
    - desktop/src/lib/RecipeDetail.svelte
key-decisions:
  - "LIBRARY_FORMAT stays 2: unknown recipe nutrients join format 2 before any format-2 build is installed; old plain numbers load as known, so no migration"
  - "The plain-f32 Nutrition type and the unknown-to-zero bridge are deleted, so no code path can sum unknown as 0"
  - "The recipe macro bar is drawn only when protein, carbs and fat are all known (a missing macro would show a false split)"
requirements-completed: [TRK-03]
coverage:
  - id: D1
    description: "A recipe total never counts an unreported nutrient as 0; a reported 0 stays 0; nothing counted is unknown"
    requirement: TRK-03
    verification:
      - kind: unit
        ref: "app/src/nutrition.rs#unknown_fiber_stays_unknown_in_recipe_totals, reported_zero_stays_zero_in_recipe_totals, no_matched_lines_is_unknown_not_zero, my_foods_come_first"
        status: pass
    human_judgment: false
  - id: D2
    description: "Old libraries (plain numbers, format 1) load with every stored value known; hand-typed nutrition survives the estimate rewrite; a failed snapshot keeps old estimates"
    requirement: TRK-03
    verification:
      - kind: unit
        ref: "app/src/model.rs#old_plain_recipe_nutrition_loads_as_known"
        status: pass
      - kind: integration
        ref: "desktop/src-tauri/src/lib.rs#old_library_nutrition_loads_and_hand_typed_stays, failed_snapshot_keeps_the_old_estimates, estimates_are_refreshed_once_on_start"
        status: pass
    human_judgment: false
  - id: D3
    description: "Tracker export writes an empty CSV cell or no JSON key for unknown; page import leaves unreadable values unknown; hand-typed boxes left blank are unknown"
    requirement: TRK-03
    verification:
      - kind: unit
        ref: "app/src/health.rs#export_leaves_unknown_values_blank; app/src/importer.rs#page_nutrition_leaves_missing_values_unknown; app/src/nutrition.rs#hand_typed_keeps_blank_unknown_and_zero_zero"
        status: pass
    human_judgment: false
  - id: D4
    description: "The recipe page shows a dash with hidden 'not reported' for an unknown total, with no unit after it, and a blank edit box saves as unknown"
    requirement: TRK-03
    verification:
      - kind: automated_ui
        ref: "npm --prefix desktop run check (0 errors); markup greps"
        status: pass
    human_judgment: true
    rationale: "How the dash, the missing macro bar and the edit form note look and read to a screen reader needs a person on a --data-dir copy (plan verification step)"
duration: 40min
completed: 2026-11-15
status: complete
---

# Phase 2 Plan 08: Unknown nutrients through recipe totals Summary

**Recipe.nutrition is now stored as Nutrients and summed with Nutrients::plus from ZERO, so an unreported fiber, sugar or sodium (or any unknown My Food value) shows "–" on the recipe page and exports as a blank cell, while a reported 0 stays 0.**

## Performance

- **Duration:** about 40 min of work (after a rate-limit pause)
- **Completed:** 2026-11-15T14:32Z
- **Tasks:** 2
- **Files modified:** 11

## Accomplishments

- `calculate` sums each matched line's `Nutrients` (database food via `nutrients()`, My Food via scaled `per_serving`) from `Nutrients::ZERO`; with nothing counted the total is `Nutrients::default()` (all unknown).
- Every reader moved: page import (`num_prefix -> Option<f32>`, missing or non-numeric value unknown), tracker export (empty CSV cell, key left out of JSON), self-test (unknown fails the check), `set_nutrition` through `nutrition::hand_typed`, `Detail.per_serving: Nutrients`, and the Svelte recipe page (`val` snippet, macro bar only when all three macros are known, blank edit box = unknown with a note).
- `ESTIMATOR_VERSION` 4 redoes saved estimates once, after the existing "before updating nutrition estimates" snapshot; hand-typed recipes are skipped.
- The plain-f32 `Nutrition` type, its `add_scaled`/`scaled`, the `to_nutrition` bridge and the unread `LineResult.calories` are deleted.

## Task Commits

1. **Task 1: Recipe.nutrition becomes Nutrients and every reader follows** - `33dc779` (feat; one commit after all four verify commands passed)
2. **Task 2: Old libraries keep every stored value; plain-f32 type deleted** - `ab4aae8` (test)

**Plan metadata:** the docs commit that carries this file.

## Tests (all pass)

- `nutrition::tests::unknown_fiber_stays_unknown_in_recipe_totals`, `reported_zero_stays_zero_in_recipe_totals`, `no_matched_lines_is_unknown_not_zero`, `hand_typed_keeps_blank_unknown_and_zero_zero`, extended `my_foods_come_first`
- `health::tests::export_leaves_unknown_values_blank`
- `importer::tests::page_nutrition_leaves_missing_values_unknown`
- `model::tests::old_plain_recipe_nutrition_loads_as_known`
- desktop `tests::old_library_nutrition_loads_and_hand_typed_stays`, `failed_snapshot_keeps_the_old_estimates` (now the seven-plain-numbers shape, unchanged assertions), `estimates_are_refreshed_once_on_start`
- Totals: recipe_box 137 passed, desktop 32 passed, `npm --prefix desktop run check` 0 errors, `--self-test` 43 of 43.

No test line had to change because an alias matched a different food: `chicken breast`, `butter` and `eggs` resolve to the foods the plan named. `no_matched_lines_is_unknown_not_zero` uses the line "3 flurbs of zzqx" for the unmatched case. No existing test expected 0 kcal from an uncounted recipe.

## Decisions Made

- Format stays 2, no bump (plan decision, rated costly, not one-way): an old file's plain numbers load as known, so nothing is migrated or reinterpreted.
- `hand_typed` scales by servings first, then drops a non-finite result to unknown and clamps a negative to 0.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] serde_json is not a dependency of the desktop crate**
- **Found during:** Task 2 (`old_library_nutrition_loads_and_hand_typed_stays`)
- **Issue:** the plan's test builds an old-shape library.json through `serde_json::Value`, but `recipe-box-desktop` does not list serde_json, so the test did not compile.
- **Fix:** added `serde_json = "1"` under `[dev-dependencies]` of `desktop/src-tauri/Cargo.toml`. It is the same crate and version already in the lockfile (`recipe_box` depends on it); `Cargo.lock` changed by one line (the dependency edge). Nothing new was downloaded or resolved.
- **Files modified:** desktop/src-tauri/Cargo.toml, desktop/src-tauri/Cargo.lock
- **Committed in:** ab4aae8

**2. [Process] Task 2 is `tdd="true"` but has no RED commit**
- **Issue:** Task 1 already implements the behaviour the Task 2 tests describe (old numbers load as known), so those tests pass on first run; a failing RED cannot be produced honestly. Task 2's real work is the type deletion, which the compiler enforces.
- **Fix:** the tests were added with the deletion in one `test(02-08)` commit. No RED evidence was fabricated.

---

**Total deviations:** 2 (1 blocking dev-dependency, 1 TDD-shape note)
**Impact on plan:** none on behaviour.

## Accepted limitation (checker W1)

A recipe imported from a web page before 02-08 keeps the 0 the old importer stored for a value the page did not give. It is `nutrition_edited`, so it is never re-estimated, and stored values are not reinterpreted on load (data-safety rule). Recovery: "Use Calculated" on that recipe replaces the page values with the estimate, or import the page again as a new recipe (merging into the old one keeps the old values). No code was added for it.

## Real-data gate (T-02-32) - still the owner's to clear

The pre-Phase-1 exe at `%LOCALAPPDATA%\Recipe Box` must be uninstalled or its shortcut repointed before any 02-08 build first opens `%APPDATA%\RecipeBox`. It has no newer-format guard and would re-save a format-2 library with every unknown recipe and My Food value written as 0. This execution never opened the real folder: tests use temp folders and `--self-test` uses the built-in sample library.

## Issues Encountered

- `cargo build` prints a linker warning ("corrupt .drectve at end of def file"); it is environmental and not from this plan.
- Not run: the human check in the plan's verification (open a "chicken breast" recipe on a `--data-dir` copy and look at Fiber/Sugar "–", the macro bar, clearing Fiber in the edit form, Use Calculated). The UI was only type-checked and grep-checked.

## Owner heads-up

Many recipe totals will now show "–" for fiber or sugar where they showed a number (for example raw chicken breast and whole milk matched to Foundation Foods rows with no fiber or sugar). That is the decided behaviour.

## Next Phase Readiness

TRK-03 is closed for recipe totals pending re-verification. Phase 2 can be re-verified once the human check above is done.

## Self-Check: PASSED

- Commits `33dc779` and `ab4aae8` are on the branch.
- All acceptance greps for both tasks meet their expected counts; all verify commands passed before each commit.
