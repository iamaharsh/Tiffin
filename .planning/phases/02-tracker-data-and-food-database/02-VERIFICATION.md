---
phase: 02-tracker-data-and-food-database
verified: 2026-11-15T12:30:00Z
status: gaps_found
score: 5/5 roadmap criteria verified in code and tests; 1 requirement (TRK-03) only partly met, so 8/9 requirement IDs satisfied
covered_files:
  - ".planning/phases/02-tracker-data-and-food-database/02-01-PLAN.md"
  - ".planning/phases/02-tracker-data-and-food-database/02-01-SUMMARY.md"
  - ".planning/phases/02-tracker-data-and-food-database/02-02-PLAN.md"
  - ".planning/phases/02-tracker-data-and-food-database/02-02-SUMMARY.md"
  - ".planning/phases/02-tracker-data-and-food-database/02-03-PLAN.md"
  - ".planning/phases/02-tracker-data-and-food-database/02-03-SUMMARY.md"
  - ".planning/phases/02-tracker-data-and-food-database/02-04-PLAN.md"
  - ".planning/phases/02-tracker-data-and-food-database/02-04-SUMMARY.md"
  - ".planning/phases/02-tracker-data-and-food-database/02-05-PLAN.md"
  - ".planning/phases/02-tracker-data-and-food-database/02-05-SUMMARY.md"
  - ".planning/phases/02-tracker-data-and-food-database/02-06-PLAN.md"
  - ".planning/phases/02-tracker-data-and-food-database/02-06-SUMMARY.md"
  - ".planning/phases/02-tracker-data-and-food-database/02-07-PLAN.md"
  - ".planning/phases/02-tracker-data-and-food-database/02-07-SUMMARY.md"
  - "app/src/foods/mod.rs"
  - "app/src/nutrition.rs"
  - "app/src/tracker/journal.rs"
  - "desktop/src-tauri/src/foods.rs"
  - "desktop/src-tauri/src/settings.rs"
  - "desktop/src/lib/FoodSearch.svelte"
covered_digest: "v4:sha256:51245ce1c48b1ac468e5882554478269ecb72f9bb8e03deafd89de31f3d92bba"
behavior_unverified: 0
overrides_applied: 0
gaps:
  - truth: "TRK-03: a nutrient a food does not report shows as unknown and is never counted as zero (holds for food search, detail, My Foods and the diary shapes; does not hold for recipe totals)"
    status: partial
    reason: "nutrition::calculate sums a database food's per-100 g values as plain f32, where a blank TSV cell is stored as 0.0, and a My Food goes through Nutrients::to_nutrition, which maps unknown to 0.0 (nutrition.rs:955, model.rs:257). So an unknown fiber, sugar or sodium is summed as 0 into Recipe.nutrition. The owner decided on 2026-11-15 (STATE.md) to carry unknown through recipe totals in a new plan 02-08. That plan has not been written or executed. No later roadmap phase covers it, so it can't be deferred."
    artifacts:
      - path: "app/src/nutrition.rs"
        issue: "calculate() builds a plain-f32 Nutrition total; DbFood.per100 holds 0.0 for blank cells and the known mask is ignored in the sum (line 955 comment: 'unknown counts as 0 in recipe estimates, as before')"
      - path: "app/src/model.rs"
        issue: "Recipe.nutrition is Option<Nutrition> with plain f32 fields; Nutrients::plus (unknown-preserving sum) exists and is tested but calculate does not use it"
    missing:
      - "Plan 02-08: carry unknown through recipe totals (an unknown fiber, sugar or sodium is never summed as 0); change Recipe.nutrition and what reads it, with a library format or serde-default decision and a snapshot before estimates are rewritten"
      - "Tests: a recipe with one line missing fiber shows fiber unknown; a reported 0 stays 0"
human_verification:
  - test: "Foods page, live search: type 'chiken brest', press Enter, type 150"
    expected: "Plain chicken breast opens, Amount is focused and selected, kcal and macros show, unknown values show a dash"
    why_human: "Focus and keyboard behaviour in the running webview (02-06 Not checked)"
  - test: "Search Online with 'greek yogurt' (button and Ctrl+Enter), with no network traffic while typing"
    expected: "Open Food Facts rows join with the Open Food Facts tag and the status says how many were added. This is the first live check of the response shape and of the 8 per minute limit"
    why_human: "The live service was never called; parse_hits is only tested on fixtures"
  - test: "Press Search Online nine times in a minute, then turn the network off and press it again"
    expected: "Ninth press shows 'Online search ready in N s' counting down, keeps focus and is not read out each second. Offline shows the amber 'Online results unavailable' line and local results stay"
    why_human: "Timing, focus and live-region behaviour need the running app"
  - test: "Change the unit from g to oz and cup, press Use grams, flip Metric / US"
    expected: "Weight stays the same, the amount is the crate's rounded value, and the switch only reorders the list"
    why_human: "The page behaviour (not the crate maths) was never seen in the running app; includes the WR-05 fix (toggle during load)"
  - test: "Windows 720, 900 and 1180 px, light and dark"
    expected: "Below 1100 px the detail opens as a dialog and focus returns to the row. At 1180 px it is the side panel. Search Online button and the results column are not squeezed (UI review flagged the 1100 px breakpoint ignoring the 244 px sidebar)"
    why_human: "Layout; the UI review (02-UI-REVIEW.md, 16/24) is advisory and was code-only"
  - test: "Foods, empty box, Add a Food, Save Food with nothing typed; then Name 'Test whey', serving 31 g, Calories 120, save"
    expected: "Focus lands on Name with 'Give this food a name.'; the saved food appears in search tagged My Food with a dash for every blank nutrient. Use --data-dir on a copy"
    why_human: "Focus, aria-invalid wiring and visible output (02-07 Not checked)"
  - test: "Edit a My Food, type in Protein, press Esc; Delete Food; save a second food with the same name"
    expected: "'Discard changes?' opens with Keep Editing focused; delete confirmation text shows; a second food with an existing name is refused (CR-01 fix)"
    why_human: "Dialog stacking and focus; CR-01 is marked 'fixed (needs human check)' in 02-REVIEW-DISPOSITION.md"
  - test: "Open a food, change the amount to a long decimal and check kcal against the typed amount"
    expected: "Calories come from the amount as typed, not the rounded amount (CR-02 fix)"
    why_human: "Marked 'fixed (needs human check)' in 02-REVIEW-DISPOSITION.md"
  - test: "Settings: Back Up Now with a diary month present, then Restore the backup and an older backup without a diary, on a copy of the data folder"
    expected: "Restore dialog shows Recipes only (preselected) and Everything only for a backup with a diary; an older backup shows the single confirm with the 'made before the food diary existed' line; rows show 'diary included'; the sync tab says 'Stays on this PC'. After Everything, journal\\history\\restore-<stamp> holds the old files. A failed library save leaves the diary alone (WR-04 fix)"
    why_human: "Restore dialog layout, radio focus order and copy placement were never seen in the app (02-02 Not checked). WR-04 is marked 'fixed (needs human check)'"
  - test: "'Getting the food list ready...' line (needs a slow first search) and the Retry Search error block"
    expected: "Both show as the contract says; these two plan truths are tagged verification: backstop, so they need a human"
    why_human: "Needs a slow first search or an induced failure; never exercised"
  - test: "Install and shortcut (STATE.md pending todo): uninstall the old Tauri build, build and install the new one, repoint the shortcut before the new build opens the real data folder"
    expected: "No pre-Phase-1 exe can open the real format-2 library (CONTEXT D-16). The real library.json is still format 1 today"
    why_human: "Owner action on the machine, not code"
---

# Phase 2: Tracker Data and Food Database Verification Report

**Phase Goal:** The tracker has a safe place to keep its data and an offline food database the user can search. Storage, dates and nutrient rules are settled before any diary data exists.
**Verified:** 2026-11-15
**Status:** gaps_found (one requirement, TRK-03, is only partly met; known and decided by the owner, closing plan 02-08 not yet written)
**Re-verification:** No, initial verification

## Test and check runs (run by the verifier, not taken from SUMMARY)

| Command | Result |
|---------|--------|
| `cargo test -j 2 --all-targets` in `app/` | 130 passed, 0 failed, 2 ignored (exit 0) |
| `cargo test -j 2 --all-targets` in `desktop/src-tauri/` | 31 passed, 0 failed (exit 0) |
| `npm run check` in `desktop/` | svelte-check and tsc: 0 errors, 0 warnings, 123 files |

These match the disposition file (130 and 31 tests, 0 check errors). Nothing was launched.

## Goal Achievement

### Roadmap success criteria

| # | Criterion | Status | Evidence |
|---|-----------|--------|----------|
| 1 | Offline search of about 18k foods, typo "chiken brest" near the top; Search Online adds OFF results; nothing sent while typing; offline says so | VERIFIED in code and tests; live service unverified | `app/data/foods.tsv` has 18,387 rows: F 323, S 7,027, C 5,757, N 5,280 (all above the plan minimums). `foods::tests::search_golden_queries` and `typo_reaches_clean_query_food` (mod.rs:500-515) check the top 5 for "chiken brest" and four other typos. `search_is_fast` (mod.rs:730) enforces the median limit. `api.offSearch` has one caller, `searchOnline` in FoodSearch.svelte:97; the three `$effect`s call only `searchFoods`. Command tests assert statuses "offline", "limited", "wait" with local results still returned (foods.rs:252,262). Live OFF call goes to human check |
| 2 | Pick a food, choose an amount in only supported units, see calories and macros; an unreported nutrient shows "–" not 0 | VERIFIED for food search and detail | `foods::portions` lists units only where data exists (test `a volume unit is never offered without density`, plus the 02-04 unit tests). FoodSearch.svelte:164 and FoodDetail.svelte:98 render an `aria-hidden` dash plus a visually hidden "not reported" for null. `DbFood::nutrients()` returns `None` for a blank cell; `search` test `rows_carry_tags_basis_and_unknowns` checks a macro-less food shows None. Recipe totals are the open gap below |
| 3 | Create a custom food by hand and find it in search | VERIFIED | FoodForm.svelte, `save_my_food` runs `foods::check_food` before `mutate` (settings.rs:420) and `check_my_food_name` inside `mutate` (CR-01 fix). Test `food_commands_read_my_foods_without_saving` finds a My Food by search. Blank box is not seeded with 0 (FoodForm.svelte:31 notes only the three plain numbers default to 0) |
| 4 | Backup includes tracker files; restore offers recipes only or everything; a pre-milestone backup still restores; sync settings say diary stays on this PC | VERIFIED | `backup_into` (settings.rs:157,160) writes the bundle to the backups folder and `None` to the sync folder. Tests: `sync_folder_backup_has_no_journal` (sentinel string absent from the sync copy), `restore_everything_copies_journal_first`, `restore_recipes_only_leaves_the_diary`, the pre-milestone test at settings.rs:700 (journal files byte-identical, "everything" asked), `bad_diary_in_backup_changes_nothing` (key `../../x` and newer format refused), `a_failed_library_save_leaves_the_diary_alone` (WR-04). SettingsPage.svelte has "Stays on this PC" (line 123), "diary included" (257) and the pre-diary sentence (280) |
| 5 | Tracker data in its own month files and profile file, saved atomically; damaged file kept aside; local-date day keys; crate tests for 23:30 and DST | VERIFIED | `journal.rs` (JOURNAL_FORMAT 1) with `month_file_round_trip_and_bak`, `damaged_month_is_quarantined_not_rotated`, `damaged_month_with_good_bak_recovers`, `damage_found_at_save_is_copied_first`, `newer_month_is_not_rewritten`, `profile_follows_the_same_rules`, `a_month_that_would_not_read_back_is_not_written`. `day.rs` `local_day` takes an explicit UTC offset; tests `day_23_30_files_on_the_local_day` and `day_across_dst_forward_and_back`. `grep model::today tracker/` finds only the comment forbidding it. `mutate_journal` (lib.rs:384) locks, runs the closure, calls `save_dirty`, and never saves the library. No screen writes diary entries yet |

### Plan must-haves (spot-checked against code, not SUMMARY)

| Must-have | Status | Evidence |
|-----------|--------|----------|
| 02-01 `Nutrients` seven `Option<f32>`, unknown omitted, sums stay unknown | VERIFIED | `model.rs:235-245` (`scaled`, `plus`); test `nutrients_unknown_is_omitted_and_sums_stay_unknown` |
| 02-01 `LIBRARY_FORMAT` 2 with snapshot before upgrade | VERIFIED | `model.rs:10`; 02-01 tests `format1_library_loads_as_format2`, failed-snapshot test (in the 130 passing) |
| 02-03 foods.tsv blanks, FNDDS and macro-less foods out of the estimator | VERIFIED | `in_estimator` (nutrition.rs:146); tests `fndds_never_matches_recipe_lines`, `incomplete_foods_never_match_recipe_lines`, `tsv_row_blank_is_unknown_zero_is_zero` |
| 02-03 `ESTIMATOR_VERSION` 3, estimates rewritten only after snapshot | VERIFIED | `failed_snapshot_keeps_the_old_estimates` in the desktop run |
| 02-04 one ranked list, My Food wins ties, 50 cap, empty query lists My Foods | VERIFIED | tests `my_foods_win_ties_and_empty_query_lists_them`, `results_are_capped_at_50`, `cached_online_foods_are_found` |
| 02-05 rate limit enforced by the command, not the button | VERIFIED | foods.rs:160 returns "wait" before any request; test at foods.rs:252-262 |
| 02-05 contact address only in `foods/off.rs` | VERIFIED (acceptable) | Hard-coded for testing; release blocker already logged in STATE.md |
| 02-06 Foods route and sidebar row | VERIFIED | App.svelte:461-462, Sidebar.svelte:22 |
| 02-06 `verification: backstop` truths (300 ms preparing line, narrow window) | PRESENT, behaviour not exercised | Routed to human verification above (not counted as verified evidence) |
| 02-07 My Foods out of Settings | VERIFIED by SUMMARY and grep of `FoodsPage`; not re-grepped for every Settings symbol | Low risk; part of the human Settings check |

### Gap: TRK-03

**Truth:** "A nutrient a food does not report shows as unknown ('–') and is never counted as zero."

- The display path is correct (rows, detail, My Foods form, diary shapes).
- The recipe path is not. `nutrition::calculate` reads database foods as plain `f32` per-100 g values (a blank cell becomes 0.0) and My Foods through `to_nutrition()` (unknown becomes 0.0), then sums with `Nutrition::add_scaled`. The code comment at nutrition.rs:955 says so ("unknown counts as 0 in recipe estimates, as before"). Foods missing protein, fat or carbs are kept out of the estimator (so macros are safe), but an unknown fiber, sugar or sodium is still summed as 0 into `Recipe.nutrition`.
- `Nutrients::plus` already carries unknown and is tested, so the shape for the fix exists; the recipe calculation just doesn't use it.
- The owner decision in STATE.md (2026-11-15) names this and says Phase 2 cannot pass TRK-03 until plan 02-08 lands. There is no 02-08 plan on disk and no later roadmap phase that covers it, so I am not moving it to `deferred`.

This is a BLOCKER for the TRK-03 line only. The phase goal (safe storage, offline searchable food database, settled dates and nutrient rules before diary data) is met in everything the user can do in this phase except that recipe nutrition totals still hide an unknown as 0.

### Requirements Coverage

| Requirement | Source plan(s) | Status | Evidence |
|-------------|----------------|--------|----------|
| TRK-01 | 02-01 | SATISFIED | journal month files and profile, atomic save, quarantine and format guard, tests listed under criterion 5 |
| TRK-02 | 02-01 | SATISFIED | `local_day`, `Day::parse`, 23:30 and DST tests; no use of `model::today()` in tracker code |
| TRK-03 | 02-01, 02-03, 02-04, 02-06, 02-07 | PARTIAL (gap) | satisfied for food data, search, detail, forms; not for recipe totals. Needs plan 02-08 |
| TRK-05 | 02-02 | SATISFIED for this phase | backup and restore carry diary months and profile.json; older backups restore. Exercise and body records are Phase 4's to add, as noted in ROADMAP Phase 4 and STATE.md (owner-accepted scope) |
| FOOD-01 | 02-03, 02-04 | SATISFIED | 18,387 foods, ranked typo-tolerant search tests |
| FOOD-02 | 02-05, 02-06 | SATISFIED in code; live service in human check | on-demand `off_search`, limiter, offline and limited states, cache |
| FOOD-04 | 02-04, 02-06 | SATISFIED | units only where data exists; crate-owned conversion and rounding |
| FOOD-05 | 02-01, 02-07 | SATISFIED | Add a Food form and `save_my_food` with `check_food` |
| PRIV-01 | 02-02 | SATISFIED | sync copy is library-only (tested with a sentinel); Settings says "Stays on this PC" |

All nine IDs in the phase's requirement list appear in at least one plan's `requirements` frontmatter or its plan text. No orphaned requirement: REQUIREMENTS.md maps exactly these nine to Phase 2 (TRK-04 and FOOD-03 map to Phase 3). REQUIREMENTS.md still shows TRK-01, TRK-02, TRK-03 and TRK-05 as Pending checkboxes; update those once the gap is closed (TRK-01, TRK-02, TRK-05 can be ticked now).

### Anti-Patterns Found

| File | Pattern | Severity | Impact |
|------|---------|----------|--------|
| `app/src/nutrition.rs:955` | unknown My Food value summed as 0 (documented) | Blocker for TRK-03 only | Recipe totals; closed by 02-08 |
| Phase 2 source files | `TBD`, `FIXME`, `XXX` markers | none found by the review disposition; the OFF contact address carries a `shortcut:` comment | Release blocker tracked in STATE.md, not a debt marker |
| Open review items IN-01 to IN-04 | build_foods.py claims SHA-256 checks it does not run; `in_estimator` ignores the calorie bit; a product listed twice; stale `.bak` after restore, failed snapshot can write format 1 | Info | Recorded as open in `02-REVIEW-DISPOSITION.md`; no row affected today |
| UI review (16/24) | breakpoint ignores the sidebar, off-scale type and spacing, duplicated hard-coded button colours | Warning, advisory | Handled as advisory by the owner; layout part is on the human list |

### Behavioral spot-checks

Ran the two test suites and the Svelte check above. No servers started, no app launched. Live Open Food Facts, focus, countdown and responsive layout were not run and are in `human_verification`.

### Probe execution

Step 7c: SKIPPED. No probe scripts exist under `scripts/` and none are declared by the plans.

### Deferred items

None. TRK-03's recipe-total work is not named in any later roadmap phase.

### Gaps Summary

One gap blocks a clean pass: recipe nutrition totals still count an unreported fiber, sugar or sodium as 0, which breaks the literal wording of TRK-03. The owner already knows and chose plan 02-08 to fix it. Everything else in the phase goal is built, wired and tested: tracker storage with quarantine and local day keys, backup and restore with the diary kept off the sync folder, the 18,387-food offline table, typo-tolerant ranked search, on-demand rate-limited Open Food Facts search with offline states, unit-aware amounts, and the My Food form. The tests the verifier ran all pass. Several UI behaviours and the live Open Food Facts call can only be checked in the running app and are listed above, together with the three review fixes marked "needs human check" (CR-01, CR-02, WR-04).

Next step: plan and run 02-08 (`/gsd-plan-phase 2 --gaps`), then re-verify TRK-03; run the human checks on a copy of the data folder with `--data-dir`.

---

_Verified: 2026-11-15_
_Verifier: Claude (gsd-verifier)_
