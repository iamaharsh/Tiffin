---
phase: 02-tracker-data-and-food-database
verified: 2026-11-17T12:00:00Z
status: passed
score: 5/5 roadmap criteria verified; 9/9 requirement IDs satisfied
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
  - ".planning/phases/02-tracker-data-and-food-database/02-08-PLAN.md"
  - ".planning/phases/02-tracker-data-and-food-database/02-08-SUMMARY.md"
  - "app/data/foods.tsv"
  - "app/src/foods/mod.rs"
  - "app/src/foods/off.rs"
  - "app/src/foods/portions.rs"
  - "app/src/health.rs"
  - "app/src/importer.rs"
  - "app/src/model.rs"
  - "app/src/nutrition.rs"
  - "app/src/selftest.rs"
  - "app/src/storage.rs"
  - "app/src/tracker/day.rs"
  - "app/src/tracker/journal.rs"
  - "desktop/src-tauri/src/foods.rs"
  - "desktop/src-tauri/src/lib.rs"
  - "desktop/src-tauri/src/settings.rs"
  - "desktop/src-tauri/tauri.conf.json"
  - "desktop/src/lib/FoodDetail.svelte"
  - "desktop/src/lib/FoodForm.svelte"
  - "desktop/src/lib/FoodSearch.svelte"
  - "desktop/src/lib/FoodsPage.svelte"
  - "desktop/src/lib/RecipeDetail.svelte"
  - "desktop/src/lib/SettingsPage.svelte"
  - "desktop/src/lib/api.ts"
  - "desktop/src/main.ts"
covered_digest: "v4:sha256:12aa62b22d1daafe7a1a1cf1ced93692197de7350badc8124c8de38aa63b0a9d"
behavior_unverified: 0
overrides_applied: 0
re_verification:
  previous_status: human_needed
  previous_score: "5/5 roadmap criteria, 9/9 requirement IDs; 12 human items pending"
  gaps_closed:
    - "UAT test 8: a second My Food with a taken name now shows a warning under Name in the form (02.1-01, commit 0e909c0)"
    - "UAT test 11 / G-02-11: window no longer shows see-through while loading (visible:false, shown after mount)"
  gaps_remaining: []
  regressions: []
advisory:
  - finding: "08-WR-01: a My Food with serving_g <= 0 is counted as a known zero for its reported values (only a hand-edited or damaged library.json can hold one)"
    category: other
    reason: "Unreported values stay unknown, so TRK-03's wording holds. One-line fix in grams_mine plus a test; worth taking before Phase 3 reads recipes as foods"
    evidence_status: "confirmed by code read in the previous verification; open in 02-REVIEW-DISPOSITION.md"
  - finding: "08-WR-02 / 08-WR-03: all-blank nutrition form saved as an all-unknown hand-typed value; page-imported nutrition is per serving but stored as the recipe total (pre-existing)"
    category: other
    reason: "Outside every must-have; recoverable (Use Calculated)"
    evidence_status: "reviewer read; open"
  - finding: "02.1 re-review (02-REVIEW.md): CR-01 judged a false positive (02-REVIEW-DISPOSITION.md); WR-01..03 and IN-01..07 open"
    category: other
    reason: "Concern updater, inbox move, barcode redirects and sidebar code from Phase 02.1, not a Phase 2 must-have"
    evidence_status: "reviewer read; dispositions recorded"
  - finding: "The two plan truths tagged verification: backstop ('Getting the food list ready...' line, Retry Search block) have no explicit pass line in 02-UAT.md. UAT test 11 recorded only the transparent-window issue"
    category: other
    reason: "Both elements exist in FoodSearch.svelte (lines 202, 214-215). The owner closed the UAT as resolved; if a strict backstop reading is wanted, confirm both once in the running app"
    evidence_status: "code presence only"
---

# Phase 2: Tracker Data and Food Database Verification Report

**Phase Goal:** The tracker has a safe place to keep its data and an offline food database the user can search. Storage, dates and nutrient rules are settled before any diary data exists.
**Verified:** 2026-11-17
**Status:** passed
**Re-verification:** Yes. The earlier report went stale because Phase 02.1 changed covered source files. The human checks that report listed are now recorded in 02-UAT.md (status resolved, 10 pass, 2 issues, both closed by 02.1-01).

## Test and check runs

Run by the orchestrator this session and relied on here (no re-run):

| Command | Result |
|---------|--------|
| `cargo test --no-default-features` in `app/` | 152 passed, 0 failed, 2 ignored |
| `cargo test` in `desktop/src-tauri/` | 39 passed |
| `npm run check` in `desktop/` | 0 errors, 0 warnings over 142 files |
| Doctests | could not run (rustdoc missing from the GNU toolchain; environment, not code) |

I confirmed by grep that every test the earlier report cited still exists at its location (day, journal, backup/restore, search, recipe-nutrition and export tests). Step 7c: no probes declared. 02-SECURITY.md: verified, 0 threats open.

## Observable truths (roadmap success criteria)

| # | Criterion | Status | Evidence |
|---|-----------|--------|----------|
| 1 | Offline typo-tolerant search over about 18k foods; Search Online on demand adds Open Food Facts; nothing sent while typing; offline says so | VERIFIED | `app/data/foods.tsv` has 18,392 lines (about 18.3k foods) and is compiled in with `include_str!` (nutrition.rs:153). Tests `search_golden_queries`, `typo_reaches_clean_query_food`, `search_is_fast`. FoodSearch.svelte calls only `searchFoods` on input (line 47) and `offSearch` only from the button and Ctrl+Enter (line 100). UAT 2, 3, 4 pass in the running app, including the 8-per-minute countdown and offline message |
| 2 | Amount in only supported units; calories and macros; unreported nutrient shows a dash | VERIFIED | `portions::units` adds ml, cup and tbsp only with a density and a serving only with its weight (portions.rs). Unknown carried as `Option` through `Nutrients`. UAT 1, 2, 5, 9 pass |
| 3 | Custom food created by hand and found in search | VERIFIED | `check_food`, `save_my_food` (registered lib.rs:867), FoodForm.svelte save path. UAT 7 pass |
| 4 | Backup includes tracker files; restore offers recipes only or everything; pre-milestone backup restores; sync says diary stays on this PC | VERIFIED | `Backup.journal` (storage.rs:660, 797-814), tests `sync_folder_backup_has_no_journal`, `restore_everything_copies_journal_first`, `restore_recipes_only_leaves_the_diary`, `a_failed_library_save_leaves_the_diary_alone` (settings.rs); SettingsPage.svelte:150 "Stays on this PC". UAT 10 pass |
| 5 | Own month and profile files, atomic, damaged file kept aside, local-date keys, 23:30 and DST tests | VERIFIED | `tracker/journal.rs` (Journal, `save_dirty`, `restore_bundle`, newer-format guard shared via `storage::newer_than`), `tracker/day.rs` tests `day_23_30_files_on_the_local_day` and `day_across_dst_forward_and_back`. `LIBRARY_FORMAT` snapshot path in storage.rs:440 |

Score: 5/5.

### Plan truth: recipe totals carry unknown (TRK-03, 02-08)

`Recipe.nutrition` is stored as `Nutrients` (seven `Option<f32>`). Tests present: `unknown_fiber_stays_unknown_in_recipe_totals`, `reported_zero_stays_zero_in_recipe_totals`, `no_matched_lines_is_unknown_not_zero`, `old_plain_recipe_nutrition_loads_as_known`, `old_library_nutrition_loads_and_hand_typed_stays`, `failed_snapshot_keeps_the_old_estimates`, `export_leaves_unknown_values_blank`. VERIFIED; UAT 1 confirmed the dash display and the edit round trip.

### UAT gaps closed by Phase 02.1 (code re-checked)

| Gap | Code evidence | Status |
|-----|---------------|--------|
| Taken My Food name must warn under Name | `foods::NAME_TAKEN`; `preview_of` (desktop foods.rs:149-154) returns it as a `name` problem using `check_my_food_name`; FoodForm.svelte `save()` calls `foodPreview` first, focuses the named field, and only then `saveMyFood`. `save_my_food` re-checks inside `mutate` (settings.rs:413). UAT records resolved; FIX-02 UAT pass in 8b2686e | VERIFIED |
| Opaque window from first frame | tauri.conf.json `"visible": false`; Mica applied in Rust setup (lib.rs:770); window shown after mount with a fallback (lib.rs:747, 778; main.ts:18) | VERIFIED |

## Requirements coverage

All nine IDs appear in at least one plan's `requirements` frontmatter and map to Phase 2 in REQUIREMENTS.md. No orphans (TRK-04 and FOOD-03 map to Phase 3).

| Requirement | Source plans | Status | Evidence |
|-------------|--------------|--------|----------|
| TRK-01 | 02-01 | SATISFIED | journal month and profile files, atomic save, quarantine |
| TRK-02 | 02-01 | SATISFIED | `local_day`, 23:30 and DST tests |
| TRK-03 | 02-01, 02-03, 02-04, 02-06, 02-07, 02-08 | SATISFIED | Option nutrients end to end, recipe totals included |
| TRK-05 | 02-02 | SATISFIED for this phase | backup and restore carry diary months and profile; exercise and body records are Phase 4's (owner-accepted scope) |
| FOOD-01 | 02-03 to 02-06 | SATISFIED | 18.3k foods, ranked typo-tolerant search, UAT 2 |
| FOOD-02 | 02-05 to 02-07 | SATISFIED | on-demand OFF search, limit, offline state; UAT 3 and 4 pass live |
| FOOD-04 | 02-04 to 02-06 | SATISFIED | units only where data exists; UAT 5 |
| FOOD-05 | 02-01, 02-07 | SATISFIED | UAT 7 |
| PRIV-01 | 02-02 | SATISFIED | sync copy has no journal (sentinel test); Settings says so |

**Bookkeeping for the orchestrator:** REQUIREMENTS.md still shows TRK-01, TRK-02, TRK-05, FOOD-01, FOOD-02, FOOD-04, FOOD-05 and PRIV-01 unchecked and the traceability table at Pending or "Gaps Found". Only TRK-03 is ticked. With this verification they can be ticked and set to Complete.

## Anti-patterns

`TBD`, `FIXME`, `XXX` in the covered files: none (debt marker gate clear). The open advisory findings are listed in the frontmatter; none breaks a must-have.

## Deferred items

None.

## Human verification

None outstanding. The 12 items from the earlier report were walked through in 02-UAT.md. Tests 8 and 11 raised issues that Phase 02.1 closed and recorded. One advisory remains (frontmatter): the two backstop-tagged displays have no explicit pass line.

## Gaps summary

No gaps. The tracker storage, local-day rules and unknown-nutrient rule are in place before any diary data exists, and the offline food database is searchable, online-optional and covered by tests and a completed live UAT. The phase goal is achieved.

---

_Verified: 2026-11-17_
_Verifier: Claude (gsd-verifier)_
