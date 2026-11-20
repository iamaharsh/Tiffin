---
phase: 04-targets-exercise-and-body
plan: 01
subsystem: tracker-goal-engine
tags: [rust, journal, mifflin-st-jeor, macros, dated-targets, serde, format-bump]
status: complete

requires:
  - phase: 03-diary
    provides: Journal month files, profile.json, save_key snapshot path, Day and diary::day_number
provides:
  - JOURNAL_FORMAT 3 and PROFILE_FORMAT 2 with exercise, body, target, unit, custom activity and custom measure records
  - Journal::profile (non-dirtying read), profile_mut format stamp, Journal::months_with_data
  - goals module: Mifflin-St Jeor target with age, BMI, rate-cap and floor clamps, manual target, macro goals and presets, dated TargetSet lookup, weekday templates, unit conversion and text helpers
  - body module: built-in and custom measures, set_value with kind limits and same-day replace, weight_basis
affects: [04-02 commands and diary budget, 04-03 Targets page, 04-04 exercise, 04-05 to 04-08 body log and charts, Phase 5 reports]

actuals:
  tokens: 22000
  tasks: 3
  commits: 5
plan_head_before: f3a3703bfea22ed790d0586603a4da69dfdbe0f4
plan_head_after: 5f244de874615e2c6c1cbf477b481111004aa84f

tech-stack:
  added: []
  patterns:
    - one format bump for the whole phase, declared up front, with the first rewrite of an older file copied byte for byte into history
    - dated full-snapshot target records read by "last record on or before the day"
    - engine returns every clamp as an Adjustment (original, adjusted, reason) so a UI never parses prose
    - pure day_target that takes the day's weight from its caller, so a past day never sees a later weigh-in

key-files:
  created:
    - app/src/tracker/goals.rs
    - app/src/tracker/body.rs
  modified:
    - app/src/tracker/journal.rs
    - app/src/tracker/mod.rs

key-decisions:
  - "One format bump for the phase: JOURNAL_FORMAT 2 to 3 and PROFILE_FORMAT 1 to 2, every persisted type declared in 04-01"
  - "Grams per kg follows the day's weight (D-09): day_target takes weight_kg from body::weight_basis(day) and falls back to the record's basis_weight_kg; this replaces RESEARCH A13"
  - "Sex Other: BMR offset -78 (midpoint) and the higher 1,500 kcal floor; the page says both"
  - "Under 18: no calculated target, but a manual number is allowed with the floor and the under-18 sentence first"
  - "When the Lose floor is bound by maintenance (maintenance under the usual floor) the floor adjustment uses its own sentence, FLOOR_AT_MAINTENANCE, so the text never says Tiffin won't go below a number that is above the target"
  - "The Goal line of the breakdown is target minus maintenance as printed, so the lines always add up even when the floor raised the request"
  - "MacroMode is stored adjacently tagged, {mode, value}, with rest carrying no value"

requirements-completed: [GOAL-01, GOAL-02, GOAL-03, GOAL-04, GOAL-06, GOAL-07]

coverage:
  - deliverable: "Journal format 3 / profile format 2 with history copy before first rewrite and a non-dirtying profile read"
    human_judgment: false
    verification:
      - kind: test
        ref: "app/src/tracker/journal.rs#format_2_month_gains_exercise_and_body_after_a_history_copy"
        status: pass
      - kind: test
        ref: "app/src/tracker/journal.rs#profile_read_never_dirties_it"
        status: pass
  - deliverable: "Mifflin-St Jeor target with age, BMI guard, rate cap and floor adjustments, manual and under-18 numbers"
    human_judgment: false
    verification:
      - kind: test
        ref: "app/src/tracker/goals.rs#clamps"
        status: pass
      - kind: test
        ref: "app/src/tracker/goals.rs#floor_never_raises_loss_above_maintenance"
        status: pass
  - deliverable: "Macro goals, presets and weekday templates judged from the dated record, with Grams per kg at the day's weight"
    human_judgment: false
    verification:
      - kind: test
        ref: "app/src/tracker/goals.rs#per_kg_follows_the_days_weight"
        status: pass
      - kind: test
        ref: "app/src/tracker/goals.rs#weekday_templates"
        status: pass
  - deliverable: "Body log core: set_value limits and same-day replace, weight_basis"
    human_judgment: false
    verification:
      - kind: test
        ref: "app/src/tracker/body.rs#set_value_refuses_what_cannot_be_a_measurement"
        status: pass

duration: 35 min
started: 2026-11-20T05:00:59Z
completed: 2026-11-20T05:35:44Z
---

# Phase 4 Plan 01: Goal engine and journal format bump Summary

**The `recipe_box` crate now holds the whole goal engine: a dated Mifflin-St Jeor calorie target with age, BMI, rate-cap and floor clamps that each return what was asked, what was used and why; macro goals with four presets and weekday templates; and the one journal format bump (month files 3, profile 2) that declares every record the rest of Phase 4 writes.**

## Performance

- **Duration:** 35 min (2026-11-20T05:00:59Z to 05:35:44Z)
- **Tasks:** 3 of 3
- **Files:** 2 created, 2 modified (4 files, +1,730 / -20 lines)
- **Tests:** 21 new or updated in the tracker (17 in goals, 4 in body, 5 new and 3 updated in journal); full crate 216 pass, desktop crate 57 pass

## Accomplishments

- **Format bump (Task 1).** `JOURNAL_FORMAT` 3 and `PROFILE_FORMAT` 2. Month files gain `exercise` and `body` lists; profile.json gains sex, birth date, height, activity, goal, rate (in kg a week), goal weight, unit choices, dated `targets`, custom activities and custom measures. Nothing is written for a month or profile that holds none of them. The first rewrite of a format-2 month or format-1 profile copies its exact old bytes into `journal/history` whatever the 6 h window says (the existing `save_key` rule, now covered by tests for the new formats). `Journal::profile()` reads without dirtying; `profile_mut` stamps the format. There is no weight field on the profile (D-06).
- **Safety rules and explanation (Task 2).** `compute` runs age, BMI guard, rate cap and floor in order and returns five fixed lines plus an `Adjustment` for every clamp. A Lose target is `max(requested, min(floor, maintenance))`, so the floor never lifts a loss above the person's own maintenance. `manual_target` keeps the floor and puts the under-18 sentence first. Exact unit constants (1 lb = 0.45359237 kg, 1 in = 2.54 cm) round-trip every 0.1 lb from 50 to 450.
- **Macros and weekday plans (Task 3).** `resolve_macros` handles Grams, Percent, Grams per kg (protein) and Rest (one of carbs or fat) with problems tied to the macro; presets Balanced, High Protein, Low Carb, Keto; `day_target` and `week_rows` give each weekday its template, offset and floor-raised number from the dated record; `check_templates` and `clean_templates` bound names, count and offsets.
- **Body log core.** `body::set_value` replaces the live entry for a day and measure in place (same uid), refuses future days, unknown measures and impossible values; `weight_basis` returns the latest weigh-in on or before a day and never a later one.

## Task Commits

| Task | Commit | Type | What |
|------|--------|------|------|
| 1 (tracer) | `4e2ff9c` | feat | Dated targets, body log and journal format 3 end to end |
| 2 RED | `b0e3c0e` | test | Failing tests and stubs for safety rules, explanation, units |
| 2 GREEN | `f88c095` | feat | compute clamps, manual_target, unit and text helpers |
| 3 RED | `7085d47` | test | Failing tests and stubs for macros and weekday plans |
| 3 GREEN | `5f244de` | feat | resolve_macros, presets, day_target, week_rows, template checks |

Tracer gate: `<verify>` re-run end to end after Task 1 (10 matching tests ok, desktop crate ok): "Tracer verified end-to-end, expanding".

## TDD Notes

`workflow.tdd_mode` is off for this project and the plan is `type: execute`, so no `tdd-red-evidence` classifier ran. The RED/GREEN split was still kept for Tasks 2 and 3.

- **RED, Task 2:** `b0e3c0e`. 7 of 8 named tests failed: `clamps`, `bmr_and_target`, `boundaries`, `floor_never_raises_loss_above_maintenance` on their planned assertions (for example `left: [] right: [RateCap]`); `manual_below_floor`, `manual_under_18_keeps_the_floor`, `units_round_trip` on `todo!()` stubs. `lines_add_up` passed at RED against the interim placeholder `compute` (its lines add up trivially before any clamp existed), so it served as a regression guard, not RED evidence.
- **RED, Task 3:** `7085d47`. All 6 named tests failed, on `todo!()` panics in the stubbed functions (not on value assertions), because the new functions had no earlier behavior to compare against.
- **GREEN:** `f88c095` and `5f244de`, each passing on the first run after one compile fix (a float type annotation).
- **REFACTOR:** none needed.

## Decisions Made

See `key-decisions` above. The two worth the owner's eye: Grams per kg follows each day's own weigh-in (so back-filling an earlier day's weight changes that day's protein goal, a later weigh-in never does); and Sex Other uses the 1,500 kcal floor.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 2 - Missing critical functionality] Separate floor sentence when maintenance binds**
- **Found during:** Task 2
- **Issue:** The plan's single FLOOR sentence would read "Tiffin doesn't set a target below 1,200 kcal ... so your target is 1,052 kcal" when the maintenance guard binds, which contradicts itself.
- **Fix:** Added `FLOOR_AT_MAINTENANCE` ("...Your maintenance is {used} kcal, so your target is {used} kcal to keep your weight...") used only in that case; `FLOOR` is unchanged for the usual case.
- **Files modified:** app/src/tracker/goals.rs
- **Commit:** f88c095

**2. [Rule 2 - Missing critical functionality] Goal line shows the applied change**
- **Found during:** Task 2
- **Issue:** The plan requires the printed lines to add up "for every fixture", including floor-raised ones, so the Goal line cannot show the raw requested change.
- **Fix:** Goal value is printed target minus printed maintenance; the raw request is in the Floor adjustment's `original`.
- **Commit:** f88c095

**3. [Rule 3 - Blocking/small additions] Helpers the plan's tests needed but did not name**
- `rate_text` (rates need two decimals, "0.75 kg", where `mass_text` gives one), `check_height_cm`, `body::check_value`, `signed_kcal_text`, `clean_templates` (the plan says names are "cut to 40 on save" but `check_templates` takes a shared slice), and a `template_name` field on `WeekRow` so two weekdays on one template can show the same name without a page lookup.
- **Commit:** 4e2ff9c, f88c095, 5f244de

**4. [Rule 1 - small plan reading] A negative remainder names the other two macros**
- The Rest problem reads "Protein and fat already use more than {kcal} kcal." (naming the actual macros) rather than the generic "the other macro". Same field, same condition.
- **Commit:** 5f244de

**5. [Plan reading] Percent-sum check also runs for mixed plans without a Rest**
- A plan with Grams or Grams per kg and no Rest must still total 100% within 0.5, which matches D-08 ("no hidden split rule"); the problem is placed on the carbs and fat rows.

**Total deviations:** 5 (2 Rule 2, 1 Rule 3 grouping, 1 Rule 1, 1 plan reading). **Impact:** none on scope; all additions are inside the four planned files.

## Issues Encountered

None blocking. The plan's `profile_keeps_its_own_format` test pinned the old formats and a `{"format": 2}` read-only profile; it was updated in place as the plan directed. The desktop crate's `settings.rs` tests build `JournalMonth` with `..Default::default()`, so they needed no change.

## User-Facing Notes

**The format bump is one-way for older builds.** Rolling back to a build from before this plan opens the new-format files (month files at JOURNAL_FORMAT 3, profile.json at PROFILE_FORMAT 2) read-only. The older build still shows the data but refuses to change it, so nothing is lost, and writes work again once the newer build is reinstalled.

Nothing here opens the real data folder `%APPDATA%\RecipeBox`; every test uses its own temp folder.

## Known Stubs

None. Every function added is implemented and tested. Nothing is wired into a Tauri command or the diary yet; that is 04-02, by plan.

## Threat Flags

None. No new network endpoints, file access patterns or trust boundaries beyond the plan's threat model (T-04-01 to T-04-04 mitigated: input range checks at `compute`, `manual_target` and `body::set_value`; the format bump with history copy; `target_for_day` skipping bad dates; `check_templates` limits).

## Next Phase Readiness

Ready for 04-02 (commands, `mutate_journal` wrapper, diary budget, trend rule). Interfaces it consumes: `goals::compute`, `manual_target`, `put_target`, `target_for_day`, `day_target`, `week_rows`, `body::set_value`, `weight_basis` (its `trend` flag is false until 04-02 adds the rule), `Journal::profile` and `profile_mut`.

Edge probe rows GOAL-01 and GOAL-06 stay open for the verifier, as the plan flagged.

## Self-Check: PASSED

- Created and modified files exist: goals.rs, body.rs, journal.rs, mod.rs.
- Commits `4e2ff9c`, `b0e3c0e`, `f88c095`, `7085d47`, `5f244de` are ancestors of HEAD.
- `cargo test --manifest-path app/Cargo.toml --lib`: 216 passed, 0 failed. `cargo test --manifest-path desktop/src-tauri/Cargo.toml --lib`: 57 passed, 0 failed.
- All acceptance greps for Tasks 1 to 3 met their expected counts.
