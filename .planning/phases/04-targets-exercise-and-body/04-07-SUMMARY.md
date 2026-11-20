---
phase: 04-targets-exercise-and-body
plan: 07
subsystem: body-page-and-line-chart
tags: [svelte, body, chart, d3-scale, accessibility]
status: complete

requires:
  - phase: 04-targets-exercise-and-body
    provides: body_view, log_measure, undo_body and the Chart, Row, MeasureOption types (04-06); --tile-body, --body-ink and the trend icon (04-10); the Targets sidebar row (04-03)
provides:
  - "Body page: trend-first headline, rate, forecast and note, range picker (2W to All), chart panel, Show as Table, measurement table"
  - "Log Measurement dialog with the ask-once Save Anyway flow and an Undo toast"
  - "LineChart.svelte, reusable over day numbers, importing only scaleLinear from d3-scale"
  - "desktop/tools/chart-check.mjs, a scripted server render of the chart"
  - "Row.values (exact numbers per cell) in the crate and api.ts, for 04-08's Edit Measurements"
affects: [04-08 Log Weight, Edit Measurements and Manage Measures, Phase 5 Home and Reports charts]

actuals:
  tokens: 9200
  tasks: 3
  commits: 4
commits: 4
plan_head_before: 9a936585550cd7ef39c22483a6b486ef6895297c
plan_head_after: ce0281856830210657dd3b14e3dd6255ddaffc88

tech-stack:
  added:
    - "d3-scale 4.0.3 (exact) with d3-array 3.2.5, d3-color 3.1.1, d3-format 3.1.3, d3-interpolate 3.0.2, d3-time 3.1.1, d3-time-format 4.1.1, internmap 2.0.3"
    - "@types/d3-scale 4.0.9 (exact) with @types/d3-time 3.0.4"
  patterns:
    - "the page prints the crate's numbers and sentences; the chart maps them to pixels and nothing else"
    - "a scripted server render (chart-check.mjs) in the segmented-check pattern"

key-files:
  created:
    - desktop/src/lib/BodyPage.svelte
    - desktop/src/lib/LogMeasurementDialog.svelte
    - desktop/src/lib/LineChart.svelte
    - desktop/tools/chart-check.mjs
  modified:
    - app/src/tracker/body.rs
    - desktop/src/lib/api.ts
    - desktop/src/App.svelte
    - desktop/src/lib/Sidebar.svelte
    - desktop/package.json
    - desktop/package-lock.json

key-decisions:
  - "d3-scale 4.0.3 was approved by the owner on 2026-11-20 at the blocking-human legitimacy checkpoint (relayed by the orchestrator); the orchestrator ran the install and committed it as 54d5b36"
  - "Body rows carry exact numbers in the person's unit (Row.values), so Edit Measurements prefills from numbers, never from the rounded cell text"
  - "Chart height switches to 224px from the wrapper's measured width (under 640px), not a CSS container query, because the SVG needs a pixel height"
  - "The chart's keyboard overlay is a role=application div over the SVG (an img cannot hold focusable children); the Show as Table path is the screen-reader route to every point"

requirements-completed: [BODY-01, BODY-02, BODY-03]

deviations:
  - "[Rule 2 - Missing critical functionality] Row.values added to the crate and api.ts (commit 91782c6)"
  - "Install done by the orchestrator, not the executor (54d5b36)"

coverage:
  - id: D1
    description: "Body rows carry the stored value in the person's unit at full precision, so a save from the dialog never rounds what was logged"
    requirement: BODY-01
    verification:
      - kind: test
        ref: "tracker::body::tests::row_values_carry_the_stored_number_so_an_edit_never_rounds_it"
        status: pass
  - id: D2
    description: "Body page: empty state, trend headline with accessible name, forecast and note, measurement table with sticky date column, load error with Try Again, read-only notice"
    requirement: BODY-02
    verification:
      - kind: command
        ref: "npm --prefix desktop run check (0 errors, 0 warnings); acceptance greps for the copy strings"
        status: pass
  - id: D3
    description: "Log Measurement with ask-once Save Anyway, Already logged line, Undo toast"
    requirement: BODY-01
    verification:
      - kind: command
        ref: "npm run check; crate and desktop tests for the commands (04-06)"
        status: pass
  - id: D4
    description: "LineChart uses only scaleLinear, draws dots, trend path over existing points, dashed goal line, role img label, table mode, empty and one-point states, no NaN, no red"
    requirement: BODY-02
    verification:
      - kind: command
        ref: "node desktop/tools/chart-check.mjs (16 PASS lines)"
        status: pass
  - id: D5
    description: "d3-scale installed at exact versions with signatures verified and only d3-*, internmap and types added"
    verification:
      - kind: command
        ref: "npm audit signatures: 62 verified registry signatures, 34 verified attestations; npm ls d3-scale --all"
        status: pass
  - id: D6
    description: "Visual and interaction quality of the chart in the running app, both themes, 720 and 1180px, pointer and arrow keys, Show as Table focus"
    verification:
      - kind: human
        ref: "Task 3 human-check, collected for the end-of-phase UAT"
        status: pending

duration: about 75min of work across the checkpoint pauses
completed: 2026-11-20
---

# Phase 4 Plan 07: Body page and LineChart Summary

**The Body page leads with the weight trend, its weekly rate and the goal forecast, logs measurements with an ask-once weight check and Undo, and draws weigh-ins and the trend on a reusable LineChart that imports only scaleLinear from d3-scale, with a range picker (2W to All) and a Show as Table path.**

## Performance

- 3 tasks plus one data-safety fix, 4 task commits (the install commit 54d5b36 is the orchestrator's and is counted in the 4).
- Crate tests: 277 passed, 2 ignored (unchanged ignores). Desktop: 75 passed. `npm run check` 0 errors, 0 warnings. `contrast-check.mjs` no FAIL. `chart-check.mjs` and `segmented-check.mjs` pass.

## What was built

- **Data-safety fix (Rule 2, 91782c6):** `Row.values: Vec<Option<CellValue>>` (`{ value, unit }`, the person's unit at full precision) lines up with `Row.cells`. `UnitIn` now serialises. A crate test logs 174.04 lb and 84.37 cm, reads the cells ("174.0 lb", "84.4 cm"), takes the values, saves them back through `set_day`, and checks the stored kg and cm are unchanged within 1e-9. 04-08 must prefill Edit Measurements from `values`.
- **Task 1, tracer (9c9a969):** api types and wrappers, the sidebar row after Targets, the route, `BodyPage.svelte` and `LogMeasurementDialog.svelte`.
- **Task 2:** the legitimacy checkpoint (below).
- **Task 3 (ce02818):** `LineChart.svelte`, the range picker (visible 2W..All with hidden full names), the chart panel, Show as Table / Show Chart with focus moved to the swapped-in content, and `chart-check.mjs`.

## Package legitimacy checkpoint

The blocking-human checkpoint was shown to the owner with the `npm view` evidence: d3-scale 4.0.3 published 2026-11-03 (17 days before), ISC, SLSA provenance, published by GitHub Actions for the d3 maintainers, no install scripts on any d3-* package. The owner replied "approved 4.0.3" on 2026-11-20. The reply reached me through the orchestrator; I did not act on it until the orchestrator had run the install itself. I checked the result in the repo rather than trusting the message: `git show --stat 54d5b36` touches only `desktop/package.json` and `desktop/package-lock.json`; `package.json` holds `"d3-scale": "4.0.3"` and `"@types/d3-scale": "4.0.9"` with no caret; the lockfile gained only d3-array, d3-color, d3-format, d3-interpolate, d3-scale, d3-time, d3-time-format, internmap, @types/d3-scale and @types/d3-time.

`npm --prefix desktop audit signatures`: 62 verified registry signatures, 34 verified attestations (re-run by me after the install). `npm --prefix desktop ls d3-scale --all`:

```
d3-scale@4.0.3
  d3-array@3.2.5 (internmap@2.0.3), d3-format@3.1.3, d3-interpolate@3.0.2 (d3-color@3.1.1),
  d3-time-format@4.1.1 (d3-time@3.1.1), d3-time@3.1.1
@types/d3-scale@4.0.9 (@types/d3-time@3.0.4)
```

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 2 - Missing critical functionality] Numeric values on body rows**
- **Found during:** hand-over from 04-06 (its notes flagged it).
- **Issue:** `Row.cells` are display strings, so 04-08's Edit Measurements would prefill by parsing them and round a stored value (a lb entry) to 0.1 on save.
- **Fix:** `CellValue` and `Row.values` in the crate, mirrored in `api.ts`, with the round-trip test above.
- **Files modified:** app/src/tracker/body.rs, desktop/src/lib/api.ts
- **Commit:** 91782c6

### Other departures

- **Install by the orchestrator.** The plan has the executor install after approval; the orchestrator installed (54d5b36) and I verified it.
- **Error wording in Log Measurement.** The crate's validation messages (those starting "That " or "A body measurement") show inline with `aria-invalid`; any other failure shows the declared "Couldn't save that change: {reason}. Your body log is unchanged, so try again." This is a prefix test on the crate's text, a small shortcut until the crate returns a typed error.
- **Chart height** switches at a measured wrapper width of 640px, not the page column's container width, so a 640 to 704px column draws 224px high a little early.

## Known Stubs

None.

## Threat Flags

None. T-04-SC is mitigated (checkpoint, exact versions, signatures, only `scaleLinear` imported). T-04-20: every new component interpolates text only (no raw HTML); chart labels are SVG text content.

## Issues and notes for 04-08 and the UAT

- Not done here: the in-app visual and interaction check (chart in both themes at 720 and 1180px, hover and arrow keys, tooltip never covering its point, focus after the toggle, the 1,000-row table and ten-row sidebar backstops). The Tauri `invoke` bridge does not run in a plain browser, so this waits for the UAT in the dev app.
- Log Measurement ignores the `drift` offer (the spec puts it on Log Weight and Targets). 04-08's Log Weight must show it.
- "Already logged for this day" only knows days inside the chosen range; an older day is replaced by the crate without that line (marked with a `shortcut:` comment).
- Rows are not yet buttons: Edit Measurements and the More menu (Manage Measures) are 04-08.

## Self-Check: PASSED

- Files: BodyPage.svelte, LogMeasurementDialog.svelte, LineChart.svelte, chart-check.mjs, app/src/tracker/body.rs, package.json: FOUND.
- Commits: 91782c6, 9c9a969, 54d5b36, ce02818 are ancestors of HEAD.
- Verify commands: chart-check (all passed), npm run check (0 errors, 0 warnings), audit signatures (62 and 34 verified), crate tests 277 passed, desktop tests 75 passed, contrast-check no FAIL; all Task 3 acceptance greps meet their conditions.
