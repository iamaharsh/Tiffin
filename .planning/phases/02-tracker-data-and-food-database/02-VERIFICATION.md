---
phase: 02-tracker-data-and-food-database
verified: 2026-11-15T16:00:00Z
status: human_needed
score: 5/5 roadmap criteria verified in code and tests; 9/9 requirement IDs satisfied in code (TRK-03 gap closed by 02-08)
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
  - "app/src/foods/mod.rs"
  - "app/src/health.rs"
  - "app/src/importer.rs"
  - "app/src/model.rs"
  - "app/src/nutrition.rs"
  - "app/src/selftest.rs"
  - "app/src/tracker/journal.rs"
  - "desktop/src-tauri/src/foods.rs"
  - "desktop/src-tauri/src/lib.rs"
  - "desktop/src-tauri/src/settings.rs"
  - "desktop/src/lib/FoodSearch.svelte"
  - "desktop/src/lib/RecipeDetail.svelte"
  - "desktop/src/lib/api.ts"
covered_digest: "v4:sha256:2b35dc7b65756eeb60aa75094d2d790916328f3589d66dd3b87268aae558ce2d"
behavior_unverified: 0
overrides_applied: 0
re_verification:
  previous_status: gaps_found
  previous_score: "5/5 roadmap criteria, 8/9 requirement IDs (TRK-03 partial)"
  gaps_closed:
    - "TRK-03: recipe totals counted an unreported fiber, sugar or sodium (and unknown My Food values) as 0"
  gaps_remaining: []
  regressions: []
advisory:
  - finding: "08-WR-01: a My Food with serving_g <= 0 is counted as a known zero for its reported values (reachable only through a hand-edited or damaged library.json)"
    category: other
    reason: "Unreported values stay unknown on that path, so TRK-03's wording holds; reported values become a counted 0. One-line fix: return None from grams_mine when serving_g is not > 0, plus a test"
    evidence_status: "confirmed by reading nutrition.rs:954 and :890-909; no failing test exists"
  - finding: "08-WR-02: saving the recipe nutrition form with every box blank stores an all-unknown hand-typed value that exports an empty tracker row"
    category: other
    reason: "Each blank box is correct under the unknown rule; the all-blank combination is a UX edge. Recoverable with Use Calculated"
    evidence_status: "reviewer read; not tested"
  - finding: "08-WR-03: page-imported nutrition is schema.org per serving but stored as the recipe total (pre-existing, not introduced by 02-08)"
    category: other
    reason: "Outside TRK-03; present before 02-08. Worth its own fix"
    evidence_status: "reviewer read; not tested"
human_verification:
  - test: "02-08 recipe page, on a --data-dir copy: open a recipe with 'chicken breast' (fiber and sugar blank in the database)"
    expected: "Fiber and Sugar show a dash (screen reader hears 'not reported') with no unit after it; Calories, Protein, Carbs, Fat, Sodium show numbers; the macro bar is drawn when protein, carbs and fat are all known and left out when one is unknown. Then Edit, clear Fiber, Save: Fiber shows a dash (saved as unknown, not 0). Use Calculated restores the estimate"
    why_human: "Rendering, screen-reader text and the edit-form behaviour were only type-checked and grep-checked (02-08 SUMMARY 'Not run')"
  - test: "Foods page, live search: type 'chiken brest', press Enter, type 150"
    expected: "Plain chicken breast opens, Amount is focused and selected, kcal and macros show, unknown values show a dash"
    why_human: "Focus and keyboard behaviour in the running webview (02-06 Not checked)"
  - test: "Search Online with 'greek yogurt' (button and Ctrl+Enter), with no network traffic while typing"
    expected: "Open Food Facts rows join with the Open Food Facts tag and the status says how many were added. First live check of the response shape and of the 8 per minute limit"
    why_human: "The live service was never called; parse_hits is only tested on fixtures"
  - test: "Press Search Online nine times in a minute, then turn the network off and press it again"
    expected: "Ninth press shows 'Online search ready in N s' counting down, keeps focus and is not read out each second. Offline shows the amber 'Online results unavailable' line and local results stay"
    why_human: "Timing, focus and live-region behaviour need the running app"
  - test: "Change the unit from g to oz and cup, press Use grams, flip Metric / US"
    expected: "Weight stays the same, the amount is the crate's rounded value, and the switch only reorders the list (includes the WR-05 fix)"
    why_human: "Page behaviour (not the crate maths) was never seen in the running app"
  - test: "Windows 720, 900 and 1180 px, light and dark"
    expected: "Below 1100 px the detail opens as a dialog and focus returns to the row. At 1180 px it is the side panel. The Search Online button and results column are not squeezed (UI review flagged the 1100 px breakpoint ignoring the 244 px sidebar)"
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
  - test: "Install and shortcut (STATE.md pending todo, T-02-32): uninstall the old Tauri build, build and install the new one, repoint the shortcut before the new build opens the real data folder"
    expected: "No pre-Phase-1 exe can open the real format-2 library (CONTEXT D-16). The pre-Phase-1 exe has no newer-format guard and would re-save the library with every unknown recipe and My Food value written as 0. The real library.json is still format 1 today"
    why_human: "Owner action on the machine, not code. Now matters more, because 02-08 writes unknown recipe nutrients into format 2"
---

# Phase 2: Tracker Data and Food Database Verification Report

**Phase Goal:** The tracker has a safe place to keep its data and an offline food database the user can search. Storage, dates and nutrient rules are settled before any diary data exists.
**Verified:** 2026-11-15
**Status:** human_needed (no code gaps; the checks left are things only a person can see in the running app)
**Re-verification:** Yes, after gap closure plan 02-08 (commits 33dc779, ab4aae8)

## Test and check runs (run by the verifier, not taken from SUMMARY)

| Command | Result |
|---------|--------|
| `cargo test -j 2 --all-targets` in `app/` | 137 passed, 0 failed, 2 ignored |
| `cargo test -j 2 --all-targets` in `desktop/src-tauri/` | 32 passed, 0 failed |
| `npm run check` in `desktop/` | svelte-check and tsc: 123 files, 0 errors, 0 warnings |

Up from 130 and 31 in the first verification; the extra tests are the 02-08 ones. Nothing was launched. Step 7c (probes) skipped: none exist or are declared.

## TRK-03 gap: re-checked in full

The gap was "recipe totals sum an unreported nutrient as 0". Evidence in the code now:

| Check | Evidence | Status |
|-------|----------|--------|
| Stored type carries unknown | `Recipe.nutrition: Option<Nutrients>` (model.rs:282). `Nutrients` is seven `Option<f32>`, each skipped on write when `None` | VERIFIED |
| The plain-f32 `Nutrition` type and the unknown-to-zero bridge are gone | grep of both crates and `desktop/src` for `struct Nutrition`, `to_nutrition`, `add_scaled`: no hits | VERIFIED |
| `calculate` sums with the unknown-preserving `plus` | nutrition.rs:940 starts at `Nutrients::ZERO`; :955 My Food through `per_serving.scaled(k)`; :962 database food through `nutrients()` (None where the known bit is clear); :976 `res.total.plus(...)`. `plus` returns `None` when either side is `None` (model.rs:219) | VERIFIED |
| Nothing counted gives unknown, not 0 | nutrition.rs:991-993 resets the total to `Nutrients::default()`; test `no_matched_lines_is_unknown_not_zero` | VERIFIED |
| Reported 0 stays 0 | test `reported_zero_stays_zero_in_recipe_totals` (butter and eggs: fiber `Some(0.0)`) | VERIFIED |
| Unknown fiber and sugar stay unknown | test `unknown_fiber_stays_unknown_in_recipe_totals` (200 g chicken breast with butter: fiber and sugar `None`, calories, protein, fat, sodium above 0) | VERIFIED |
| Old libraries load unchanged | `model::tests::old_plain_recipe_nutrition_loads_as_known` and desktop `old_library_nutrition_loads_and_hand_typed_stays`: a plain stored 0 loads as `Some(0.0)`. `LIBRARY_FORMAT` stays 2 (model.rs:12), as the plan decided and rated | VERIFIED |
| Hand-typed nutrition never recomputed | `refresh_estimates` and `load_state` filter on `!nutrition_edited` (nutrition.rs:1016); `set_nutrition` goes through `hand_typed` (blank is unknown, typed 0 is 0, negative is 0, non-finite is unknown; test `hand_typed_keeps_blank_unknown_and_zero_zero`) | VERIFIED |
| Estimate rewrite only after the snapshot | `ESTIMATOR_VERSION` 4 (nutrition.rs:23); desktop test `failed_snapshot_keeps_the_old_estimates` passes | VERIFIED |
| Export and page import | health.rs `cell` returns an empty string for `None`; test `export_leaves_unknown_values_blank` (empty Fiber cell, `0.0` Sugars kept). Importer: `page_nutrition_leaves_missing_values_unknown` | VERIFIED |
| Recipe page shows a dash | RecipeDetail.svelte:125 `val` snippet (`aria-hidden` dash plus `.sr` "not reported"); used for calories, macros, Fiber, Sugar, Sodium; unit shown only when known; macro bar only when all three macros are known (`macrosKnown`); edit form note "Empty means unknown, not zero". Type and svelte-check pass | VERIFIED in code; rendering is a human check |
| Wire types agree | `Detail.per_serving: Nutrients` in lib.rs:200 and api.ts:35; `setNutrition(id, perServing: Nutrients \| null)` | VERIFIED |

**Verdict on TRK-03: satisfied in code and tests for food search, detail, My Foods, the diary shapes, and now recipe totals.**

### 08-WR-01 judged explicitly: My Food with serving_g <= 0

Reading nutrition.rs:954-955 and :890-909 confirms the review. With `serving_g <= 0`, `k = 0.0`, so `per_serving.scaled(0.0)` turns every **reported** value into `Some(0.0)`. `grams_mine` returns `Some(q * 0.0)` for a count or serving unit, so the line is counted and adds known zeros. Values the label did **not** report stay `None` (`scaled` keeps `None`), so they stay unknown in the total.

How it bears on TRK-03 ("a nutrient a food does not report ... is never counted as zero"):

- The literal rule holds on this path: an unreported nutrient is never turned into 0. The wrong zero is on values the food does report, when the serving weight is missing.
- Reachability is narrow. The Add a Food form (`check_food`, foods/mod.rs:414), the inbox (`inbox.rs:167`) and the old egui form (`myfoods.rs:179`, in the baseline commit) all refuse `serving_g <= 0`. Only a hand-edited or damaged `library.json` can hold such a My Food. The foods page already treats it correctly (`valid_g`, `my_per100` returns unknown).
- It is a real data-quality hole, and the fix is one line (`if !(f.serving_g > 0.0) { return None; }` at the top of `grams_mine`, plus one test). It is not a must-have failure, so I record it as an advisory WARNING, not a gap. I recommend taking the fix as a quick follow-up. Phase 3 will read recipes as foods, which is the point where a confident wrong "0 kcal" line matters more.

## Goal Achievement: regression spot-check of 02-01 to 02-07

All 137 and 32 tests pass, including every test name cited in the first report. Re-grepped the specific anchors rather than trusting the count:

| Area | Re-check | Status |
|------|----------|--------|
| Tracker storage (TRK-01) | `journal.rs` tests present and passing: month round trip, quarantine of a damaged month, newer-format guard, profile rules | VERIFIED, no regression |
| Local days (TRK-02) | `day.rs` tests `day_23_30_files_on_the_local_day`, `day_across_dst_forward_and_back`; no `model::today` use in `tracker/` | VERIFIED |
| Backup and sync (TRK-05, PRIV-01) | `sync_folder_backup_has_no_journal`, `restore_everything_copies_journal_first`, `restore_recipes_only_leaves_the_diary`, `a_failed_library_save_leaves_the_diary_alone` all pass | VERIFIED |
| Food database and search (FOOD-01) | `search_golden_queries`, `typo_reaches_clean_query_food`, `search_is_fast`, `in_estimator` filter intact | VERIFIED |
| Online search (FOOD-02) | command tests for "offline", "limited", "wait" pass | VERIFIED in code; live service is a human check |
| Units (FOOD-04), My Food form (FOOD-05) | foods tests pass (`check_food` problem fields, units only where data exists) | VERIFIED |

### Roadmap success criteria

| # | Criterion | Status |
|---|-----------|--------|
| 1 | Offline typo-tolerant search, Search Online on demand, offline says so | VERIFIED in code and tests; live OFF call is a human check |
| 2 | Amount in supported units, calories and macros, unreported nutrient shown as dash | VERIFIED, now also for recipe totals |
| 3 | Create a custom food and find it in search | VERIFIED |
| 4 | Backup includes tracker files; restore offers recipes only or everything; pre-milestone backup restores; sync says diary stays on this PC | VERIFIED |
| 5 | Tracker data in own month and profile files, atomic, damaged files kept aside, local-date keys, 23:30 and DST tests | VERIFIED |

### Requirements Coverage

| Requirement | Source plans | Status | Evidence |
|-------------|--------------|--------|----------|
| TRK-01 | 02-01 | SATISFIED | journal files, atomic save, quarantine |
| TRK-02 | 02-01 | SATISFIED | `local_day`, 23:30 and DST tests |
| TRK-03 | 02-01, 02-03, 02-04, 02-06, 02-07, 02-08 | SATISFIED (gap closed by 02-08) | table above; one advisory edge (08-WR-01) |
| TRK-05 | 02-02 | SATISFIED for this phase | backup and restore carry diary months and profile; exercise and body records are Phase 4's to add (owner-accepted scope) |
| FOOD-01 | 02-03, 02-04, 02-05, 02-06 | SATISFIED | 18,387 foods, ranked typo-tolerant search tests |
| FOOD-02 | 02-05, 02-06, 02-07 | SATISFIED in code; live service in human check | |
| FOOD-04 | 02-04, 02-05, 02-06 | SATISFIED | |
| FOOD-05 | 02-01, 02-07 | SATISFIED | |
| PRIV-01 | 02-02 | SATISFIED | sync copy is library-only (sentinel test); Settings says "Stays on this PC" |

All nine IDs appear in at least one plan's `requirements` frontmatter. No orphans: REQUIREMENTS.md maps exactly these nine to Phase 2 (TRK-04 and FOOD-03 map to Phase 3).

**Bookkeeping for the orchestrator:** REQUIREMENTS.md shows TRK-03 as `[x]` / Complete, but TRK-01, TRK-02, TRK-05, FOOD-01, FOOD-02, FOOD-04, FOOD-05 and PRIV-01 are still unchecked, with the traceability table at Pending or "Gaps Found". Tick them when the human checks are accepted.

### Anti-Patterns Found

| File | Line | Pattern | Severity | Impact |
|------|------|---------|----------|--------|
| `app/src/nutrition.rs` | 954 | My Food with `serving_g <= 0` counted as a known zero (08-WR-01) | Warning (advisory) | Hand-edited or damaged library only; reported values zeroed, unreported stay unknown |
| `desktop/src-tauri/src/lib.rs` | 520-524 | All-blank nutrition form saved as all-unknown hand-typed value (08-WR-02) | Warning (advisory) | UX edge; empty tracker export row; recoverable |
| `app/src/importer.rs` | 552-565 | Page nutrition per serving stored as total (08-WR-03, pre-existing) | Warning (advisory) | Outside TRK-03 |
| `app/src/storage.rs` | 454 | Same-second snapshot name can overwrite the upgrade snapshot (08-IN-01) | Info | No nutrition value lost |
| `app/src/nutrition.rs` | 148 | `in_estimator` ignores the calorie bit (08-IN-02) | Info | No pool food has blank calories today |
| `app/src/importer.rs` | 505 | Page numbers: thousands separator, no upper bound (08-IN-03) | Info | Pre-existing |

`TBD`, `FIXME`, `XXX` markers in the changed files: none. All 08-* findings are open in `02-REVIEW-DISPOSITION.md`; none breaks a must-have. Debt marker gate: clear. Earlier open items IN-01 to IN-04 (first review) and the UI review (16/24) remain advisory.

### Accepted, flagged limitation (from the plan, not a gap)

A recipe imported from a web page before 02-08 keeps the 0 the old importer stored for a value the page did not give. It is `nutrition_edited`, so it is never re-estimated and stored values are never reinterpreted on load (data safety). Recovery is "Use Calculated" or importing the page again as a new recipe.

### Deferred Items

None.

### Human Verification Required

The items are listed in the frontmatter `human_verification` block (12 items). The new one is the 02-08 recipe-page check; the other 11 are carried forward from the first report and are still unverified. Run them on a copy of the data folder with `--data-dir`.

### Gaps Summary

No gaps. TRK-03 for recipe totals is closed: the stored type, the sum, the old-file load, the estimate rewrite, the export, the import and the recipe page all carry unknown, and the tests that prove it pass. The phase goal (safe tracker storage, offline searchable food database, dates and nutrient rules settled before diary data) is achieved in code. The status is `human_needed` because the running-app checks (focus, layout, live Open Food Facts, the 02-08 dash display and three review fixes marked "needs human check") have never been done, and the install/shortcut step is still the owner's.

Suggested follow-up, not blocking: fix 08-WR-01 (one line plus a test) before Phase 3.

---

_Verified: 2026-11-15_
_Verifier: Claude (gsd-verifier)_
