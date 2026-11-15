---
phase: 02-tracker-data-and-food-database
plan: 03
subsystem: nutrition-data
tags: [foods-tsv, build-script, fndds, cnf-2026, unknown-values, estimator]
requires: [02-01]
provides:
  - app/data/foods.tsv rebuilt from Foundation 2026-04-30, SR Legacy 2018-04, CNF 2026 and FNDDS 2024-10-31 (18,387 foods, source letters F S C N, blank cell = not reported)
  - nutrition::DbFood.known (u8 mask), DbFood::nutrients() -> Nutrients, parse_row, in_estimator
  - app/tools/build_foods.py with fndds(), a 2026 cnf(), per-source minimums, kcal and zero-energy checks
  - load_state re-estimates saved recipes only after its snapshot was written
affects: [02-04, 02-05, 02-08]
tech-stack:
  added: []
  patterns:
    - one predicate (in_estimator) keeps FNDDS rows and foods missing a macro out of by_token and find_db_by_name, so the estimator never reads an unknown macro as 0
    - a source below its minimum row count stops the build with the counts (never lowered to pass)
key-files:
  created: []
  modified:
    - app/tools/build_foods.py
    - app/data/foods.tsv
    - app/src/nutrition.rs
    - desktop/src-tauri/src/lib.rs
decisions:
  - "No estimator range test needed widening: every existing recipe-nutrition test passed unchanged on the rebuilt table."
  - ".gitignore already carried __pycache__/ at HEAD (end of file, not under Tool output), so it was not touched."
  - "The ESTIMATOR_VERSION bump to 3 went into Task 2 with the snapshot gate, so the Task 1 commit never changes saved estimates by itself."
  - "FNDDS rows neither lend portions to nor borrow portions from other foods (name-matching borrow stays F, S, C only)."
  - "Kcal-vs-macros check flags a row only when it is over 15% and over 5 kcal away from 4P+4C+9F, so near-zero foods are not listed as noise."
metrics:
  duration: about 30 min
  completed: 2026-11-15
status: complete
actuals:
  tokens: 6700   # chars/4 over the changed code lines; the generated foods.tsv is excluded
  tasks: 2
  commits: 2
plan_head_before: d4a0d689a08cf4f1183572830e194c534f1d1b7f
plan_head_after: 6c08f70b22fcc7bdb7ceda664e026a4b24852645
requirements-completed: [FOOD-01, TRK-03]
---

# Phase 2 Plan 03: Four-source food table with unknown values kept unknown Summary

The bundled food table now has 18,387 foods from USDA Foundation, SR Legacy, FNDDS and the Canadian Nutrient File 2026, a value a source does not report is a blank cell that loads as unknown, and recipe estimates still match only complete F, S and C foods.

## What was built

- **Task 1 (tracer), a4edf5a.** Downloaded the four archives into their own new folders under `%TEMP%\tiffin-food-sources\` (outside the repo), checked each SHA-256, extracted each into its own empty folder, and ran `python -I` with the folders as arguments. `build_foods.py` takes `<foundation> <sr> <cnf> <fndds> <out>`: `usda()` gains fiber `2033` and fat `1085` fallbacks, new `fndds()` (legacy nutrient numbers 208/203/204/205/291/269/307, WWEIA baby-food categories skipped, portions parsed from `portion_description`), `cnf()` rewritten for 2026 (`utf-8-sig`, `Food_Name.csv` and friends, `Measure_Type_Code == 6`, grams per measure with no `* 100`, only a bare "N ml" is a density row). Values are `None` when unreported and written blank; only kcal is required. `nutrition.rs`: `parse_row`, `DbFood.known`, `DbFood::nutrients()`, `source_name` for N, `in_estimator`.
- **Task 2, 6c08f70.** `clean_counts` keeps a count key only when it is in `COUNT_WORDS`, `each`, or the food's own head noun; the build prints the kcal check and the zero-energy check. `ESTIMATOR_VERSION = 3`. `load_state` now rewrites estimates only when it is a first run or `store.snapshot(...)` returned Ok. New tests for spot checks, CNF milk density, count keys and the failed-snapshot case.

## Archives checked

| Source | File | SHA-256 (matched RESEARCH.md) |
|--------|------|-------------------------------|
| Foundation | FoodData_Central_foundation_food_csv_2026-04-30.zip | 70457ee9d9342f43bda2010318c85f04210c689fdeb9cd2da4c513b0e8dbc655 |
| SR Legacy | FoodData_Central_sr_legacy_food_csv_2018-04.zip | b80817294b8850530aaedf2e515c02593b1824f763a0ff356e5c2081643e6fd0 |
| FNDDS | FoodData_Central_survey_food_csv_2024-10-31.zip | 5ccc25ec2777a8982fbb61378a42f415316173eb11e48c9a8ba4cb19f5a4f29c |
| CNF 2026 | cnf_fcen_all-files-data_2026.zip (resource of open.canada.ca dataset 1b6139bd-ed7e-4043-bc28-ff00e10f3109) | f5faad8977ee6bbdd9d69c8649077cacd87d8658ad200509a4047db1e29edcdd |

## Build figures

Per-source rows (identical on the first build and the rerun with the count clean-up; minimums F 300, S 7,000, C 5,500, N 5,000 all met):

| Source | Rows | Kept with a blank protein, fat or carbs |
|--------|------|------------------------------------------|
| F | 323 | 1 (Salt, table, iodized: kcal 0 reported, no macros) |
| S | 7,027 | 0 |
| C | 5,757 | 0 |
| N | 5,280 | 0 |
| Total | 18,387 | 1 |

Check figures from the rerun: 914 rows have kcal more than 15% (and over 5 kcal) away from 4P+4C+9F, first 20 are fibre-rich vegetables and mushrooms (Kale, Broccoli, mushrooms, Spinach, green beans, Collards, Brussels sprouts), as expected, none block the build; 77 rows have zero energy (0.42% of 18,387, limit 1%).

Blank cells in the final table: fiber 864, sugar 2,844, sodium 131 (across all sources; before this plan the script wrote 0 for these).

Estimator pool (not N, protein, fat and carbs known): 13,106 foods, of which 863 have no fiber, 2,843 no sugar and 131 no sodium value.

## Estimator ranges widened

None. Every existing nutrition test (including `butter_and_flour`, `the_old_mistakes_are_fixed`, `pieces_and_pantry_items`) passed on the rebuilt table without a change, and the 25 spot checks (egg 143, banana 89, rice 365 and 130, olive oil 884, chicken breast 120, oats 380, whole milk 61, cheddar 405, lentils 352 and 116, tofu 144, peanut butter 590, broccoli 34, Greek yogurt 97, butter 717, almonds 579, spinach 23, sugar 387, flour 364, avocado 160, salmon 208, apple 52, and two more) are within 10%, plus protein for egg and chicken breast.

## For plan 02-08: where recipe nutrition totals are computed and unknown is still 0

Per the owner note, nothing here carries unknown through recipe totals. The places that do the summing, as they are now:

- `nutrition::calculate` (`app/src/nutrition.rs`, about line 906): per ingredient line it builds `per100: [f32; 7]` and a plain `Nutrition` (seven `f32`), then `res.total.add_scaled(&n, k)`. `NutritionResult.total` is a `Nutrition`, so it cannot hold "unknown".
  - Database foods (`Matched::Db`): `(f.per100, grams_db(..))`. `per100` has 0.0 for an unreported value and the `known` mask is not consulted. Because of `in_estimator`, only protein, fat and carbs are always known here; **fiber, sugar and sodium can still be unknown and are summed as 0** (863, 2,843 and 131 foods in the pool).
  - My Foods (`Matched::Mine`): `f.per_serving.to_nutrition()` turns every unknown into 0 (the comment at that line says "as before"), then scales by `100 / serving_g`.
- `model::Nutrition::add_scaled` and `scaled` (`app/src/model.rs`): plain `f32` arithmetic. `model::Nutrients::to_nutrition` (unknown to 0) is the bridge. `Nutrients::scaled` and `plus` already carry unknown correctly and are what 02-08 can use.
- `Recipe.nutrition: Option<Nutrition>` (`app/src/model.rs` about line 311) stores the total as seven `f32`, so a saved estimate cannot say "fiber unknown". 02-08 changes this field (and `LIBRARY_FORMAT` if the stored shape changes).
- Callers of `calculate(..).total`: `nutrition::refresh_estimates` (after My Food edits), `nutrition::save_my_food`, and the once-on-start loop in `load_state` (`desktop/src-tauri/src/lib.rs`). Per-line `LineResult.calories` is also a plain `f32`.
- Macros: unknown protein, fat or carbs can no longer reach any of this (foods missing one are not in `by_token` or `find_db_by_name`), so 02-08 only has to handle fiber, sugar and sodium for database foods and all seven for My Foods.

## Deviations from Plan

None that change behavior or scope. Notes:

- `.gitignore` already contained `__pycache__/` (committed earlier, at the end of the file rather than under "Tool output"), so the plan's `.gitignore` edit was already satisfied and the file was not changed.
- `ESTIMATOR_VERSION` was bumped in the Task 2 commit (as the plan lists it), not Task 1.
- The `failed_snapshot_keeps_the_old_estimates` test was run once and passed; it was not also run against the old `let _ = store.snapshot` code to watch it fail.

## Authentication Gates

None.

## Known Stubs

None.

## Verification

- `cargo test -j 2 --manifest-path app/Cargo.toml --all-targets`: 99 passed, 2 ignored (pre-existing). `nutrition::tests::` 16 passed, including `tsv_row_blank_is_unknown_zero_is_zero`, `database_has_every_source`, `fndds_never_matches_recipe_lines`, `incomplete_foods_never_match_recipe_lines`, `every_alias_is_in_the_database`, `food_spot_checks`, `cnf_milk_250ml_density`, `count_keys_are_words`.
- `cargo test -j 2 --manifest-path desktop/src-tauri/Cargo.toml --all-targets`: 27 passed, including `tests::failed_snapshot_keeps_the_old_estimates`.
- `cargo build` of the desktop crate then `recipe-box-desktop.exe --self-test`: 43 of 43 checks passed, exit 0.
- Acceptance greps: `utf-8-sig` 1, `ConversionFactorValue` 0, `n.get("fib", 0.0)` 0, `fndds` 11, `pub known: u8` 1, old macro-drop line 0, `fn in_estimator` 1, `__pycache__` in .gitignore 1, `ESTIMATOR_VERSION: u32 = 3` 1, `fn food_spot_checks` 1, `2015` in nutrition.rs 0, "Open Government Licence" in the first 5 lines of the TSV 1, `let _ = store.snapshot` in `load_state` 0, archives or extracted CSVs in `git status` 0.
- The tracer gate (Task 1 verify rerun end to end) passed before Task 2 started.

## Known limits

- Hashes are checked by hand at download time (and recorded in the script docstring and TSV header); the script receives extracted folders and cannot re-check the zip files.
- Source licence wording for the About screen is still Phase 5 (PRIV-03).

## Threat Flags

None. No new endpoint or trust boundary beyond the plan's threat model (T-02-10, T-02-11, T-02-28 and T-02-12 mitigated as planned).

## Self-Check: PASSED

- Files exist: `app/tools/build_foods.py`, `app/data/foods.tsv`, `app/src/nutrition.rs`, `desktop/src-tauri/src/lib.rs`.
- Commits reachable from HEAD: a4edf5a, 6c08f70.
