---
phase: 04-targets-exercise-and-body
verified: 2026-11-20T12:00:00Z
status: gaps_closed
closed_by: "2fe3e88 (CR-01), 5e3f2e2 (WR-01, WR-04), b575fff (WR-02, WR-03), f9ec866 (IN-01..IN-09), f24fcd2 (live-check findings), all 2026-11-20"
score: 3/4 must-haves verified
covered_files:
  - ".planning/phases/04-targets-exercise-and-body/04-01-PLAN.md"
  - ".planning/phases/04-targets-exercise-and-body/04-01-SUMMARY.md"
  - ".planning/phases/04-targets-exercise-and-body/04-02-PLAN.md"
  - ".planning/phases/04-targets-exercise-and-body/04-02-SUMMARY.md"
  - ".planning/phases/04-targets-exercise-and-body/04-03-PLAN.md"
  - ".planning/phases/04-targets-exercise-and-body/04-03-SUMMARY.md"
  - ".planning/phases/04-targets-exercise-and-body/04-04-PLAN.md"
  - ".planning/phases/04-targets-exercise-and-body/04-04-SUMMARY.md"
  - ".planning/phases/04-targets-exercise-and-body/04-05-PLAN.md"
  - ".planning/phases/04-targets-exercise-and-body/04-05-SUMMARY.md"
  - ".planning/phases/04-targets-exercise-and-body/04-06-PLAN.md"
  - ".planning/phases/04-targets-exercise-and-body/04-06-SUMMARY.md"
  - ".planning/phases/04-targets-exercise-and-body/04-07-PLAN.md"
  - ".planning/phases/04-targets-exercise-and-body/04-07-SUMMARY.md"
  - ".planning/phases/04-targets-exercise-and-body/04-08-PLAN.md"
  - ".planning/phases/04-targets-exercise-and-body/04-08-SUMMARY.md"
  - ".planning/phases/04-targets-exercise-and-body/04-09-PLAN.md"
  - ".planning/phases/04-targets-exercise-and-body/04-09-SUMMARY.md"
  - ".planning/phases/04-targets-exercise-and-body/04-10-PLAN.md"
  - ".planning/phases/04-targets-exercise-and-body/04-10-SUMMARY.md"
  - "app/data/mets.tsv"
  - "app/src/tracker/body.rs"
  - "app/src/tracker/diary.rs"
  - "app/src/tracker/exercise.rs"
  - "app/src/tracker/goals.rs"
  - "app/src/tracker/journal.rs"
  - "desktop/src-tauri/src/body.rs"
  - "desktop/src-tauri/src/diary.rs"
  - "desktop/src-tauri/src/exercise.rs"
  - "desktop/src-tauri/src/goals.rs"
  - "desktop/src/lib/BodyPage.svelte"
  - "desktop/src/lib/DiaryPage.svelte"
  - "desktop/src/lib/LineChart.svelte"
  - "desktop/src/lib/LogMeasurementDialog.svelte"
  - "desktop/src/lib/TargetsPage.svelte"
  - "desktop/src/lib/api.ts"
covered_digest: "v4:sha256:93e8897285124e1b450a109900ef1f009982a21b4b0e3f70b8d1612de4d4028b"
behavior_unverified: 0
overrides_applied: 0
gaps:
  - truth: "The calorie target never changes by itself: an update is offered (drift note) and takes effect only when accepted (D-07, GOAL-06 as framed by the orchestrator). The Targets page shows the target in force."
    status: partial
    reason: "CR-01 confirmed from source. targets_view builds its draft from the live trend weight (body::weight_basis) and work() recomputes the Calculated target from that weight, so the Targets card shows a recomputed number, not the saved record in force that the Diary budget uses. Any Save (macro tweak, template edit, unit flip) then writes that recomputed kcal, basis_weight_kg and floor as a new record effective today, bypassing the drift offer and its 2 kg / 2.5% / 25 kcal threshold. No test covers it (drift_is_offered_never_applied and accept_update_dates_a_new_target never compare view.result.kcal with the record in force)."
    artifacts:
      - path: "app/src/tracker/goals.rs"
        issue: "work() lines 1103-1131 and 1202-1210, targets_view lines 1299-1307, save lines 1401-1430: calories always come from compute() on live weight, never carried over from the in-force record when body inputs are unchanged"
    missing:
      - "In work(): when sex, birth date, height, activity, goal, rate and any typed weight are unchanged from the stored profile and the in-force record is Calculated, take kcal, calculated_kcal, floor_kcal and basis_weight_kg from the record; recompute only when an input changed"
      - "A test: save a target, move the trend by under 1 kg, save a macro-only change, assert kcal and basis_weight_kg unchanged; and assert targets_view().result.kcal equals the record in force before accepting a drift"
deferred: []
human_verification:
  - test: "Targets: with a saved calculated target, add weigh-ins that move the trend about 1 kg, open Targets, compare the calorie card with the Diary 'Target' figure, then change only a macro and press Save Targets"
    expected: "Calorie card equals the Diary target; a macro-only save leaves calories and basis weight unchanged (currently expected to FAIL per CR-01)"
    why_human: "Reproduces the CR-01 path end to end in the real window"
  - test: "Targets: move the trend 2+ kg, see the drift note on Targets and after Log Weight, press Update Target, then dismiss on another run"
    expected: "Offer text names the change and new kcal; accepting dates a new record today and earlier days keep the old target; dismissing changes nothing"
    why_human: "Drift offer and Update Target were not exercised in the live check"
  - test: "Targets: weekday plan and template dialog (create Training +300 / Rest -200, assign to weekdays, Save); open the Diary on a Monday and a Sunday"
    expected: "Each weekday's Diary budget uses its own template number, raised to the floor with a note when needed"
    why_human: "Templates and weekday plan were not exercised live"
  - test: "Exercise: Edit Exercise (override, Use estimate), New Activity (custom), undo and Copy Yesterday"
    expected: "Override replaces the estimate and shows as such; Use estimate restores it; custom activity is searchable; undo removes the last change; Copy Yesterday copies exercise with food"
    why_human: "Not exercised live"
  - test: "Body: Edit Measurements from a row, Manage Measures from the More menu (add a custom measure, archive it), delete a value"
    expected: "One value per day per measure; edit and delete work; an archived measure keeps its history and leaves the pickers"
    why_human: "Not exercised live"
  - test: "Keyboard and screen reader across Targets, Add Exercise, Log Weight, Log Measurement, Body chart table view"
    expected: "Focus stays in each dialog, controls are labelled, meters and chart have text equivalents, no alarming red"
    why_human: "Accessibility cannot be asserted programmatically"
---

# Phase 4: Targets, Exercise and Body Verification Report

**Phase Goal:** User gets a safe daily calorie target and macro goals that fit their body and goal, logs exercise and body measurements, and sees what is left today and how their weight is trending.
**Verified:** 2026-11-20
**Status:** gaps_found
**Re-verification:** No, initial verification

## Goal Achievement

### Observable Truths (ROADMAP Success Criteria)

| #   | Truth | Status | Evidence |
| --- | ----- | ------ | -------- |
| 1 | User enters sex, birth date, height, weight and activity in metric or imperial, picks lose/maintain/gain at a rate, sees the computed daily target and how it was worked out; an unsafe request is adjusted and shown with the original request and reason | VERIFIED (with caveat) | `goals.rs` `compute()` (Mifflin-St Jeor, floor, Lose-rate cap, `Adjustment{original, adjusted, reason}`, `breakdown.lines`), tests `bmr_and_target`, `clamps`, `floor_never_raises_loss_above_maintenance`, `manual_below_floor`, `units_round_trip` all pass (132 tracker tests pass in this run). Live check: Targets filled and saved, Diary Remaining 1268 with formula line. Caveat: WR-01 (Maintain/Gain below floor shows a different number on Targets and Diary) and WR-04 (cleared rate box silently ignored) are real, untriaged defects. |
| 2 | Macro goals in grams or percentages or from a preset; per-weekday targets; changing targets later leaves past days judged against the target in force on that day | VERIFIED for dating and macros; see gap for the in-force display | `target_for_day`, `put_target` date records; tests `later_records_leave_earlier_days_alone`, `presets_fill_and_resolve`, `macro_modes_follow_the_right_thing`, `weekday_templates`, `accept_update_dates_a_new_target` (earlier day keeps 2503). Templates and weekday plan not exercised live (human item). |
| 3 | 100+ activities with duration, estimate for their weight, override; Diary Remaining = target + exercise - food using add-back (default 100%); each macro against its goal; no alarming red | VERIFIED | `app/data/mets.tsv` has 1,112 data rows (2024 Compendium, cited header); `exercise.rs` net `(MET-1) x kg x min/60`; `diary.rs` budget reads `target_for_day` and `addback_pct` (lines 501-514, 628); commands registered in `desktop/src-tauri/src/lib.rs` (log_exercise, edit_exercise, save_activity, delete_*); live: Bicycling 30 min at 80.6 kg gave 302 kcal net and Remaining 1570, formula line updated; protein/fat/net-carb meters seen. Edit Exercise / New Activity not exercised live. |
| 4 | Log weight, body fat and measurements (one value per day per measure, editable and deletable); weight chart with raw weigh-ins and smoothed trend over a chosen range; forecast date once there is enough data | VERIFIED | `body.rs` (`set_value`, ask-once `check_weight`, `forecast`, six ranges `2w..all`), `BodyPage.svelte` + `LineChart.svelte` (d3-scale only); live: three weigh-ins gave trend headline 81.1 kg, chart and table; `forecast_rules` test passes. Edit Measurements / Manage Measures not exercised live. |
| 5 | D-07 invariant behind GOAL-06: the target never changes by itself; update is offered then accepted | FAILED | CR-01 confirmed, see Gaps. |

**Score:** 3/4 roadmap success criteria verified outright (SC 1 carries warnings); 1 must-have (D-07 invariant) failed. 0 behavior-unverified.

### CR-01 against GOAL-06 (explicit weighing)

CONFIRMED from source, not refuted.

- The literal text of GOAL-06 ("target changes are dated, so past days are judged against the target in force on that day") IS satisfied: records are dated, a save only writes a record effective `today`, earlier days are untouched (`later_records_leave_earlier_days_alone`, `accept_update_dates_a_new_target`).
- The decision it is paired with, D-07 ("offers an update and never changes the target by itself"), is breached on the save path. Trace: `targets_view` -> `body::weight_basis(j, today)` (live trend) -> `draft_from(..., weight)` -> `preview` -> `work()` with `d.weight_edited == false` -> `basis = weight_basis(...)` and `compute(&profile, weight_kg, today)` -> `kcal` -> `TargetSet{kcal, basis_weight_kg: weight_kg, floor_kcal ...}`. The in-force record is only read for macros and templates (`in_force.as_ref()` at `spec_to_kg` / `templates_to_kg`), never for calories.
- Effects: (1) the Targets card shows a number that is not the one the Diary uses whenever the trend has moved under the drift threshold; (2) a macro, template or unit save re-bases calories and basis weight with no offer, so the later drift check measures against the new basis and the offer for the earlier movement is lost. It needs a user pressing Save, so it is not a background change, but the user never accepted a calorie change.
- Severity: BLOCKER for the D-07 invariant. It does not corrupt or lose data, and no past day is altered. The fix is small and local to `work()`.

### Required Artifacts

| Artifact | Expected | Status | Details |
| -------- | -------- | ------ | ------- |
| `app/src/tracker/goals.rs` | Engine, macros, templates, targets view, drift | VERIFIED (substantive, wired), CR-01 defect | 2,292 lines incl. tests; commands wired |
| `app/src/tracker/exercise.rs` | MET table, net kcal, override, custom activities | VERIFIED | `(MET-1)` formula line 28 |
| `app/src/tracker/body.rs` | One value/day/measure, trend, forecast | VERIFIED | forecast_rules passes |
| `app/src/tracker/diary.rs` | Budget with exercise and add-back | VERIFIED | reads in-force record per day |
| `app/src/tracker/journal.rs` | Format bump, backup/restore of new records | VERIFIED | `old_backup_formats_restore_and_upgrade`, `profile_keeps_its_own_format` pass |
| `app/data/mets.tsv` | Compendium table | VERIFIED | 1,112 rows; full table committed, permission email pending (IN-06) |
| `desktop/src-tauri/src/{goals,exercise,body,diary}.rs` | Tauri commands | VERIFIED | all registered in `lib.rs` lines 903-919 |
| `desktop/src/lib/{TargetsPage,BodyPage,DiaryPage,LineChart,LogMeasurementDialog,...}.svelte`, `api.ts` | UI | VERIFIED | routed from `App.svelte` (sections `targets`, `body`); api wrappers called (`saveTargets`, `acceptTargetUpdate`, `logExercise`, `bodyView`) |

### Key Link Verification

| From | To | Via | Status | Details |
| ---- | -- | --- | ------ | ------- |
| TargetsPage | `save_targets` / `targets_view` | `api.saveTargets`, `api.targetsView` | WIRED | lines 44, 173 |
| TargetsPage, LogWeightDialog | `accept_target_update` | `api.acceptTargetUpdate` | WIRED | the only drift writer |
| AddExerciseDialog | `log_exercise` | `api.logExercise` | WIRED | |
| BodyPage, LogWeightDialog | `body_view` | `api.bodyView` | WIRED | |
| Diary budget | in-force target | `diary.rs` 501-514 | WIRED | uses stored kcal, not live weight (hence the CR-01 mismatch with Targets) |
| Journal bundle | exercise/body/targets | backup/restore | WIRED | per tests |

### Data-Flow Trace (Level 4)

| Artifact | Data | Source | Real Data | Status |
| -------- | ---- | ------ | --------- | ------ |
| Diary Remaining | `Budget.figure` | in-force TargetSet + exercise + food | Yes | FLOWING |
| Body chart/headline | trend | journal weigh-ins via `weight_basis` | Yes (live: 81.1 kg) | FLOWING |
| Targets calorie card | `result.kcal` | recomputed from live weight, not the record | Yes but wrong source | CR-01 |

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
| -------- | ------- | ------ | ------ |
| Tracker engine, exercise, body, journal | `cargo test --no-default-features --lib tracker::` (app) | 132 passed, 0 failed | PASS |
| Whole crate and desktop (orchestrator) | `cargo test` in app (277) and desktop/src-tauri (75) | passed | PASS (orchestrator, not re-run) |
| UI static checks (orchestrator) | `npm run check`, contrast/chart/segmented/body-dialogs checks | 0 errors, exit 0 | PASS (orchestrator, not re-run) |
| CR-01 reproduction | No existing test covers it | n/a | Confirmed by reading source only; no scratch test run |

### Probe Execution

Step 7c: SKIPPED. No probe scripts declared in plans; none under `scripts/*/tests/`.

### Requirements Coverage

All 13 IDs appear in plan frontmatter and in REQUIREMENTS.md (all checked, traceability Phase 4 Complete). No orphans: BODY-04..07 map to Phase 5.

| Requirement | Source Plans | Status | Evidence |
| ----------- | ------------ | ------ | -------- |
| GOAL-01 | 04-01, 02, 03, 10 | SATISFIED | profile inputs, per-field units; tests |
| GOAL-02 | 04-01, 02, 03 | SATISFIED | `compute` + `lines` breakdown |
| GOAL-03 | 04-01, 02, 03 | SATISFIED with WR-01 caveat | floor/cap/adjustments; Maintain/Gain floor inconsistent with Diary |
| GOAL-04 | 04-01, 03 | SATISFIED | grams/percent/per-kg/presets tests |
| GOAL-05 | 04-02, 04-05 | SATISFIED | Remaining and macro meters; live check |
| GOAL-06 | 04-01, 02, 03, 08 | PARTIAL | dated records satisfied; D-07 offer-then-accept breached by CR-01 |
| GOAL-07 | 04-01, 03 | SATISFIED (templates not exercised live) | `weekday_templates`, `weekday_plan` |
| EXER-01 | 04-04, 05, 09 | SATISFIED | 1,112-row table, estimate |
| EXER-02 | 04-04, 05 | SATISFIED | override/Use estimate (not exercised live) |
| EXER-03 | 04-02, 03, 04, 05 | SATISFIED | net MET, add-back pct, live 1570 |
| BODY-01 | 04-06, 07, 08, 10 | SATISFIED | one value/day/measure, ask-once; edit/delete not exercised live |
| BODY-02 | 04-06, 07 | SATISFIED | chart, trend, six ranges |
| BODY-03 | 04-06, 07 | SATISFIED | `forecast` (IN-09 wording defect) |

### Anti-Patterns Found

No TBD/FIXME/XXX markers in the phase's files. Review findings (04-REVIEW.md, all 14 still `open`, untriaged):

| File | Finding | Severity | Impact |
| ---- | ------- | -------- | ------ |
| `app/src/tracker/goals.rs` 1121-1131 | CR-01 | BLOCKER | see Gaps |
| `goals.rs` 513-515 / 697-706 | WR-01 Maintain/Gain below floor: Targets 1,052 vs Diary 1,200 | WARNING | inconsistent numbers for small sedentary users |
| `LogMeasurementDialog.svelte` 87-94 | WR-02 "Save Anyway" survives date/measure change | WARNING | implausible weight can save unasked |
| `BodyPage.svelte` 21 | WR-03 `today` fixed at mount | WARNING | wrong day after midnight (confirmed: `const today = api.localDay()`) |
| `goals.rs` 1107 | WR-04 cleared rate box ignored silently | WARNING | edit has no effect, no message |
| IN-01..IN-09 | formatting, clipping, wiring of checks, release check for Compendium permission, etc. | INFO | none block the goal; IN-06 matters before any public release |

### Human Verification Required

See the `human_verification` frontmatter list: CR-01 reproduction, drift offer and Update Target, templates and weekday plan, Edit Exercise / New Activity / undo / Copy Yesterday, Edit Measurements / Manage Measures / delete, and keyboard and screen reader checks. These do not change the status: `gaps_found` takes precedence over `human_needed`.

### Gaps Summary

The phase delivers its four success criteria in the engine, the commands and the UI, and 132 tracker tests pass in this run. One gap blocks sign-off: CR-01. The Targets page and any Save recompute calories from the live trend weight rather than carrying the record in force, so a calculated target can move on a macro-only save with no offer, contradicting D-07. Warnings WR-01 to WR-04 are small, localized fixes that should be triaged with it (WR-01 touches the same `compute`/`weekday_plan` area, WR-04 the same `work()` function). All 14 review findings are still `open` in the disposition file.

---

_Verified: 2026-11-20_
_Verifier: Claude (gsd-verifier)_
