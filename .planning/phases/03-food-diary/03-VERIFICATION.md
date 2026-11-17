---
phase: 03-food-diary
verified: 2026-11-17T18:00:00Z
status: human_needed
score: 5/5 must-haves verified
covered_files:
  - ".planning/phases/03-food-diary/03-01-PLAN.md"
  - ".planning/phases/03-food-diary/03-01-SUMMARY.md"
  - ".planning/phases/03-food-diary/03-02-PLAN.md"
  - ".planning/phases/03-food-diary/03-02-SUMMARY.md"
  - ".planning/phases/03-food-diary/03-03-PLAN.md"
  - ".planning/phases/03-food-diary/03-03-SUMMARY.md"
  - ".planning/phases/03-food-diary/03-04-PLAN.md"
  - ".planning/phases/03-food-diary/03-04-SUMMARY.md"
  - ".planning/phases/03-food-diary/03-05-PLAN.md"
  - ".planning/phases/03-food-diary/03-05-SUMMARY.md"
  - "app/src/foods/mod.rs"
  - "app/src/nutrition.rs"
  - "app/src/tracker/diary.rs"
  - "app/src/tracker/journal.rs"
  - "desktop/src-tauri/src/diary.rs"
  - "desktop/src-tauri/src/lib.rs"
  - "desktop/src/App.svelte"
  - "desktop/src/lib/DiaryPage.svelte"
  - "desktop/src/lib/MealsPage.svelte"
  - "desktop/src/lib/api.ts"
covered_digest: "v4:sha256:77415f9433b356610317199ac01fe7b8064c5b22f5967f42c6e8666acda6dda5"
behavior_unverified: 1
overrides_applied: 0
re_verification:
  previous_status: gaps_found
  previous_score: 4/5
  gaps_closed:
    - "User can log today's planned meals from the meal plan in one step (ROADMAP SC5, DIARY-10; CR-01: planner Today was the UTC day, diary used the local day)"
  gaps_remaining: []
  regressions: []
advisory:
  - finding: "WR-06: the planner's Today (ov.today) is read only when App.svelte refresh() runs, while the diary re-reads its today on visibilitychange. A window left open past local midnight can show the new day in the Diary and yesterday as Today in Meals, so a meal added on 'Today' is stored on yesterday and Log Today's Planned Meals does not list it."
    category: other
    reason: "Rollover edge only. Evidenced by code reading (api.ts:49, App.svelte:94, DiaryPage.svelte:197-199), not by a red test. The same class as IN-01 and the pre-existing behavior of ov.today. Self-heals on any refresh() or restart; no data lost. Needs a person on a real clock to judge severity. Recommended fix in 03-REVIEW.md WR-06 (refresh the overview on visibilitychange)."
    evidence_status: "code reading only; no test, no live run"
  - finding: "WR-05: Groceries 'This Week / Next 7 Days' still use model::today() (UTC), so in the evening west of UTC they no longer agree with the planner's local Today."
    category: other
    reason: "Different feature (Groceries), not part of Phase 3 requirements or success criteria. Introduced as a side effect of moving the planner to the local day; disposition 'open' in 03-REVIEW-DISPOSITION.md. Candidate for a follow-up quick task."
    evidence_status: "code reading only (grocery.rs:98)"
behavior_unverified_items:
  - truth: "A single add ends the pending undo on the page, so after an add no Undo control is visible and Ctrl+Z does nothing (03-04 truth 4, D-12)"
    test: "Delete an entry (Undo toast appears), then Add Food or Quick Add one food, then press Ctrl+Z and look at the toast"
    expected: "The Undo toast is replaced by 'Added {name}', Ctrl+Z does nothing, no undo error shows, and the deleted entry stays deleted"
    why_human: "The crate half (take_undo in log_food/quick_add) is tested; the page half (pending = null, toast replacement) is Svelte state with no JS test framework in the project"
human_verification:
  - test: "Planner Today versus Diary date in a zone west of UTC after UTC midnight (this is the manual confirmation of the CR-01 closure). On a --data-dir copy, never %APPDATA%\\RecipeBox, set Windows to US Eastern and use a time after 19:00 local. Open Meals and note the Today column. Add a recipe to the plan on 'Today', then open Diary, More, Log Today's Planned Meals, and log it. Look at a meal planned earlier on a dated column."
    expected: "The Meals Today column shows the same date as the Diary date button. The new meal is listed and lands in today's diary under its slot. Earlier planned meals still sit under the dates they showed before. Expected one-time consequence, not a failure: a meal saved on the old UTC 'Today' before the fix shows one column after the new Today and is not listed today; it stays on the Meals page and can be moved."
    why_human: "Needs a real clock, time zone and the planner screen. Backstop truth in 03-05 (verification: backstop); the crate half is covered by planner_today_is_the_diary_local_day"
  - test: "Midnight rollover (WR-06): leave the app open across local midnight, switch away and back, then compare the Diary date with the Meals Today column and add a recipe to the plan on 'Today'"
    expected: "Decision for the owner: whether Meals Today lagging the Diary until the next refresh is acceptable, or WR-06 should be fixed before ship. If it lags, Log Today's Planned Meals will not list the new meal"
    why_human: "Needs a real clock crossing midnight; severity is a product call"
  - test: "Add Food loop: open Diary, Add Food to Lunch, search a database food, a My Food and a recipe, log each, confirm the dialog stays open, search clears and refocuses, totals behind the dialog update, Done Adding returns focus to that meal's button"
    expected: "Status line 'Added {name} to Lunch'; sticky bar and meal subtotal update at once; recipe opens at 1 serving; a recipe with no estimate shows the warning and logs with '-'"
    why_human: "Real window focus, live regions and layout cannot be asserted from code (no live app run in any plan)"
  - test: "Delete, Undo and Ctrl+Z: Delete on a focused row, use the toast Undo, repeat with Ctrl+Z, then try Ctrl+Z while typing in a field and with a dialog open"
    expected: "Same entry returns with the same values; Ctrl+Z is ignored in text fields and while a dialog is open"
    why_human: "Keyboard gating and the 10 s toast are page behaviour with no automated test"
  - test: "Edit Entry: change amount, unit and meal on a weighed food, a weightless recipe and a quick add; then change the underlying My Food and recipe nutrition and reopen"
    expected: "Figures follow the entry's own frozen basis; quick add moved to another meal keeps its portions; changed foods do not change the day"
    why_human: "Dialog flow against the real webview; TRK-04 itself is test-covered in the crate"
  - test: "Copy Yesterday, Copy {Meal} to Today, Mark Day Complete in the real app"
    expected: "Copies are added beside existing entries; completion check shows beside the date"
    why_human: "Page behaviour in the live webview"
  - test: "Light and dark at 720, 900 and 1180 px window widths"
    expected: "Head collapses below a 640 px column with only the totals sticking in a 3 x 2 grid; Add Food dialog stacks below a 680 px body; summary figures never wrap; at 720x520 the dialog body scrolls and the footer stays pinned"
    why_human: "Visual layout; plan 03-03 marks these as backstop truths"
  - test: "An 11:30 pm log in a non-UTC time zone and across a year end"
    expected: "The entry shows on the local calendar day, and the date button never shows the neighbouring day"
    why_human: "Needs a real clock and time zone (backstop truth); the crate half is covered by late_evening_entry_files_on_its_local_day"
---

# Phase 3: Food Diary Verification Report

**Phase Goal:** User can log what they eat each day from the database, their own recipes and My Foods, and see correct per-meal and daily totals that never change after the fact.
**Verified:** 2026-11-17
**Status:** human_needed
**Re-verification:** Yes, after gap closure (plan 03-05)

## Goal Achievement

The earlier gap is closed. The Meals planner's "Today" now comes from the same local-day string the diary uses, so Log Today's Planned Meals compares `Meal.day` with the number the planner stored. All five ROADMAP success criteria are verified in code and tests. The status is `human_needed` rather than `passed` only because person-only checks remain (real clock and time zone, live window behaviour, layout, one page-side undo item), plus one rollover edge (WR-06) that is an owner decision.

### Re-verification of the previous gap (CR-01 / DIARY-10 / SC5)

Checked against the code, not the SUMMARY.

| Check | Evidence |
| ----- | -------- |
| `overview` takes the webview's local day | `desktop/src-tauri/src/lib.rs:235` `fn overview(state, today: String) -> Result<Overview, String>`, one call to `overview_of(&state.lock().unwrap(), &today)` |
| `Overview.today` is the diary's number | `lib.rs:267` `today: tracker::diary::day_number(today)?`; the same `day_number` is what `planned_for`, `log_planned_in` and `view` use (diary.rs:48-55, 174-203). `grep "today: model::today()" lib.rs` prints 0; remaining `model::today()` callers are sample library, selftest and tests only |
| The page sends the local day | `desktop/src/lib/api.ts:49` `invoke<Overview>('overview', { today: localDay() })`; `localDay` (api.ts:226) builds from local date parts, same helper `DiaryPage` uses |
| All three planner surfaces use it | `App.svelte:466, 476, 552` pass `ov.today` to MealsPage, MenusPage and MealDialog (unchanged, 3 hits). `App.svelte:94` is the only `api.overview()` caller, inside `refresh()`'s try/catch, so a refused day is shown, not swallowed |
| Invalid day never falls back to UTC | `overview_of(.., "2026-02-30")` returns Err "isn't a valid date"; asserted in `planner_today_is_the_diary_local_day` |
| Behind, ahead and year-end cases | The test is a table: behind (UTC 2026-11-14 04:30, -300), ahead (2026-11-13 20:00, +330), year end (2027-01-01 03:00, -300). Each asserts planner Today equals the diary day number and differs from the UTC day, lists the planted meal, logs it into the local day and month; the year-end row asserts no `journal/2027-01.json`. Each row has its own temp dir and state |
| Saved data untouched | `stored_meal_days_keep_their_calendar_date`: a meal on the old UTC day keeps its number, is listed by `planned_for("2026-11-14")` and not by `"2026-11-13"`, and `library.json` bytes are identical. `git diff --quiet 6d4ea86 -- app/src` exits 0, so no crate or format change |
| Tests are not vacuous | `assert_ne!(planner, utc_day)` in every row means the test fails if `overview_of` were reverted to the UTC clock |

Run by the verifier: `cargo test ... --lib planner_` gives 1 passed; `... stored_meal_days` gives 1 passed. Suite totals below are the orchestrator's runs this session (app 189 passed, 2 ignored; desktop 56 passed; svelte-check 0 errors, 0 warnings). I did not re-run the full suites.

### Is WR-06 a gap?

No. It is an advisory plus a human decision, not a gap against SC5. Reasoning:

1. **SC5 as written holds.** "Log today's planned meals in one step" is met whenever the planner's Today and the diary's today are the same day. They are, on startup, after every `refresh()`, in every time zone, and across year ends, which is the case the original gap broke for several hours every day. WR-06 needs a window left open across local midnight and not refreshed.
2. **It is not the old failure.** CR-01 was deterministic and daily (a fixed offset between two clocks), hit every user in a non-UTC zone, and gave no hint to the user. WR-06 is a staleness window. The Meals page also shows its highlighted Today column to the person, so the stale day is visible there, unlike the old silent mismatch.
3. **It is not a regression.** Before 03-05, `ov.today` also refreshed only on `refresh()`, and it went stale at UTC midnight just the same. The plan stated this in "Out of scope" and grouped it with IN-01. The review is right that one surface (Diary) now rolls over on `visibilitychange` and the other does not, so the mismatch can recur; that is a real defect, but a narrower one.
4. **No data is lost or corrupted.** A meal stored on yesterday sits visibly under yesterday on the planner and is moved or logged by hand. Entries already in the diary stay on their own days.
5. **It self-heals.** Any `refresh()` or a restart re-reads the day.
6. **The proof is code reading.** I confirmed the lines (api.ts:49, App.svelte:94, DiaryPage.svelte:197-199) but there is no red test and nobody has seen it on a real clock. By the evidence gate, an unevidenced finding stays advisory.

Recommendation: keep WR-06 `open`, route it to the owner via the second human-verification item above, and fix it in a small follow-up (a `visibilitychange` handler in App.svelte that re-reads `overview()`), ideally together with IN-01 and WR-05 since they share the "one local day, one refresh point" theme. If the owner judges a midnight-open window to be common for this app, promote it to a gap and run `/gsd-plan-phase 3 --gaps`.

### Observable Truths (ROADMAP success criteria)

| #   | Truth | Status | Evidence |
| --- | ----- | ------ | -------- |
| 1 | User opens a day's diary split into Breakfast, Lunch, Dinner and Snacks, can move between days or jump to a date; an 11:30 pm meal shows on that day | VERIFIED | `diary::day_view` returns four slots in `MealType::ALL` order with prev/next across month and year ends; tests `day_view_lists_four_slots_in_order`, `late_evening_entry_files_on_its_local_day`. Page uses `api.localDay()` from date parts. Unchanged by 03-05 (`app/src` byte-identical to 6d4ea86). Visual and time-zone behaviour is under human verification |
| 2 | User can add a database food, My Food, quick add, or servings/grams of a recipe; Recent, Frequent, My Foods and recipes show before typing; totals update immediately | VERIFIED | `from_food` handles `db:`/`my:`/`off:`/`recipe:`, `quick`, `history`, `foods::search_with`; commands registered and called from AddFoodDialog and QuickAddDialog; tests `quick_add_blank_macros_stay_unknown`, `recent_and_frequent_foods`, `recipes_join_the_search`, desktop `diary_foods_lists_history_and_ranked_rows` (all in the green suites) |
| 3 | Per-meal and daily calories, protein, carbs, fat, fiber and net carbs; edit amount, move to another meal, delete and undo | VERIFIED | `Totals` folds with `Nutrients::plus` (unknown carries), net carbs separately (D-16); `delete`/`undo`/`edit`/`entry_detail` wired through `mutate_journal`. Tests `day_totals_carry_unknown`, `net_carbs_counts_unreported_fiber_as_zero`, `edit_keeps_the_frozen_basis`. The page half of undo (toast, Ctrl+Z) is the one behavior-unverified item in the frontmatter |
| 4 | Editing a recipe, My Food or the database after logging leaves past days' totals unchanged | VERIFIED | `entry_nutrients` reads only the entry's own `basis`, `grams`, `amount`; tests `logged_values_stay_frozen`, `logging_a_recipe_freezes_its_serving`, `edit_keeps_the_frozen_basis`; desktop `logging_a_food_writes_only_the_journal` asserts library.json bytes unchanged |
| 5 | User can copy yesterday or a single meal into today, log today's planned meals in one step, and mark a day complete | VERIFIED (gap closed) | Copy and complete flag unchanged and wired. Planned meals: planner Today now equals `diary::day_number` of the local day (lib.rs:267, api.ts:49), proven for behind, ahead and year-end offsets by `planner_today_is_the_diary_local_day`, with saved days untouched (`stored_meal_days_keep_their_calendar_date`). Live-clock confirmation is human item 1 |

**Score:** 5/5 truths verified (1 page-side item present but behavior-unverified, listed in Human Verification)

### Deferred Items

None. No later phase (4 targets/exercise/body, 5 trends/scanning/privacy) covers the planner day.

### Advisory (New Scope, Unevidenced)

| # | Finding | Category | Why Advisory |
|---|---------|----------|--------------|
| 1 | WR-06: planner Today refreshes only on `refresh()`, diary on `visibilitychange`; mismatch can recur after local midnight | other | rollover edge, code reading only, pre-existing staleness, self-heals; owner decision (see above) |
| 2 | WR-05: Groceries ranges still use the UTC day, now disagreeing with the planner in the evening west of UTC | other | different feature, outside Phase 3 requirements; open in the disposition file |

### Required Artifacts

| Artifact | Expected | Status | Details |
| -------- | -------- | ------ | ------- |
| `desktop/src-tauri/src/lib.rs` | `overview` takes local day, `overview_of`, `Overview.today` local | VERIFIED | lines 54, 235-268 |
| `desktop/src/lib/api.ts` | `overview()` sends `localDay()` | VERIFIED | line 49 |
| `desktop/src-tauri/src/diary.rs` | tests behind/ahead/year-end, stored days untouched | VERIFIED | `planner_today_is_the_diary_local_day`, `stored_meal_days_keep_their_calendar_date` pass |
| `app/src/tracker/diary.rs`, `journal.rs`, `app/src/foods/mod.rs`, `app/src/nutrition.rs` | log, frozen entries, totals, undo, format 2, recipe foods | VERIFIED | unchanged since the first verification; `app/src` identical to 6d4ea86 |
| `desktop/src/lib/DiaryPage.svelte` and the four dialogs | Diary UI | VERIFIED | substantive, wired to `api.*`, routed from App.svelte and Sidebar |

### Key Link Verification

| From | To | Via | Status | Details |
| ---- | -- | --- | ------ | ------- |
| api.ts `overview()` | lib.rs `overview` | `{ today: localDay() }` | WIRED | |
| lib.rs `overview_of` | diary.rs `planned_for`/`log_planned_in` | shared `tracker::diary::day_number` | WIRED | the link that was broken |
| App.svelte `ov.today` | MealsPage, MenusPage, MealDialog | three `today={ov.today}` props | WIRED | planner "Today" highlight, T key, MealDialog default day |
| diary.rs (shell) | `mutate_journal` | every diary write | WIRED | no library write helper in the file |
| `mutate_journal` | `Journal::discard_unsaved` | error path | WIRED | |
| DiaryPage | api.ts | `diaryDay`, `deleteEntry`, `undoDiary`, `copyEntries`, `setDayComplete` | WIRED | |

### Data-Flow Trace (Level 4)

| Artifact | Data Variable | Source | Produces Real Data | Status |
| -------- | ------------- | ------ | ------------------ | ------ |
| DiaryPage summary/meals | `view` | `api.diaryDay` -> `day_view` over journal month files | Yes | FLOWING |
| AddFoodDialog lists | `recent`, `frequent`, `rows` | `diary_foods` -> `history` + `search_with` | Yes | FLOWING |
| PlannedMealsDialog list | planned meals | `planned_for` over `lib.meals` for the local day number, which now equals the planner's stored day | Yes | FLOWING (was HOLLOW at the day boundary) |
| MealsPage Today | `today` prop | `Overview.today` from the shell's `day_number(localDay)` | Yes | FLOWING |

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
| -------- | ------- | ------ | ------ |
| Planner Today is the diary's local day | `cargo test --manifest-path desktop/src-tauri/Cargo.toml --lib planner_` | 1 passed | PASS |
| Saved Meal.day untouched | `... --lib stored_meal_days` | 1 passed | PASS |
| No UTC planner clock | `grep -c "today: model::today()" desktop/src-tauri/src/lib.rs` | 0 | PASS |
| Crate and formats untouched | `git diff --quiet 6d4ea86 -- app/src` | exit 0 | PASS |
| Crate suite | orchestrator, this session | 189 passed, 2 ignored | PASS (taken from orchestrator) |
| Desktop suite | orchestrator, this session | 56 passed | PASS (taken from orchestrator) |
| Svelte/TS check | `npm --prefix desktop run check`, orchestrator | 0 errors, 0 warnings | PASS (taken from orchestrator) |

### Probe Execution

Step 7c: SKIPPED. No probe scripts are declared by the phase plans.

### Requirements Coverage

All 12 IDs in the phase brief appear in at least one PLAN frontmatter `requirements` (03-01: DIARY-02/03/04/06/07, FOOD-03, TRK-04; 03-02: DIARY-05/08/09/10, TRK-04; 03-03: DIARY-01/02/03/04/06/07, FOOD-03; 03-04: DIARY-05/08/09/10; 03-05: DIARY-10) and in REQUIREMENTS.md mapped to Phase 3. No orphaned IDs.

| Requirement | Source Plan | Description | Status | Evidence |
| ----------- | ---------- | ----------- | ------ | -------- |
| DIARY-01 | 03-03 | Day view by meal, move between days, jump to date | SATISFIED | `day_view`, DiaryPage date button, arrows |
| DIARY-02 | 03-01, 03-03 | Add food with amount, totals recalculate | SATISFIED | `log_food`, `api.logFood` |
| DIARY-03 | 03-01, 03-03 | Log servings or grams of own recipe | SATISFIED | `recipe_detail`, `recipe_grams` |
| DIARY-04 | 03-01, 03-03 | Log a My Food | SATISFIED | `my:` key, `FoodRef::MyFood` |
| DIARY-05 | 03-02, 03-04 | Edit amount, move meal, delete with undo | SATISFIED (page undo flow needs human check) | `edit`, `delete`, `undo`; EditEntryDialog |
| DIARY-06 | 03-01, 03-03 | Quick-add calories | SATISFIED | `quick`, QuickAddDialog |
| DIARY-07 | 03-01, 03-03 | Per-meal and daily totals incl. net carbs | SATISFIED | `Totals`, D-16 |
| DIARY-08 | 03-02, 03-04 | Copy previous day or one meal | SATISFIED | `diary::copy` |
| DIARY-09 | 03-02, 03-04 | Mark day complete | SATISFIED for storing and showing; "only complete days count in averages" has no consumer until Phase 5 | `set_complete` |
| DIARY-10 | 03-02, 03-04, 03-05 | Log today's planned meals in one step | SATISFIED (was BLOCKED) | planner Today = diary local day; tests behind/ahead/year-end |
| FOOD-03 | 03-01, 03-03 | Recent, frequent, My Foods and recipes in search | SATISFIED | `history`, `search_with` |
| TRK-04 | 03-01, 03-02 | Entries keep logged nutrition | SATISFIED | frozen basis tests (SC4) |

**Correction to the previous report.** The earlier report said "REQUIREMENTS.md already marks DIARY-10 as Complete; that should be reopened". That note was stale or wrong at the time. It is now true and correct: after 03-05, `requirements.mark-complete` set DIARY-10 to `[x]` (REQUIREMENTS.md line 59) and `| DIARY-10 | Phase 3 | Complete |` (line 190). No reopen is needed.

**Tracking drift to fix at phase completion (not a code gap).** The other eleven IDs (DIARY-01 to 09, FOOD-03, TRK-04) are still `[ ]` and `Gaps Found` in REQUIREMENTS.md (lines 37, 44, 50-58, 174-189). The code supports all of them as SATISFIED above, so these rows should be marked Complete when the phase closes. I did not edit REQUIREMENTS.md.

### Anti-Patterns Found

| File | Line | Pattern | Severity | Impact |
| ---- | ---- | ------- | -------- | ------ |
| (phase files, incl. 03-05 changes) | - | TBD/FIXME/XXX debt markers | none | grep over lib.rs, diary.rs, api.ts found none |
| desktop/src/App.svelte, api.ts | 94 / 49 | `ov.today` refreshed only on `refresh()` (WR-06) | Warning | advisory above |
| desktop/src-tauri/src/grocery.rs | 98 | Groceries ranges use UTC day (WR-05) | Warning | different feature, advisory above |
| desktop/src-tauri/src/diary.rs | 174-178 vs 194 | `planned_for` marks a meal loggable that `log_planned_in` refuses (empty uid), WR-04 | Warning | legacy recipes with no uid only |
| app/src/nutrition.rs | 1059-1063 | Renaming a comma-named My Food loses its Recent/Frequent shortcut, WR-01 | Warning | totals unaffected (frozen) |
| desktop/src/lib/DiaryPage.svelte | 47-58 | `undo()` applies the view without checking the viewed day, WR-02 | Warning | display-only; disk is correct |
| app/src/tracker/diary.rs | 45-66 | Non-finite `Option<f32>` passes the read-back guard, WR-03 | Warning | needs an absurd amount (about 4e37) |

CR-01 is now `fixed` in 03-REVIEW-DISPOSITION.md. WR-01 to WR-06 and IN-01 to IN-07 remain `open`; none can lose a saved entry. 03-UI-REVIEW.md scores 17/24; its `web-design-guidelines` half is still outstanding.

### Human Verification Required

See the `human_verification` list in the frontmatter (eight items). The first is the live-clock confirmation of the CR-01 closure. The second is the WR-06 owner decision. No plan was exercised in a live window, so every UI flow, the light/dark and 720/900/1180 px layouts, and the time-zone behaviour are unconfirmed by a person.

### Gaps Summary

No blocking gaps. The one gap from the first verification (planner "Today" on the UTC day, diary on the local day) is closed by plan 03-05 in code and in tests that fail if the fix is reverted. Saved meal days are not migrated, which is a documented data-safety decision with a one-time, visible consequence for meals saved on the old "Today" during mismatch hours (they sit one column off Today and can be moved on the Meals page). WR-06 and WR-05 are advisory follow-ups; WR-06 needs an owner call. Ready to proceed once the human items are accepted or run.

---

_Verified: 2026-11-17_
_Verifier: Claude (gsd-verifier)_
