---
phase: 04-targets-exercise-and-body
plan: 03
subsystem: targets-page-ui
tags: [svelte, runes, tauri-commands, draft-module, macro-editor, weekday-plan]
status: complete

requires:
  - phase: 04-targets-exercise-and-body
    provides: targets_view, targets_preview, save_targets, accept_target_update and their wire types (plan 04-02)
  - phase: 04-targets-exercise-and-body
    provides: --tile-targets, --targets-ink, the target icon and the contrast-check pairs (plan 04-10)
provides:
  - "Targets page: About You (per-field units), Calorie Target with its working, adjustments, My Own Number, Add back exercise, drift note, Earlier Targets"
  - "Shared MacroEditor and TemplateDialog (with nested Delete Template confirm), Weekday Plan grid"
  - "targets.svelte.ts draft module with targetsDirty, adoptSaved, discard and template helpers"
  - "api.ts mirror of the goals wire types and the four commands; Section gains 'targets'"
  - "TemplateRow.macros in the crate so a template's editor shows the crate's readouts"
affects: [04-05 Diary budget display (Set Your Targets opens this page), 04-07 Body page (reuses the page shell pattern)]

actuals:
  tokens: 14500
  tasks: 3
  commits: 4
plan_head_before: ef1de39c06fcae9896eb75e117933257c3e86dd5
plan_head_after: 1a83db83d62c642a28d5571fc94cc4617f14936e

tech-stack:
  added: []
  patterns:
    - "a runes module holds the unsaved draft, so leaving a page keeps the edits and no leave-guard dialog is needed"
    - "change-only recalculation behind a seq guard; a unit flip adopts the crate's converted figures from the newest answer"
    - "each number box keeps its own unit; the unit picker shows the chosen unit and the box catches up when the crate answers"

key-files:
  created:
    - desktop/src/lib/TargetsPage.svelte
    - desktop/src/lib/targets.svelte.ts
    - desktop/src/lib/MacroEditor.svelte
    - desktop/src/lib/TemplateDialog.svelte
  modified:
    - desktop/src/lib/api.ts
    - desktop/src/App.svelte
    - desktop/src/lib/Sidebar.svelte
    - desktop/src/lib/Segmented.svelte
    - app/src/tracker/goals.rs

key-decisions:
  - "An emptied macro box is sent as -1 and an unusable calorie change as 1,000,000, so the crate answers with its own sentence; the wire types have no way to say empty (tagged shortcut in targets.svelte.ts)"
  - "Changing a macro's mode empties its box: the old number meant something else (grams are not percent), and the crate says what is missing"
  - "Macro readouts, the total and the day-number text are hidden until a calorie target exists, because the crate computes macros against 0 kcal otherwise and 0 g would be misleading"
  - "The weekday grid still lists Monday to Sunday before a target exists; the labels fall back to local names because the crate returns no week rows without a target"

requirements-completed: [GOAL-01, GOAL-02, GOAL-03, GOAL-04, GOAL-06, GOAL-07, EXER-03]

coverage:
  - deliverable: "The page does no maths: no toFixed, no kcal arithmetic, no unit conversion, no {@html}"
    human_judgment: false
    verification:
      - kind: command
        ref: "grep -cE 'toFixed|\\{@html' on TargetsPage, MacroEditor and TemplateDialog prints 0; MacroEditor's maths grep prints 0"
        status: pass
  - deliverable: "Svelte and TypeScript type and style gate"
    human_judgment: false
    verification:
      - kind: command
        ref: "npm --prefix desktop run check: 152 files, 0 errors, 0 warnings"
        status: pass
  - deliverable: "Targets and Body tiles and inks still pass contrast in both themes"
    human_judgment: false
    verification:
      - kind: command
        ref: "node desktop/tools/contrast-check.mjs: 0 FAIL lines; tile-targets and tile-body present"
        status: pass
  - deliverable: "MacroEditor renders the crate's readouts, per-lb label, one Fills the rest, preset buttons and one message tied to its row"
    human_judgment: false
    verification:
      - kind: command
        ref: "throwaway server-render check (10 assertions, not committed)"
        status: pass
  - deliverable: "A template row carries its own macro readouts and messages"
    human_judgment: false
    verification:
      - kind: test
        ref: "app/src/tracker/goals.rs#a_template_row_carries_its_own_macro_readouts"
        status: pass
  - deliverable: "Interactive form behaviour: unit flips, presets, weekday selects, template dialog, drift flow, light and dark at 720 and 1180 px"
    human_judgment: true
    verification:
      - kind: manual
        ref: "Tasks 2 and 3 human-check blocks in 04-03-PLAN.md (collected for end-of-phase UAT)"
        status: not-run

duration: 25 min
started: 2026-11-20T07:17:00Z
completed: 2026-11-20T07:43:00Z
---

# Phase 4 Plan 03: Targets page Summary

**The Targets page is live in the sidebar after Diary: a person fills in About You in metric or imperial, sees the calculated target with its working and every safety adjustment, sets macros with four modes and presets, plans weekdays with templates, and saves once, against a draft that survives leaving the page.**

## Performance

- **Duration:** about 25 min
- **Tasks:** 3 of 3 (Task 1 a tracer)
- **Files:** 4 created, 5 modified (+1,157 lines)
- **Checks:** `npm run check` 0 errors 0 warnings; contrast check all pass; crate 240 tests pass, desktop crate 62 pass

## Accomplishments

- **Tracer (Task 1).** Sidebar row, route, `api.ts` mirror, draft module and a page that opens, previews on change behind a `seq` guard, shows the figure and the five "how it was worked out" lines, one notice per adjustment ("You asked for X. Tiffin uses Y." from the two crate fields), and saves through `save_targets` with the ask-once weight question turning the primary into Save Anyway. The save bar shows only while the draft differs from what is saved, and `holdsUnsaved(targetsDirty)` makes an update install wait even while the page is closed.
- **Per-field units (Task 1).** Height, weight, rate and goal weight each have their own picker. A flip sets the chosen unit and the next newest answer's `inputs` replace that field (and the macros and templates for weight), so the page does no conversion and typing elsewhere is never overwritten.
- **Macros and weekday plan (Task 2).** One `MacroEditor` for the default plan and the template dialog: Grams, Percent of calories, Grams per kg or lb for protein, Fills the rest for one of carbs or fat, the crate's readout and total, the crate's message tied to its row, four presets that fill the boxes and lock nothing. `TemplateDialog` edits a copy and previews it with the page's draft, so its day number and readouts are the crate's; Delete Template asks in a nested confirm.
- **Rest of the calorie card (Task 3).** Calculated / My Own Number, the calculated figure marked "for reference", Add back exercise, the drift note with Update Target only (no dismiss, nothing stored), Earlier Targets in a native `details`, and the read-only profile state.

## Task Commits

| Task | Commit | Type | What |
|------|--------|------|------|
| 1 (tracer) | `d75a068` | feat | Targets page end to end: About You, calorie target with its working, Save Targets |
| 2 (crate) | `cd1c977` | feat | `TemplateRow.macros` so a template's editor has the crate's readouts |
| 2 | `39c10c9` | feat | MacroEditor, TemplateDialog, Weekday Plan |
| 3 | `1a83db8` | feat | My Own Number, add-back, drift note, Earlier Targets, rate and goal weight |

Tracer gate: Task 1's `<verify>` (`npm run check`) was re-run before expanding and the production build passed: "Tracer verified end-to-end, expanding". The page was not driven in a running window (see Not run).

## Decisions Made

See `key-decisions`. The two worth the owner's eye: an emptied macro box is sent as `-1` (and a bad calorie change as `1,000,000`) so the crate's own sentence is shown; and changing a macro's mode clears its box rather than carrying a number that now means something else.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 2 - missing functionality] A template's macros had no crate readouts**
- **Found during:** Task 2
- **Issue:** `TemplateRow` carried only text, so the template dialog's `MacroEditor` could show no per-row readout or message without the page computing them.
- **Fix:** Added `macros: MacroResult` to `TemplateRow` (one field, one assignment) with a test written first (RED was a compile error on the missing field).
- **Files modified:** app/src/tracker/goals.rs
- **Commit:** cd1c977

**2. [Rule 2 - accessibility] An unselected required Segmented had no Tab stop**
- **Found during:** Task 1 (Sex starts with no choice)
- **Issue:** every segment had `tabindex -1`, so a keyboard user could not reach Sex.
- **Fix:** with no option selected the first segment is the Tab stop and the arrows start from either end. `node desktop/tools/segmented-check.mjs` still passes.
- **Files modified:** desktop/src/lib/Segmented.svelte
- **Commit:** d75a068

**3. [Rule 1 - sequencing] Rate per week and Goal weight were first written in Task 3's commit**
- **Found during:** Task 3 read-through
- **Issue:** both About You fields were in Task 1's scope but missing from its commit.
- **Fix:** added with the Task 3 commit; no behaviour was released in between.
- **Commit:** 1a83db8

### Plan readings

- **My Own Number shows no working lines.** The crate returns `lines` only for a calculated target, so with My Own Number the card keeps the calculated figure ("Calculated for you: 2,475 kcal", marked "for reference") but not the five working lines. Showing them would need the crate to return them for a manual target.
- **Template day note.** The template dialog shows the crate's "= 2,400 kcal" beside the offset but no separate raise-to-floor note: `TemplateRow` has none. The weekday grid shows that note per day.
- **The Per-kg label follows `per_kg_unit`**, which the crate sets to the weight unit after a flip; that is the unit the stored numbers are written in.
- **Required-field and range messages show once a field is touched or Save was pressed**, so an empty page does not open covered in warnings.

**Total deviations:** 3 auto-fixed, 4 plan readings. **Impact:** none on scope; one Rust field added, otherwise inside the planned files (plus Segmented).

## Not run

- Every plan `human-check` (interactive form behaviour, light and dark at 720 and 1180 px, the drift flow over several weigh-ins, Delete Template, Esc in the dialog) needs a person at the running app; there is no UI test framework and no browser can drive the Tauri window from here. They stay for the end-of-phase UAT.
- `cargo test` in `app/` was run with `--no-default-features --lib --bins --tests` (doctests need rustdoc, which this toolchain lacks).

## Known Stubs

None. No placeholder data reaches the page; the only constants are the weekday names used as labels before the crate has week rows, and the `-1` / `1,000,000` sentinels documented in `targets.svelte.ts`.

## Threat Flags

None. T-04-09 is met (text interpolation only; the `{@html}` grep prints 0 for all three new components). T-04-10 is met (`holdsUnsaved(targetsDirty)` in App.svelte). No new endpoint, auth path or file access was added.

## Handoff Notes for 04-04 and 04-05

- The Diary's "Set Your Targets" action (04-05) can open this page with `onsection('targets')`; the page opens at the top every time and its draft survives.
- `targetsDirty` is a module-level function, so any page can ask whether Targets has unsaved edits.
- Nothing in this plan changed `DiaryPage` or the crate's diary budget. A drifted target shows both the card's figure (formula on the trend weight) and the drift sentence; only Update Target moves the diary's number.
- Risk for 04-04: none from this plan; the exercise crate work does not touch `TargetsDraft`. `addback_pct` is already read and written by this page.

## Self-Check: PASSED

- Files exist: `desktop/src/lib/TargetsPage.svelte`, `desktop/src/lib/targets.svelte.ts`, `desktop/src/lib/MacroEditor.svelte`, `desktop/src/lib/TemplateDialog.svelte`.
- Commits `d75a068`, `cd1c977`, `39c10c9`, `1a83db8` are ancestors of HEAD.
- `npm --prefix desktop run check`: 0 errors, 0 warnings. `node desktop/tools/contrast-check.mjs`: 0 FAIL. `cargo test --no-default-features --lib --bins --tests` in `app/`: 240 passed. `cargo test --lib --bins --tests` in `desktop/src-tauri`: 62 passed.
- Acceptance greps met: Task 1 (1, 4, 1, 3, 1, 0, 1), Task 2 (4, 1, 1, 1, 0), Task 3 (1, 1, 0).
