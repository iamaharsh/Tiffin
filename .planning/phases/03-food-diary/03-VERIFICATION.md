---
phase: 03-food-diary
verified: 2026-11-17T12:00:00Z
status: gaps_found
score: 4/5 must-haves verified
covered_files:
  - ".planning/phases/03-food-diary/03-01-PLAN.md"
  - ".planning/phases/03-food-diary/03-01-SUMMARY.md"
  - ".planning/phases/03-food-diary/03-02-PLAN.md"
  - ".planning/phases/03-food-diary/03-02-SUMMARY.md"
  - ".planning/phases/03-food-diary/03-03-PLAN.md"
  - ".planning/phases/03-food-diary/03-03-SUMMARY.md"
  - ".planning/phases/03-food-diary/03-04-PLAN.md"
  - ".planning/phases/03-food-diary/03-04-SUMMARY.md"
  - "app/src/foods/mod.rs"
  - "app/src/nutrition.rs"
  - "app/src/tracker/diary.rs"
  - "app/src/tracker/journal.rs"
  - "app/src/tracker/mod.rs"
  - "desktop/src-tauri/src/diary.rs"
  - "desktop/src-tauri/src/foods.rs"
  - "desktop/src-tauri/src/lib.rs"
  - "desktop/src/App.svelte"
  - "desktop/src/app.css"
  - "desktop/src/lib/AddFoodDialog.svelte"
  - "desktop/src/lib/Dialog.svelte"
  - "desktop/src/lib/DiaryPage.svelte"
  - "desktop/src/lib/EditEntryDialog.svelte"
  - "desktop/src/lib/FoodDetail.svelte"
  - "desktop/src/lib/FoodSearch.svelte"
  - "desktop/src/lib/PlannedMealsDialog.svelte"
  - "desktop/src/lib/QuickAddDialog.svelte"
  - "desktop/src/lib/Sidebar.svelte"
  - "desktop/src/lib/api.ts"
covered_digest: "v4:sha256:af3a35206c34f8ea3fe5aceaa0d21ec2dfd737c13cc93ad47b0e6685ba8865b0"
behavior_unverified: 1
overrides_applied: 0
gaps:
  - truth: "User can log today's planned meals from the meal plan in one step (ROADMAP SC5, DIARY-10)"
    status: partial
    reason: "The diary compares Meal.day with the shell's LOCAL day number, but the Meals planner writes and highlights Meal.day from Overview.today = model::today(), the UTC day (now_secs()/86400). For several hours every day (about 19:00-24:00 in US/Canada Eastern, early morning east of UTC) the planner's 'Today' is a different calendar day from the diary's today, so Log Today's Planned Meals shows nothing, or offers and logs the planner's 'yesterday' plan into the diary's today. Plan 03-01 recorded 'Overview.today still the UTC day: not touched', which assumed the two sides never meet; they meet exactly here. This is code review finding CR-01 (BLOCKER), still 'open' in 03-REVIEW-DISPOSITION.md."
    artifacts:
      - path: "desktop/src-tauri/src/lib.rs"
        issue: "line 264: Overview { today: model::today() } is the UTC day"
      - path: "desktop/src/App.svelte"
        issue: "lines 466, 476, 552 pass ov.today (UTC) to MealsPage, MenusPage and MealDialog, so planned Meal.day values are UTC-keyed"
      - path: "desktop/src-tauri/src/diary.rs"
        issue: "lines 48-55, 174-178, 187-193 compare Meal.day against diary::day_number(today) built from the webview's local date"
    missing:
      - "Make the planner and the diary count the same day: give MealsPage, MenusPage and MealDialog the local day number (same epoch-day arithmetic as days_from_civil) instead of ov.today, or let Overview take the local day from the shell"
      - "Add a test where the local day is behind the UTC day (the diary tests only use one date on both sides, so they cannot catch this)"
behavior_unverified_items:
  - truth: "A single add ends the pending undo on the page, so after an add no Undo control is visible and Ctrl+Z does nothing (03-04 truth 4, D-12)"
    test: "Delete an entry (Undo toast appears), then Add Food or Quick Add one food, then press Ctrl+Z and look at the toast"
    expected: "The Undo toast is replaced by 'Added {name}', Ctrl+Z does nothing, no undo error shows, and the deleted entry stays deleted"
    why_human: "The crate half (take_undo in log_food/quick_add) is tested; the page half (pending = null, toast replacement) is Svelte state with no JS test framework in the project"
human_verification:
  - test: "Add Food loop: open Diary, Add Food to Lunch, search a database food, a My Food and a recipe, log each, confirm the dialog stays open, search clears and refocuses, totals behind the dialog update, Done Adding returns focus to that meal's button"
    expected: "Status line 'Added {name} to Lunch'; sticky bar and meal subtotal update at once; recipe opens at 1 serving; a recipe with no estimate shows the warning and logs with '–'"
    why_human: "Real window focus, live regions and layout cannot be asserted from code (no live app run in any plan)"
  - test: "Delete, Undo and Ctrl+Z: Delete on a focused row, use the toast Undo, repeat with Ctrl+Z, then try Ctrl+Z while typing in a field and with a dialog open"
    expected: "Same entry returns with the same values; Ctrl+Z is ignored in text fields and while a dialog is open"
    why_human: "Keyboard gating and the 10 s toast are page behaviour with no automated test"
  - test: "Edit Entry: change amount, unit and meal on a weighed food, a weightless recipe and a quick add; then change the underlying My Food and recipe nutrition and reopen"
    expected: "Figures follow the entry's own frozen basis; quick add moved to another meal keeps its portions; changed foods do not change the day"
    why_human: "Dialog flow against the real webview; TRK-04 itself is test-covered in the crate"
  - test: "Copy Yesterday, Copy {Meal} to Today, Mark Day Complete, Log Today's Planned Meals in the real app, ideally in the evening (local time behind UTC) to see CR-01"
    expected: "Copies are added beside existing entries; completion check shows beside the date; planned meals dialog lists the meals the Meals planner shows as Today"
    why_human: "Needs a real clock offset and the planner screen; this is also the manual confirmation of the CR-01 gap"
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
**Status:** gaps_found
**Re-verification:** No, initial verification

## Goal Achievement

The core of the goal is met and backed by code and tests: the diary logs database foods, My Foods, recipes and quick adds into journal month files, freezes nutrition at log time, and computes per-meal and daily totals on read. One roadmap success criterion (log today's planned meals) is only partly met because of a UTC versus local day mismatch (CR-01).

### Observable Truths (ROADMAP success criteria)

| #   | Truth | Status | Evidence |
| --- | ----- | ------ | -------- |
| 1 | User opens a day's diary split into Breakfast, Lunch, Dinner and Snacks, can move between days or jump to a date; an 11:30 pm meal shows on that day | VERIFIED | `diary::day_view` (app/src/tracker/diary.rs:369) returns four slots in `MealType::ALL` order with prev/next across month and year ends; tests `day_view_lists_four_slots_in_order`, `late_evening_entry_files_on_its_local_day` pass (app 189 passed, re-run by verifier). Page: DiaryPage.svelte uses `api.localDay()` from date parts, no `toISOString`/`Date.parse` (grep clean); Sidebar row `['diary','Diary','list']` and App.svelte route `section === 'diary'` exist. Visual and time-zone behaviour is listed under human verification. |
| 2 | User can add a database food, My Food, quick add, or servings/grams of a recipe; Recent, Frequent, My Foods and recipes show before typing; totals update immediately | VERIFIED | `from_food` handles `db:`/`my:`/`off:`/`recipe:` keys; `quick` handles Custom; `history` gives recent (8) and frequent (8, minus recent) over 60 days; `foods::search_with` adds recipes. Commands `log_food`, `quick_add`, `quick_add_check`, `diary_foods` registered (lib.rs:885-896) and called from AddFoodDialog (`api.logFood`) and QuickAddDialog (`api.quickAdd`); each returns the new `DayView`. Tests: `quick_add_blank_macros_stay_unknown`, `recent_and_frequent_foods`, `recipes_join_the_search`, desktop `diary_foods_lists_history_and_ranked_rows`. |
| 3 | Per-meal and daily calories, protein, carbs, fat, fiber and net carbs; edit amount, move to another meal, delete and undo | VERIFIED | `Totals` folds with `Nutrients::plus` (unknown carries) and net carbs separately (D-16, comment present). `delete` is a soft delete, `undo`, `edit` and `entry_detail` exist and are wired through `mutate_journal` with `set_undo`/`take_undo`. Tests `day_totals_carry_unknown`, `net_carbs_counts_unreported_fiber_as_zero`, `edit_keeps_the_frozen_basis`, journal `failed_change_is_not_kept_in_memory`, `undo_slot_follows_the_last_good_save`. The page half of the undo (toast, Ctrl+Z) is one behavior-unverified item below. |
| 4 | Editing a recipe, My Food or the database after logging leaves past days' totals unchanged | VERIFIED | `entry_nutrients` reads only the entry's own `basis`, `grams`, `amount` (diary.rs:254); no live-food lookup in totals or edit. Tests `logged_values_stay_frozen`, `logging_a_recipe_freezes_its_serving`, `edit_keeps_the_frozen_basis` pass. Desktop tests `logging_a_food_writes_only_the_journal` and `quick_add_writes_only_the_journal` assert library.json bytes are unchanged. |
| 5 | User can copy yesterday or a single meal into today, log today's planned meals in one step, and mark a day complete | FAILED (partial) | Copy (`diary::copy`, tests `copy_adds_new_uids_and_keeps_values`, `copy_never_removes_and_undo_removes_only_copies`) and complete flag (`set_complete`, `JOURNAL_FORMAT = 2`, test `format_1_month_loads_and_is_written_as_format_2`) are present and wired (`api.copyEntries`, `api.setDayComplete`). Planned meals: `log_planned_in` exists and is undoable as one step (`log_planned_is_one_undo_step`), but it matches `Meal.day` against the diary's local day while the planner writes `Meal.day` from `Overview.today = model::today()` (UTC) (lib.rs:264, model.rs:101-103, App.svelte:466/476/552). For hours each day the plan the planner calls "Today" is not the plan the diary logs. Confirmed in code; see Gaps. |

**Score:** 4/5 truths verified (1 present-but-behavior-unverified page item, see Human Verification)

### Deferred Items

None. No later phase (4 and 5) covers the planner day mismatch (checked roadmap.analyze: Phase 4 is targets/exercise/body, Phase 5 is trends/scanning/privacy).

### Advisory (New Scope, Unevidenced)

Not applicable: initial verification.

### Required Artifacts

| Artifact | Expected | Status | Details |
| -------- | -------- | ------ | ------- |
| `app/src/tracker/diary.rs` (968 lines) | log, frozen entries, totals, day view, history, edit/copy/undo/planned | VERIFIED | All planned functions present with tests; no `Library` import, no UTC `today()` call in non-test code |
| `app/src/tracker/journal.rs` | undo slot, `discard_unsaved`, format 2, forced history copy | VERIFIED | `JOURNAL_FORMAT = 2`, `PROFILE_FORMAT`, `discard_unsaved`, `set_undo`/`take_undo`, `copy_to_history` present |
| `app/src/foods/mod.rs`, `app/src/nutrition.rs` | `RecipeFood`, `recipe_detail`, `search_with`, `recipe_grams`, rename keeps old name as alias | VERIFIED | Present; tests listed in 03-01 plan pass in the 189 |
| `desktop/src-tauri/src/diary.rs` (532 lines) | 12 commands over `&Shared` helpers, every write via `mutate_journal` | VERIFIED | No `mutate(` / `mutate_keeping_undo(` library write in the file; handlers registered in lib.rs |
| `desktop/src-tauri/src/lib.rs` | `mutate_journal` discards unsaved journal changes on error | VERIFIED | lines 389-397 |
| `desktop/src/lib/DiaryPage.svelte` (451), `AddFoodDialog.svelte` (87), `QuickAddDialog.svelte` (123), `EditEntryDialog.svelte` (104), `PlannedMealsDialog.svelte` (102) | Diary UI | VERIFIED | Substantive, wired to `api.*` wrappers, routed from App.svelte and Sidebar |
| `desktop/src/lib/api.ts` | wrappers and types for all commands | VERIFIED | All 13 wrappers present, snake_case command names match the registered handlers |

### Key Link Verification

| From | To | Via | Status | Details |
| ---- | -- | --- | ------ | ------- |
| diary.rs (shell) | lib.rs `mutate_journal` | every diary write | WIRED | no library write helper in the file |
| diary.rs (shell) | `tracker::diary` | `from_food`/`quick`/`add`/`day_view` | WIRED | |
| `mutate_journal` | `Journal::discard_unsaved` | error path | WIRED | lib.rs:393-395 |
| foods.rs `detail_of` | `entry_detail` / `recipe_detail_in` | `entry:` and `recipe:` keys | WIRED | |
| DiaryPage | api.ts | `diaryDay`, `deleteEntry`, `undoDiary`, `copyEntries`, `setDayComplete` | WIRED | |
| Planned meals (shell) | Meals planner day | `Meal.day` vs `day_number(today)` | NOT_WIRED (wrong day) | Two clocks (local vs UTC), see gap |

### Data-Flow Trace (Level 4)

| Artifact | Data Variable | Source | Produces Real Data | Status |
| -------- | ------------- | ------ | ------------------ | ------ |
| DiaryPage summary/meals | `view` | `api.diaryDay` -> `day_view` over journal month files | Yes | FLOWING |
| AddFoodDialog lists | `recent`, `frequent`, `rows` | `diary_foods` -> `history` + `search_with` over bundled foods, My Foods, recipes | Yes | FLOWING |
| PlannedMealsDialog list | planned meals | `planned_for` over `lib.meals` for the local day number | Yes, but keyed on the wrong day part of each day | HOLLOW at the day boundary (CR-01) |

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
| -------- | ------- | ------ | ------ |
| Crate suite | `cargo test --manifest-path app/Cargo.toml --lib --tests` | 189 passed, 0 failed, 2 ignored | PASS |
| Desktop suite | `cargo test --manifest-path desktop/src-tauri/Cargo.toml --lib --tests` | 54 passed, 0 failed | PASS |
| Svelte/TS check | `npm run check` | Not re-run by verifier; orchestrator reports 0 errors after 03-04 | SKIP (taken from orchestrator) |

### Probe Execution

Step 7c: SKIPPED. No probe scripts are declared by the phase plans.

### Requirements Coverage

All 12 IDs in the phase brief appear in at least one PLAN frontmatter `requirements` and in REQUIREMENTS.md mapped to Phase 3. No orphaned IDs.

| Requirement | Source Plan | Description | Status | Evidence |
| ----------- | ---------- | ----------- | ------ | -------- |
| DIARY-01 | 03-03 | Day view by meal, move between days, jump to date | SATISFIED | `day_view`, DiaryPage date button, arrows, Alt+Arrow |
| DIARY-02 | 03-01, 03-03 | Add food with amount, totals recalculate | SATISFIED | `log_food`, `api.logFood` returns new view |
| DIARY-03 | 03-01, 03-03 | Log servings or grams of own recipe | SATISFIED | `recipe_detail`, `recipe_grams`, `recipe_logs_by_serving_with_unknowns` |
| DIARY-04 | 03-01, 03-03 | Log a My Food | SATISFIED | `my:` key, `FoodRef::MyFood` |
| DIARY-05 | 03-02, 03-04 | Edit amount, move meal, delete with undo | SATISFIED (page undo flow needs human check) | `edit`, `delete`, `undo`; EditEntryDialog; DiaryPage |
| DIARY-06 | 03-01, 03-03 | Quick-add calories | SATISFIED | `quick`, QuickAddDialog |
| DIARY-07 | 03-01, 03-03 | Per-meal and daily totals incl. net carbs | SATISFIED | `Totals`, D-16 net carbs |
| DIARY-08 | 03-02, 03-04 | Copy previous day or one meal | SATISFIED | `diary::copy`, Copy menu and Copy {Meal} to Today |
| DIARY-09 | 03-02, 03-04 | Mark day complete | SATISFIED for storing and showing; "only complete days count in averages" has no consumer until Phase 5 | `set_complete`, `JournalMonth.complete`, toggle |
| DIARY-10 | 03-02, 03-04 | Log today's planned meals in one step | BLOCKED (partial) | Works when UTC day equals local day; wrong plan for several hours a day otherwise (CR-01) |
| FOOD-03 | 03-01, 03-03 | Recent, frequent, My Foods and recipes in search | SATISFIED | `history`, `search_with`, FoodSearch dialog layout |
| TRK-04 | 03-01, 03-02 | Entries keep logged nutrition | SATISFIED | frozen basis tests (see SC4) |

REQUIREMENTS.md already marks DIARY-10 as Complete; that should be reopened until CR-01 is fixed.

### Anti-Patterns Found

| File | Line | Pattern | Severity | Impact |
| ---- | ---- | ------- | -------- | ------ |
| (phase files) | - | TBD/FIXME/XXX debt markers | none | grep over the diary, journal and page files found none |
| desktop/src-tauri/src/lib.rs / App.svelte | 264 / 466 | UTC day used as the planner's "today" | BLOCKER | CR-01 above |
| desktop/src-tauri/src/diary.rs:174-178 vs :194 | | `planned_for` marks a meal loggable that `log_planned_in` then refuses (empty recipe uid) | Warning | WR-04. Needs a recipe with no uid; `add_recipe` assigns uids (model.rs:580), so only legacy recipes are affected |
| app/src/nutrition.rs:1059-1063 | | Renaming a My Food whose name contains a comma loses its diary history shortcut | Warning | WR-01. Logged values are frozen, so totals are unaffected; only Recent/Frequent rows |
| desktop/src/lib/DiaryPage.svelte:47-58 | | `undo()` applies the returned view without checking the viewed day | Warning | WR-02. Display-only; data on disk is correct |
| app/src/tracker/diary.rs:45-66 | | Non-finite `Option<f32>` passes the read-back guard; no upper amount bound | Warning | WR-03. Needs an absurd amount (about 4e37) to trigger |

Review findings WR-01 to WR-04 and IN-01 to IN-07 are all still `open` in 03-REVIEW-DISPOSITION.md. None of them can lose a saved entry (reviewer traced the write path). 03-UI-REVIEW.md scores 17/24 with no pillar at 1; its `web-design-guidelines` half was not run (WebFetch unavailable) and is still outstanding.

### Human Verification Required

See the `human_verification` list in the frontmatter (six items). No plan was exercised in a live window, so every UI flow, the light/dark and 720/900/1180 px layouts, and the time-zone behaviour are unconfirmed by a person.

### Gaps Summary

One gap blocks the phase: **DIARY-10 / success criterion 5 is only partly achieved.** Everything else in the goal (log from database, My Foods, recipes and quick add; frozen entries; per-meal and daily totals; edit, move, delete and undo; copy; complete flag) is present, wired and covered by passing tests (app 189, desktop 54). The failure is a clock disagreement at the one place two features meet: the planner stores each planned meal against the UTC day, the diary asks for the local day. The fix is small and local: give the planner the local day number (or let `Overview` take the local day from the shell) and add a test with the local day behind UTC. Not an override candidate: the code is not an intentional alternative, and the project's own `tracker/day.rs` rule says never use `model::today()` for tracker data.

Run `/gsd-plan-phase 3 --gaps` to plan the closure.

---

_Verified: 2026-11-17_
_Verifier: Claude (gsd-verifier)_
