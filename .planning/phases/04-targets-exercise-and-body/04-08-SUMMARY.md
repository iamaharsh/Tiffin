---
phase: 04-targets-exercise-and-body
plan: 08
subsystem: body-log-dialogs-and-ui-review
tags: [svelte, body, weight, measurements, accessibility, ui-review]
status: complete

requires:
  - phase: 04-targets-exercise-and-body
    provides: log_measure, edit_measurements, undo_body, save_measure, archive_measure, Row.values (04-06, 04-07); accept_target_update and the drift offer (04-03)
provides:
  - "Log Weight dialog in the Diary header: viewed-day weigh-in, ask-once Save Anyway, drift result step with Not Now and Update Target"
  - "Edit Measurements dialog opened from a Body table row: exact prefill, cleared box is null, one Undo"
  - "Manage Measures dialog from the Body More menu: add, archive, restore, never delete"
  - "desktop/tools/body-dialogs-check.mjs, a server-render check of the three dialogs"
  - "The merged UI review of this phase's Svelte work (below)"
affects: [04 verification and UAT, Phase 5 Home and Reports]

actuals:
  tokens: 14500
  tasks: 3
  commits: 3
commits: 3
plan_head_before: 4db5f7647656d5e4ba74356061ef96db506af8ae
plan_head_after: 78ab2de6eb71c5b830e87837d17576d6920c37bd

tech-stack:
  added: []
  patterns:
    - "the result step of a dialog replaces its form in place; focus moves to the safe button and the result is its aria-describedby"
    - "a scripted server render (body-dialogs-check.mjs) in the chart-check pattern"

key-files:
  created:
    - desktop/src/lib/LogWeightDialog.svelte
    - desktop/src/lib/EditMeasurementsDialog.svelte
    - desktop/src/lib/ManageMeasuresDialog.svelte
    - desktop/tools/body-dialogs-check.mjs
  modified:
    - desktop/src/lib/DiaryPage.svelte
    - desktop/src/lib/BodyPage.svelte

key-decisions:
  - "Edit Measurements prefills from BodyRow.values and sends only the boxes that changed; a cleared box is sent as value null"
  - "Update Target message uses TargetsView.result.kcal_text from accept_target_update (the crate's formatted figure), so no number formatting in Svelte"
  - "A table row opens Edit Measurements through a real button in its date cell (Enter, Space, Tab) plus a click on the whole row, instead of tabindex and a button role on the tr"

requirements-completed: [BODY-01, GOAL-06]

deviations:
  - "[Rule 2 - Missing critical functionality] body-dialogs-check.mjs added so the two 'test' prohibitions (no target change without Update Target, no measure delete) and the exact-prefill data-safety rule have a repeatable check; the project has no JS test framework"
  - "[Rule 1 - Bug] Two keyboard and screen-reader focus losses found by the UI review fixed in files this plan created (see UI review)"

coverage:
  - id: D1
    description: "Log Weight opens from the Diary header for the viewed day, prefilled when a weight exists, asks once, refuses an impossible value inline, toasts 'Logged {text} for today' with Undo"
    requirement: BODY-01
    verification:
      - kind: command
        ref: "npm --prefix desktop run check (0 errors, 0 warnings); acceptance greps; body-dialogs-check"
        status: pass
  - id: D2
    description: "Drift result step: Not Now never changes the target, Update Target is the only caller of acceptTargetUpdate"
    requirement: GOAL-06
    verification:
      - kind: test
        ref: "node desktop/tools/body-dialogs-check.mjs (acceptTargetUpdate called once, inside updateTarget; notNow and save never call it)"
        status: pass
  - id: D3
    description: "Edit Measurements prefills the exact stored numbers, one Undo for the whole save"
    requirement: BODY-01
    verification:
      - kind: test
        ref: "body-dialogs-check.mjs renders 174.04 lb and 84.37 cm and asserts the boxes hold 174.04 and 84.37, not 174.0 or 84.4; crate test row_values_carry_the_stored_number_so_an_edit_never_rounds_it (04-07)"
        status: pass
  - id: D4
    description: "Manage Measures adds, archives and restores; no delete action exists"
    requirement: BODY-01
    verification:
      - kind: test
        ref: "body-dialogs-check.mjs (Archive Measure only on own measures, Restore in a details disclosure, no delete or remove text)"
        status: pass
  - id: D5
    description: "Both UI reviewers ran over this phase's Svelte files; merged list below; high and access-blocking findings fixed"
    verification:
      - kind: command
        ref: "npm run check, contrast-check, chart-check, segmented-check, body-dialogs-check all pass"
        status: pass
  - id: D6
    description: "Rendered, keyboard-only, screen-reader, 720px and 1180px, light and dark, 11:30 pm and year-boundary checks in the running app"
    verification:
      - kind: human
        ref: "Task 2 and Task 3 human-checks, collected for the end-of-phase UAT"
        status: pending

duration: about 90min
completed: 2026-11-20
---

# Phase 4 Plan 08: Log Weight, Edit Measurements, Manage Measures and the UI review Summary

**Weight can be logged from the Diary header for the viewed day (asked once when it looks wrong, with the drift offer in place), a Body row opens Edit Measurements that saves or clears a whole day with one Undo from the exact stored numbers, Manage Measures adds, archives and restores your own measures without ever deleting one, and both UI reviewers have been through this phase's screens.**

## Performance

- 3 task commits. `npm run check` 0 errors 0 warnings; `contrast-check.mjs` no FAIL; `chart-check.mjs`, `segmented-check.mjs` and the new `body-dialogs-check.mjs` pass. No Rust changed, so the crate and desktop test suites were not re-run.

## What was built

- **Task 1, tracer (5696adf):** `LogWeightDialog.svelte` and the Diary header button. The dialog reads `bodyView('all')` once for the person's unit and the day's exact stored weight, logs with `logMeasure(day, today, 'weight', ...)`, shows the crate's question in an alert notice with Save Anyway, shows an impossible value with `aria-invalid`, and on a drift stays open on a result step (check, "Saved 78.9 kg for today.", the crate's drift sentence in a `--well` note, Not Now, Update Target). Esc and a click outside are Not Now there. The page reloads the day after either outcome so exercise estimates follow the new weight.
- **Task 2 (b46935d):** `EditMeasurementsDialog.svelte` (`Dialog wide`, one labelled box per table column, prefilled from `row.values`, only changed boxes sent, one Undo through `undo_body`), `ManageMeasuresDialog.svelte` (eight built-ins, own measures with Archive Measure, Add a measure, Archived disclosure with Restore Measure, Done Managing Measures), and the Body page: rows open Edit Measurements, a 32px "More body actions" button opens a Menu with Manage Measures. Archive toasts "Archived {name}" with an Undo that restores it.
- **Task 3 (78ab2de):** the review below, two fixes, and `body-dialogs-check.mjs`.

## UI review

Run on: TargetsPage, MacroEditor, TemplateDialog, DiaryPage, Meter, AddExerciseDialog, EditExerciseDialog, NewActivityDialog, BodyPage, LineChart, LogMeasurementDialog, LogWeightDialog, EditMeasurementsDialog, ManageMeasuresDialog and the new tokens in app.css.

How each ran:
- **web-design-guidelines:** the current Vercel rules fetched from the skill's source URL, checked against every file above by grep and reading (icon-only buttons, labels, outline removal, transitions, placeholders, number alignment, reduced motion, hover and focus states, overflow handling).
- **Impeccable audit:** `impeccable detect` over the same files returned no findings; the audit's five dimensions were then read by hand. Contrast pairs come from `contrast-check.mjs` (all PASS, including both tile pairs and `--ink-3` on `--page` and `--well` in both themes).
- **Impeccable critique** (Targets, Diary budget bar, Body): ran single-context, **degraded** (no sub-agent tool, and the Tauri bridge does not run in a plain browser, so nothing was inspected rendered). The critique is of the source and the UI-SPEC only, and no snapshot was persisted.

Merged list, ranked (reviewer in brackets):

| # | Sev | Finding | Reviewer | Status |
|---|-----|---------|----------|--------|
| 1 | High | Log Weight result step: the form is replaced, so focus fell out of the dialog and a screen reader heard nothing of "Saved" or the drift sentence | Impeccable (a11y keyboard/focus); web-design-guidelines (focus) | Fixed: focus moves to Not Now (the safe choice), which has `aria-describedby` on the result and the drift text |
| 2 | High | Manage Measures: pressing Archive or Restore removes the focused button, so keyboard focus was lost mid-task | Impeccable (keyboard); web-design-guidelines (focus) | Fixed: focus moves to the next button in that list, else the Name box |
| 3 | Med | A `tr` with a click handler has no keyboard route; the plan's "row is a button" cannot be done on a `tr` without breaking table semantics | web-design-guidelines (`<div onClick>` rule); Impeccable (semantic HTML) | Fixed in 04-08 Task 2: real `<button>` in the row header cell with an "Edit measurements for {date}" name, plus a click on the whole row |
| 4 | Med | Archive's Undo toast sits behind the modal Manage Measures dialog and cannot be pressed until it closes (toast lasts 10 s) | Impeccable (critique, flow) | Left, not blocking: Restore Measure in the same dialog is the equivalent, and Done closes the dialog with the toast still up if under 10 s. Recommend: keep |
| 5 | Low | `Meter` sets `aria-valuenow` above `aria-valuemax` when over the goal (the words in `aria-valuetext` carry the meaning) | web-design-guidelines | Left |
| 6 | Low | Search field placeholder "Search activities" has no ellipsis | web-design-guidelines | Left: the UI-SPEC copy contract fixes this string |
| 7 | Low | Text fields show their ring on `:focus`, not `:focus-visible` (TargetsPage `.in`, MacroEditor, Add Exercise bar) | web-design-guidelines | Left: a ring on click is normal for text fields, a replacement ring is present everywhere `outline: none` is used |
| 8 | Low | Chart overlay `role="application"` has only the default focus outline | Impeccable | Left: the outline is visible; Show as Table is the screen-reader path |
| 9 | Low | Body rows show the hover wash in read-only mode though they do nothing | Impeccable (critique) | Left |
| 10 | Low | LogMeasurementDialog "Already logged" only knows days inside the page's range | Impeccable | Left: existing `shortcut:` comment from 04-07 |

Where they disagree: none. Found clean: no `transition: all`, no icon-only button without a name, every input has a label or `aria-label`, every `outline: none` has a replacement, no raw-HTML rendering in any new component (T-04-22), no red used for weight, over-budget or drift states, `.num` uses tabular figures, the UI-SPEC tokens, four type sizes and spacing scale are kept.

Still to do by a person in the running app (UAT): keyboard-only and screen-reader run, light and dark at 720px and 1180px, the 11:30 pm weigh-in and the year-boundary chart labels, and the chart and tile look.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 2 - Missing critical functionality] body-dialogs-check.mjs**
- **Found during:** Task 3 (the plan marks two prohibitions `verification: test` but the project has no JS test framework).
- **Fix:** a server-render check in the segmented-check pattern: exact prefill of 174.04 lb and 84.37 cm, empty box for no value, archive-only on own measures, no delete text, `acceptTargetUpdate` only inside `updateTarget`.
- **Files modified:** desktop/tools/body-dialogs-check.mjs
- **Commit:** 78ab2de

**2. [Rule 1 - Bug] Focus lost in Log Weight's result step and after Archive or Restore**
- **Found during:** Task 3 review. **Fix:** see findings 1 and 2. **Commit:** 78ab2de

### Other departures

- **Row editing** is a button in the date cell plus a whole-row click, not `tabindex` on the `tr` (finding 3).
- **Update Target toast** uses `kcal_text` from the crate's answer rather than `drift.kcal`, so the figure is formatted by the crate ("1,890").
- **Built-in vs own measures** in Manage Measures is by position (the crate lists its eight first), marked with a `shortcut:` comment, because `MeasureOption` carries no flag.
- **Browser check not run:** the Tauri `invoke` bridge is absent in a plain browser, so the Playwright check of the new dialogs could not render real data; the server-render check and `npm run check` stand in, and the in-app pass is collected for UAT.

## Known Stubs

None.

## Threat Flags

None. T-04-22: every new component interpolates text only. T-04-23: `acceptTargetUpdate` is called only from the Update Target handler (checked by body-dialogs-check).

## Issues and notes for the UAT

- Human checks from Task 2 and Task 3 are open (multi-step Diary and Body flows; keyboard, screen reader, theme, 720px, time-of-day).
- Not run here: the Rust test suites (no Rust changed).

## Self-Check: PASSED

- Files: LogWeightDialog.svelte, EditMeasurementsDialog.svelte, ManageMeasuresDialog.svelte, body-dialogs-check.mjs, DiaryPage.svelte, BodyPage.svelte: FOUND.
- Commits: 5696adf, b46935d, 78ab2de are ancestors of HEAD.
- Verify: npm run check (0 errors, 0 warnings), contrast-check, chart-check, segmented-check, body-dialogs-check all pass; Task 1 and 2 acceptance greps meet their conditions.
