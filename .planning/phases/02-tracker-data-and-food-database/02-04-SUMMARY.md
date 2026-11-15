---
phase: 02-tracker-data-and-food-database
plan: 04
subsystem: food-search
tags: [foods, search, strsim, portions, units, my-food-preview, unknown-values]
requires: [02-01, 02-03]
provides:
  - recipe_box::foods with search, warm, display, detail, amount, preview, check_food, MAX_RESULTS and the types FoodRow, OnlineFood, FoodDetail, Amount, Preview, FoodProblem
  - recipe_box::foods::portions with Unit and units (Metric and US order, only supported units)
  - nutrition::db_foods() and pub(crate) DbFood.tokens / head
affects: [02-05, 02-06, 02-07, Phase 3 diary add-food dialog]
tech-stack:
  added: ["strsim 0.11.1 (crates.io; lock pins 0.11.1)"]
  patterns:
    - one scorer for all sources; bundled foods through a vocabulary index built once in a OnceLock, My Foods and online products tokenised per query and passed in as arguments
    - unit conversion, rounding and the My Food form rules live in the crate; the window only shows what they return
key-files:
  created:
    - app/src/foods/mod.rs
    - app/src/foods/portions.rs
  modified:
    - app/Cargo.toml
    - app/Cargo.lock
    - desktop/src-tauri/Cargo.lock
    - app/src/lib.rs
    - app/src/nutrition.rs
decisions:
  - "Ranking levers used (final weights in app/src/foods/mod.rs): all-words-matched +1.0, each query word found before the first comma +0.3, food's first word is a query word +0.4, precision (matched / food words) x1.0, -0.5 per processed word the query did not ask for (breaded, tender, roll, nugget, patty, fried, sandwich, deli), My Food +0.05. Ties: fewer comma segments, then My Food, F, S, C, N, online."
  - "One extra lever beyond the plan's list: the food the recipe estimator picks for the query words (nutrition::lookup, its hand-checked aliases) gets +1.5. Without it, 'egg' ranked Eggnog, Egg Benedict and Egg burrito above Egg, whole, raw, fresh because short names win on precision. A My Food gets the same +1.5 whenever the estimator has a pick, so a My Food still ranks above the pick (the estimator tries My Foods first)."
  - "Unit grams for oz, cup and tbsp come from ingredients::convert; a database food offers up to 4 piece units, each and medium first."
  - "amount() rounds the amount to 1 decimal first and takes the weight and nutrients from that rounded amount, so 100 g to oz reads 3.5 oz = 99.2 g."
metrics:
  duration: about 55 min (most of it two cold cargo builds on a low-memory machine)
  completed: 2026-11-15
status: complete
actuals:
  tokens: 14000   # chars/4 over the changed code lines
  tasks: 2
  commits: 3
plan_head_before: 0f216eda9e3ce015148e43b7d0638034b141b6bc
plan_head_after: 96e1cd3775d0e14809d35481ba138e79509e2d5d
requirements-completed: [FOOD-01, FOOD-04, TRK-03]
coverage:
  - id: D1
    description: "Typo-tolerant ranked search over the bundled foods, My Foods and cached online products; golden queries and typo queries find the plain food in the top 5"
    requirement: FOOD-01
    verification:
      - kind: unit
        ref: "cargo test --manifest-path app/Cargo.toml --lib foods::tests (search_golden_queries, typo_reaches_clean_query_food, my_foods_win_ties_and_empty_query_lists_them, results_are_capped_at_50, cached_online_foods_are_found)"
        status: pass
    human_judgment: false
  - id: D2
    description: "Search answers in about 5 ms median per query, under the 50 ms target"
    requirement: FOOD-01
    verification:
      - kind: unit
        ref: "cargo test --manifest-path app/Cargo.toml --release --lib foods::tests::search_is_fast -- --nocapture"
        status: pass
    human_judgment: false
  - id: D3
    description: "A food lists only the units it can convert, in Metric or US order, and opens at its serving or 100 g"
    requirement: FOOD-04
    verification:
      - kind: unit
        ref: "foods::tests (portions_hide_unsupported_units, unit_order_follows_metric_or_us, default_amount_is_the_serving_or_100_g)"
        status: pass
    human_judgment: false
  - id: D4
    description: "Amounts weigh correctly, unit changes keep the weight, unknown nutrients stay None, bad amounts are refused, 1 cup of milk agrees with the recipe estimate"
    requirement: TRK-03
    verification:
      - kind: unit
        ref: "foods::tests (amount_counts_servings_and_keeps_unknown, zero_or_empty_amount_is_all_unknown_and_negative_is_refused, changing_unit_keeps_the_weight, one_cup_agrees_with_the_recipe_estimate, display_rounds_for_the_window, rows_carry_tags_basis_and_unknowns)"
        status: pass
    human_judgment: false
  - id: D5
    description: "My Food form rules: per-100 g preview, two warnings, and the first blocking field with its sentence"
    requirement: FOOD-04
    verification:
      - kind: unit
        ref: "foods::tests (my_food_preview_per_100_g_and_warnings, my_food_check_names_the_field)"
        status: pass
    human_judgment: false
---

# Phase 2 Plan 04: Food search and unit rules in the crate Summary

The crate now has `recipe_box::foods`: one typo-tolerant ranked search over the 18,387 bundled foods, My Foods and cached Open Food Facts products (about 5 ms per query), and the rules for which units a food supports, what an amount weighs and holds, and what blocks saving a My Food.

## What was built

- **Task 1 (tracer), 748bf3c.** `strsim = "0.11"` added to `app/Cargo.toml` (lock pins 0.11.1). `nutrition::db_foods()` and `pub(crate)` `DbFood.tokens` / `head`. `foods::search(q, mine, online)` tokenises with `ingredients::match_key`, scores each query word against a vocabulary index built once (exact 1.0; prefix on the last word 0.85; one typo 0.55 for words of 4-7 letters, up to two typos for 8 or more; none for 3 letters or fewer), and returns at most 50 rows tagged My Food, USDA, Canada or Open Food Facts. `display()` is the one rounding function. `warm()` builds the index. `FoodRow`, `OnlineFood`, `MAX_RESULTS`.
- **Task 2 (TDD), af6a16e RED then 96e1cd3 GREEN.** `portions::units`, `FoodDetail` / `detail`, `Amount` / `amount`, `FoodProblem` / `check_food`, `Preview` / `preview`. `preview()` carries `check_food`'s answer as `problem`, so the form keeps no copy of the rule and plan 02-07's `save_my_food` can call the same function.

## Timings (search_is_fast, warm index, 16 golden queries)

| Profile | Median | Slowest query |
|---------|--------|---------------|
| test (dev, opt-level 1, dependencies 2) | 4.21 ms | chicken breast, 10.9 ms |
| release | 4.74 ms | chiken brest, 13.3 ms |

Release per query (microseconds): egg 2583, banana 7401, chicken breast 13189, chiken brest 13323, rice 4069, oats 1826, oatmeel 3502, whole milk 8776, peanut buter 6949, tofu 4056, greek yogurt 7633, grek yoghurt 5196, olive oil 4743, lentils 3334, cheddar 3418, brocoli 3996. The two profiles measure the same because the crate's own dev profile is already optimised. The dev and release medians are single runs on a machine with little free memory, so treat them as order of magnitude, about 10x inside the 50 ms target.

## Verification

- `cargo test -j 2 --manifest-path app/Cargo.toml --lib foods::tests::` : 17 passed (RED run before the code: 9 failed on the `unimplemented!()` stubs, 8 Task 1 tests passed).
- `cargo test -j 2 --manifest-path app/Cargo.toml --release --lib foods::tests::search_is_fast -- --nocapture` : passed.
- `cargo test -j 2 --manifest-path app/Cargo.toml --all-targets` : 116 passed, 0 failed, 2 ignored.
- `cargo test -j 2 --manifest-path desktop/src-tauri/Cargo.toml --all-targets` : 27 passed, 0 failed.
- The toolchain here (stable-x86_64-pc-windows-gnu) has no rustdoc, so plain `cargo test` would report a doctest failure that is environmental; `--lib` and `--all-targets` were used instead, as the orchestrator asked.
- Acceptance greps all met: `strsim = "0.11"` present; `app/Cargo.lock` gains only `strsim` (0 other new packages); `desktop/src-tauri/Cargo.lock` gains 0 new packages (one `"strsim",` dependency line under `recipe_box`); `pub fn search`, `pub struct Unit`, `ingredients::convert`, `pub fn amount`, `Enter an amount of 0 or more.`, `pub fn preview`, `pub fn check_food` found; no `MY_FOODS`, `set_my_foods` or `ureq` in `foods/mod.rs` outside comments.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Plain foods lost to short-named foods in the first ranking**
- **Found during:** Task 1 (golden test)
- **Issue:** With the planned levers only, "egg" ranked Eggnog, Egg Benedict, Egg burrito before Egg, whole, raw, fresh (precision favours one- and two-word names).
- **Fix:** Added the estimator-pick lever (+1.5 for the food `nutrition::lookup` chooses, which uses the app's hand-checked aliases), and gave a My Food the same bonus when the estimator has a pick so My Foods still sit above it. No change to the plan's other levers. `lookup` does not read the My Foods global (it passes an empty list), so the "search reads no global state" rule holds.
- **Files modified:** app/src/foods/mod.rs
- **Commit:** 748bf3c

**2. [Rule 3 - Blocking] desktop lockfile**
- **Found during:** Task 1
- **Issue:** The desktop lock needs `"strsim"` under `recipe_box`; no build had touched it yet.
- **Fix:** `cargo metadata --manifest-path desktop/src-tauri/Cargo.toml --offline` wrote the one line (the command itself exited 101 after writing the lock; the later desktop test build ran clean).
- **Files modified:** desktop/src-tauri/Cargo.lock
- **Commit:** 748bf3c

### Notes

- The dependency line is `strsim = "0.11"` as the plan and its acceptance grep say; the lock pins exactly 0.11.1 in both lockfiles.
- The RED commit uses `unimplemented!()` stubs so the tests compile and fail by panic. This plan is `type: execute` (not `type: tdd`) and `workflow.tdd_mode` was not passed, so no `tdd-red-evidence` record was produced.
- The release timing run had to compile every dependency cold (about 10 min with `-j 2`).

**Total deviations:** 2 auto-fixed (1 bug, 1 blocking). **Impact:** none on scope; the extra ranking lever is recorded above for tuning later.

## Known issues for later plans

- An online food whose `serving` text already contains grams ("1 bar (40 g)") would read "1 bar (40 g) (40 g)" in its serving unit label. Plan 02-05 (the Open Food Facts parser) should store the serving text without the weight, or this label should drop it.
- `one_cup_agrees_with_the_recipe_estimate` calls `nutrition::calculate`, which reads the estimator's My Foods global; another test (`nutrition::tests`) sets that global briefly. No clash seen in 4 full runs, but it is a possible rare flake.

## Known Stubs

None.

## Threat Flags

None. `search` makes no network call and `amount` refuses negative and non-finite input (T-02-13, T-02-14).

## Self-Check: PASSED

- app/src/foods/mod.rs, app/src/foods/portions.rs: found
- commits 748bf3c, af6a16e, 96e1cd3: found in history
