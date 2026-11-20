---
phase: 04-targets-exercise-and-body
plan: 06
subsystem: body-log-logic-and-commands
tags: [rust, body, trend, forecast, tauri-commands]
status: complete

requires:
  - phase: 04-targets-exercise-and-body
    provides: body::set_value, weight_basis, trend, check_weight, previous_weight (04-02); DiaryUndo.before_body/added_body and diary::undo restoring them (04-04); goals::drift (04-02)
provides:
  - "body::log, set_day, delete_value, save_measure, archive_measure over UnitIn and DayValue; one DiaryUndo per save, edit or clear"
  - "body::body_view with BodyRange (2w, 1m, 3m, 6m, 1y, all): trend-first headline and rate, forecast, chart, measurement table, measure lists"
  - "body::slope, weight_chart, forecast and the SWINGS_NOTE and forecast constants"
  - "Tauri commands body_view, log_measure, undo_body, edit_measurements, save_measure, archive_measure"
affects: [04-07 Body page and LineChart, 04-08 Log Weight and measure dialogs, Phase 5 trends]

actuals:
  tokens: 26000
  tasks: 3
  commits: 5
commits: 5
plan_head_before: bc5d80b4f83d023761b37f2d62f514fdfb33af19
plan_head_after: ede38b86a5ddcfd971a8c4fe95cd4ae5919e6c52

tech-stack:
  added: []
  patterns:
    - "every body write is validated first, then written inside mutate_journal; the ask-once weight check runs before anything is written"
    - "the page gets display-ready numbers and sentences; chart numbers are in the person's unit and the y domain always holds the goal"

key-files:
  created:
    - desktop/src-tauri/src/body.rs
  modified:
    - app/src/tracker/body.rs
    - desktop/src-tauri/src/lib.rs
    - desktop/src-tauri/src/diary.rs

key-decisions:
  - "The headline trend is the EWMA over all history, not weight_basis: weight_basis gives the latest raw weigh-in until 5 are in 28 days, which would lead the Body page with the scale number for 2 to 4 weigh-ins (D-24)"
  - "Forecast direction comes from the profile goal kind (Lose wants down, Gain wants up); with Maintain, the side the trend started on in the 28-day window decides. This is what separates 'at your goal weight' (past it in the wanted direction) from 'moving away' (Not enough data yet)"
  - "A custom measure name is checked against archived ones too, so a Restore Measure never makes two measures with one name"
  - "set_day returns the day as text ('Nov 15') for the 'Updated measurements for Nov 15' toast; it keeps no undo when nothing changed"
  - "Table cells and chart rows carry the unit in the text ('78.9 kg'); the unit is also in each column header"

requirements-completed: [BODY-01, BODY-02, BODY-03]

deviations:
  - "[Rule 3 - Blocking] diary.rs NO_UNDO made pub(crate) so undo_body says the same sentence as the Diary's undo"
  - "[Rule 1 - Bug avoided] the plan's behaviour line for the ask-once sentence says '70.0 kg' while must-haves and the existing check_weight say '70 kg'; kept the existing '70 kg' (goals tests and UI-SPEC use it)"

coverage:
  - id: D1
    description: "Log converts units, replaces in place with the same uid, asks once for a far weight, refuses impossible, future and misfit-unit values, and its undo restores the replaced value"
    requirement: BODY-01
    verification:
      - kind: test
        ref: "tracker::body::tests::log_converts_and_replaces, log_asks_once_for_weight, log_refuses_impossible_and_future; desktop body::tests::implausible_weight_writes_nothing_until_confirmed, log_then_undo_body"
        status: pass
  - id: D2
    description: "Trend-first headline, rate only with enough weigh-ins, chart points over six ranges with the all-history trend and no interpolation, goal on the y domain"
    requirement: BODY-02
    verification:
      - kind: test
        ref: "tracker::body::tests::headline_rate, chart_points_and_gaps, chart_trend_uses_all_history, chart_goal_and_empty_states, chart_label_names_the_trend_and_rate, slope_least_squares; desktop body::tests::body_view_has_chart_and_forecast"
        status: pass
  - id: D3
    description: "Forecast date only with 5 weigh-ins in 28 days spanning 14, a goal and a trend moving toward it at 0.05 kg/week or more; the five other lines otherwise"
    requirement: BODY-03
    verification:
      - kind: test
        ref: "tracker::body::tests::forecast_rules"
        status: pass
  - id: D4
    description: "Own measures add, archive and restore without losing a value; Edit Measurements and clear are one undo; a weight in the set is asked once with nothing written"
    requirement: BODY-01
    verification:
      - kind: test
        ref: "tracker::body::tests::custom_measure_rules, archive_hides_and_keeps, set_day_one_undo, set_day_asks_once_for_weight, delete_value_and_undo; desktop body::tests::edit_measurements_is_one_undo, custom_measure_archive_keeps_values"
        status: pass
  - id: D5
    description: "No praise or warning wording for up or down days; no function removes a custom measure"
    verification:
      - kind: grep
        ref: "grep for well done/good job/great job/nice work/bad day in body.rs outside comments prints 0; grep for delete_measure/remove_measure prints 0"
        status: pass

duration: 50min
completed: 2026-11-20
---

# Phase 4 Plan 06: Body log logic and commands Summary

**The body log now logs, replaces, clears, edits by the day and undoes weights and measurements with an ask-once check for a weight that looks wrong, and the Body view returns a trend-first headline with its weekly rate, chart points over six ranges, a goal forecast that only names a date when the data and direction support it, and a measurement table, with six Tauri commands over it.**

## Performance

- 3 tasks, 5 commits (tracer, then a failing-test commit and a green commit for each of the two TDD tasks)
- Crate tests: 276 passed, 2 ignored (unchanged ignores). Desktop: 75 passed. `npm run check` 0 errors, 0 warnings.

## What was built

- **Logging (Task 1, tracer):** `UnitIn` (kg, lb, cm, in, none; a unit that doesn't fit the kind is refused), `Logged { confirm, text, undo }`, `log`. A typed value is converted in the crate and stored as the exact `f64` (174.0 lb stores 78.92507238 kg and reads back "174.0 lb"). `log_measure` keeps the undo in the Diary's slot and, for a saved weight, returns `goals::drift`.
- **Body view (Tasks 1 and 2):** `body_view(range, today)` returns `headline` ("Trend 78.4 kg, −0.3 kg/week", true minus), `trend_text`, `rate_text`, `note`, `forecast`, `columns` (Weight always, then any measure with a live value), `rows` newest first, `measures`, `archived`, `chart`, `read_only`.
- **Chart and forecast (Task 2):** `weight_chart` slices the all-history EWMA to the range (both ends included), one point per weigh-in day, y domain padded by max(0.5, 5% of the span) and always holding the goal; `forecast` implements D-23 with the thresholds as constants.
- **Measures and day edits (Task 3):** `save_measure`, `archive_measure` (there is no delete), `set_day` (validate everything, ask once for weight, then write, one `DiaryUndo`), `delete_value`.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] `NO_UNDO` in desktop `diary.rs` was private**
- **Found during:** Task 1
- **Fix:** made it `pub(crate)` so `undo_body` returns the same sentence the Diary does.
- **Files modified:** desktop/src-tauri/src/diary.rs
- **Commit:** 14f99af

**2. Ask-once sentence figure.** The Task 1 behaviour line says "70.0 kg" while the must-haves and the existing, tested `check_weight` give "70 kg". The existing text was kept.

### Decisions where the plan was open

- The headline uses the all-history trend, not `weight_basis` (see key-decisions).
- The forecast needs a direction. The plan says "toward" without defining it for a trend that is already past the goal versus moving away from it. Both look the same by sign alone. I used the goal kind, and for Maintain the side the 28-day window started on. A Maintain person whose trend started below the goal and sits 1 kg below it, not moving, gets "Your trend is flat."
- Custom measure names are unique across archived ones too (stricter than "live custom").

## Known Stubs

None.

## Threat Flags

None. Mitigations in the register are in place: measure ids must be built-in or a known custom uid (archived ones refused for new values), units must fit the kind, values are finite and within kind limits, days are parsed and a future day refused, all writes run in `mutate_journal` (a failed save is discarded), names are cut to 40 characters, at most 30 custom measures, duplicates refused, and refusal text carries no stored values.

## Notes for 04-07 and 04-08

- `Row.cells` are strings with the unit ("78.9 kg", "84.0 cm", "22.5%", "8000"). The Edit Measurements dialog prefills from them with `parseFloat`. Typing the unit the cell shows then re-saving an unchanged box stores the rounded 0.1 value, so a value logged with more precision (a lb entry) is rounded when the dialog saves it back. If that matters, add numeric fields to `Row` before 04-08.
- `body_view` returns a `chart` and `forecast` on every call; the Log Weight dialog's use of `bodyView('all', today)` for the unit and the day's weight reads `measures[0].unit_text` and the Weight cell of the row for that day.
- `edit_measurements` sends a cleared box as `value: null`. A non-number typed in a single `log_measure` value fails at the IPC boundary (serde rejects null for a number), so it is refused outright.
- `save_measure` takes `kind` as `"mass" | "length" | "percent" | "number"` (MeasureKind snake_case) and the commands take `range` as `"2w" | "1m" | "3m" | "6m" | "1y" | "all"`.
- The forecast date text is "Mar 3", or "Mar 3, 2027" when the year differs.

## Self-Check: PASSED

- Files: app/src/tracker/body.rs FOUND, desktop/src-tauri/src/body.rs FOUND, desktop/src-tauri/src/lib.rs FOUND.
- Commits: 14f99af, 56e4e5a, fc01584, daee368, ede38b8 all ancestors of HEAD.
- Verify commands: 4 of 4 Task 1 tests, 6 of 6 Task 2 tests plus the desktop chart test, 5 of 5 Task 3 crate tests plus 2 of 2 desktop tests all pass.
