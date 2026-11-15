---
phase: 02-tracker-data-and-food-database
reviewed: 2026-11-15T00:00:00Z
depth: standard
files_reviewed: 11
files_reviewed_list:
  - app/src/foods/mod.rs
  - app/src/health.rs
  - app/src/importer.rs
  - app/src/model.rs
  - app/src/nutrition.rs
  - app/src/selftest.rs
  - desktop/src-tauri/Cargo.lock
  - desktop/src-tauri/Cargo.toml
  - desktop/src-tauri/src/lib.rs
  - desktop/src/lib/RecipeDetail.svelte
  - desktop/src/lib/api.ts
findings:
  critical: 0
  warning: 3
  info: 3
  total: 6
  necessity: 0
status: issues_found
---

# Phase 2: Code Review Report (incremental, plan 02-08)

**Note:** The earlier review of plans 02-01..02-07 is in git history (`git show 3e1ce2b:.planning/phases/02-tracker-data-and-food-database/02-REVIEW.md`). Its dispositions are in `02-REVIEW-DISPOSITION.md`. This file replaces it and covers only commits 33dc779 and ab4aae8 (carry unknown nutrients through recipe totals, TRK-03).

**Reviewed:** 2026-11-15
**Depth:** standard
**Files Reviewed:** 11
**Status:** issues_found

## Summary

The change does what the plan says. I ran `npm --prefix desktop run check` (0 errors), `cargo test` for the `recipe_box` lib (137 passed) and the desktop lib (32 passed, including `old_library_nutrition_loads_and_hand_typed_stays` and `failed_snapshot_keeps_the_old_estimates`).

Priority checks:

- **Old libraries load unchanged.** `Recipe.nutrition: Option<Nutrients>` reads a plain number as `Some`, so a stored 0 stays 0. `old_plain_recipe_nutrition_loads_as_known` covers it. `Some(Nutrients::default())` writes `{}` and reads back the same.
- **Hand-typed and page-imported recipes are never recalculated.** `load_state` and `refresh_estimates` both filter on `!nutrition_edited`. `save_recipe` skips them.
- **The estimate rewrite follows the snapshot.** `load_state` rewrites only when `first_run || snapshot(..).is_ok()`. The failed-snapshot test keeps the old seven-number estimate intact.
- **Unknown counted as 0.** I found no remaining path in the changed code, with one exception: a My Food with no serving weight (WR-01).
- **Serde shape.** Unknown keys are left out on write. Hand-typed `NaN` or infinity becomes unknown in `hand_typed`. The TS `Nutrients` mirror matches (`Partial<Record<.., number | null>>`).
- **Svelte rendering.** The `val` snippet pairs an `aria-hidden` dash with a `.sr` "not reported", the same pattern as FoodDetail. The macro bar is hidden unless all three macros are known. No unit is shown after a dash.

No Critical issues. The warnings are one unknown-as-0 path through legacy data, a blank-form edge that exports empty tracker rows, and an old page-import mismatch that stays unfixed.

## Warnings

### WR-01: A My Food with no serving weight is counted as a known zero

**File:** `app/src/nutrition.rs:954-957`, `app/src/nutrition.rs:890-909`
**Issue:** `calculate` sets `k = 0.0` when `f.serving_g <= 0.0`, so `per_serving.scaled(0.0)` makes every known value 0. `grams_mine` then returns `Some(q * 0.0)`, which is `Some(0.0)`, so the line is counted (`counted += 1`) and adds known zeros. A label calorie figure becomes a counted 0 kcal, which is the unknown-as-zero behaviour 02-08 set out to remove. The form (`foods/mod.rs:414`) and the inbox (`inbox.rs:167`) both require `serving_g > 0` today, so it is reachable only through a My Food saved in an older library or edited by hand in `library.json`. Before 02-08 this was the same 0 and `counted` could hide it. Now the total shows a confident "0 kcal" for that line and no dash.
**Fix:** Make an unweighable My Food a skipped line, not a zero line:
```rust
fn grams_mine(p: &ParsedIngredient, f: &MyFood) -> Option<f32> {
    if !(f.serving_g > 0.0) { return None; }
    // ... rest unchanged
```
Add a test: a My Food with `serving_g: 0.0` and `1 scoop` gives `counted == 0`, `skipped == 1`.

### WR-02: Saving the nutrition form with every box blank stores an all-unknown "hand-typed" value that exports as an empty tracker row

**File:** `desktop/src-tauri/src/lib.rs:520-524`, `desktop/src-tauri/src/lib.rs:396`, `desktop/src-tauri/src/settings.rs:360-380`
**Issue:** If the person clears every box and presses Save, `saveNutrition` sends `{}`. `set_nutrition` then stores `Some(Nutrients::default())` and sets `nutrition_edited = true`. From then on the recipe:
- never gets re-estimated (the ESTIMATOR rewrite and `refresh_estimates` skip it);
- shows only dashes with the note "Entered by hand";
- passes the `r.nutrition.is_some()` gate in `touched` and `send_all_to_tracker`, so auto-send writes a Cronometer or MyFitnessPal CSV whose seven cells are all empty.

"Use Calculated" recovers it, but nothing tells the person. The plan's rule is that a blank box means unknown, so each box is correct. The all-blank combination is not.
**Fix:** In `set_nutrition`, treat an all-unknown result as "go back to the estimate":
```rust
Some(n) => {
    let t = nutrition::hand_typed(&n, r.servings_count());
    if t == Nutrients::default() {
        r.nutrition_edited = false;
        r.nutrition = Some(nutrition::calculate(r).total);
    } else {
        r.nutrition = Some(t);
        r.nutrition_edited = true;
    }
}
```
Alternatively, have `health::export` refuse when `calories` is `None`.

### WR-03: Page-imported nutrition is stored as the whole-recipe total, but schema.org gives it per serving (pre-existing, not changed by 02-08)

**File:** `app/src/importer.rs:552-565` and `app/src/importer.rs:823-824`
**Issue:** `draft_to_recipe` copies the JSON-LD `nutrition` straight into `Recipe.nutrition`, which is documented as "per whole recipe". `Detail.per_serving` then divides it by `servings_count()`. Schema.org `NutritionInformation` is per serving, so a 4-serving recipe whose page says 250 kcal is shown as about 62 kcal per serving. The hand-typed path (`hand_typed`) multiplies by servings, so the two paths disagree. Because the value is `nutrition_edited = true`, it is never recalculated. The 02-08 plan also named "importing the page again" as the recovery for old zeros, so a re-import brings this error back. I did not introduce it, but 02-08 reworked this block and its note leaves the value in a state the estimator cannot fix.
**Fix:** In `draft_to_recipe`, scale by the servings count when the page gives nutrition: `nutrition: best.nutrition.map(|n| nutrition::hand_typed(&n, <servings_count of the new recipe>))`. Do this after `servings` is set, and add a test with a 4-serving page.

## Info

### IN-01: The second snapshot on first start overwrites the upgrade snapshot (same-second file name)

**File:** `app/src/storage.rs:454` (read, unchanged), with `desktop/src-tauri/src/lib.rs:621` and `desktop/src-tauri/src/lib.rs:1042`
**Issue:** `Store::snapshot` names the file `snapshot-{unix seconds}.json`. For a format-1 or older-version library, `Store::load` writes "before update from X" and `load_state` writes "before updating nutrition estimates" milliseconds later, so both resolve to the same path and the second overwrites the first. This is the exact case of the owner's real file (format 1, estimator 2). Both hold the old estimates, so no nutrition value is lost. The survivor does carry the upgraded `format` and `app_version`, and the "before update from" restore point disappears. The new test asserts `any(reason == "before updating nutrition estimates")`, which hides this. This comes from 02-03 and 01-xx, not 02-08, but 02-08 is the first test to run both paths.
**Fix:** Put a counter or milliseconds in the snapshot file name, or skip the second snapshot when one was taken in the last few seconds with the pre-rewrite estimates. Assert `snapshots().len() == 2` in the test.

### IN-02: `in_estimator` does not require calories

**File:** `app/src/nutrition.rs:148-150`
**Issue:** The mask `0b1110` checks protein, fat and carbs (bits 1-3) and leaves out calories (bit 0). Today no pool food has blank calories (measured: 0 rows in `foods.tsv`), so nothing is affected. A future table rebuild could add one. Every recipe using it would then show "–" for calories with no warning, and the doc comment says "complete foods".
**Fix:** Use `0b1111`, or add a unit test over the food table asserting `in_estimator` foods all have `known & 1 == 1`.

### IN-03: Page values: thousands separators and no upper bound

**File:** `app/src/importer.rs:505-509`
**Issue:** `num_prefix` stops at a comma, so "1,200 mg" gives 1 mg of sodium. It also accepts any finite value ("99999999999999999999" gives 1e20). T-02-31 claims `num_prefix` stops values from being wrong. The result is stored as a hand-typed value that is never recalculated. Pre-existing, and only the unreadable and non-finite cases were changed.
**Fix:** Drop `,` before parsing (`.filter(|c| *c != ',')` on the leading run) and ignore values above a sane bound, as the Open Food Facts path does (`WR-02` in the earlier review).

---

_Reviewed: 2026-11-15_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_
