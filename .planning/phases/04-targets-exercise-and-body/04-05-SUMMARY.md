---
phase: 04-targets-exercise-and-body
plan: 05
subsystem: diary-budget-and-exercise-ui
tags: [svelte, diary, meter, exercise, dialogs]
status: complete

requires:
  - phase: 04-targets-exercise-and-body
    provides: DayView.budget and exercise fields (04-02, 04-04), the seven exercise commands (04-04), the Targets page and Section 'targets' (04-03)
provides:
  - "Diary summary bar with Remaining, the crate's formula line, the template tag and protein, net carbs and fat meters"
  - "Meter.svelte (role meter, 4px, amber cap when over), reusable by Phase 5"
  - "Exercise section after Snacks, Add Exercise, Edit Exercise and New Activity dialogs"
  - "api.ts types and wrappers for budget and exercise"
affects: [04-06 body log (Log Weight button joins the Diary header), 04-07, 04-08, Phase 5 Home]

actuals:
  tokens: 11400
  tasks: 3
  commits: 5
commits: 5
plan_head_before: 87edc583dcf74ace04ea1116810b32bfa94f6107
plan_head_after: b974bf31be1a59f7a841b4027568a3b3a96b70af

tech-stack:
  added: []
  patterns:
    - "the page prints the crate's figures and sentences; the one ratio it computes is a meter's bar width"
    - "Add Exercise keeps the Recent list as it was at open (a snapshot) so rows do not move under the pointer"

key-files:
  created:
    - desktop/src/lib/Meter.svelte
    - desktop/src/lib/AddExerciseDialog.svelte
    - desktop/src/lib/EditExerciseDialog.svelte
    - desktop/src/lib/NewActivityDialog.svelte
  modified:
    - desktop/src/lib/DiaryPage.svelte
    - desktop/src/lib/SourceTag.svelte
    - desktop/src/lib/api.ts
    - desktop/src/App.svelte
    - app/src/tracker/diary.rs
    - app/src/tracker/exercise.rs

key-decisions:
  - "Over budget and over a macro goal are amber words (--warn) with no sign, icon or red; --heart appears only on the delete actions"
  - "Edit Exercise sends kcal only when there is an own number and use_estimate when an own number was cleared, so an untouched estimate stays an estimate"
  - "The no-target line sits in the formula line's place under the cells, not inside the cell row, so it can be a full sentence with a button"

requirements-completed: [GOAL-05, EXER-01, EXER-02, EXER-03]

coverage:
  - id: D1
    description: "Remaining, formula line, template tag and meters print the crate's numbers; over is amber words"
    requirement: GOAL-05
    verification:
      - kind: grep
        ref: "no var(--heart), toFixed or transition in DiaryPage/Meter; npm run check 0 errors"
        status: pass
    human_judgment: true
    rationale: "Layout at 720/900/1180 px, light and dark, needs eyes (no UI test framework, no browser tool in this run)"
  - id: D2
    description: "Exercise section, Add Exercise, Edit Exercise and New Activity flows"
    requirement: EXER-01
    verification:
      - kind: test
        ref: "tracker::diary::tests::exercise_row_carries_minutes_and_the_frozen_line, tracker::exercise::tests::activities_before_typing (custom rows carry their value)"
        status: pass
    human_judgment: true
    rationale: "Dialog flow, keyboard loop and undo across the page are the plan's human checks"

duration: 45min
completed: 2026-11-20
---

# Phase 4 Plan 05: Diary exercise UI Summary

**The Diary now shows what is left today (Remaining, the crate's formula line, the weekday template tag, protein / net carbs / fat meters in calm amber words when over) and has a fifth Exercise section with Add Exercise, Edit Exercise and New Activity dialogs that print the crate's net estimates and keep the person's own number until Use estimate.**

## Accomplishments

- Summary bar: Remaining cell first (crate label, figure, sentence; "Over by" in amber), the crate's formula line with the raise note and the "Add a weight to estimate exercise calories." line, and a `Meter` under protein, net carbs and fat with "/ 150 g" or "over by 12 g" in the unit slot.
- No target: one Fine line with a ghost Set Your Targets that opens the Targets page (through the same guarded navigation the sidebar uses); a day before the first target says "No target was set for this day."
- Exercise section: net total with "net" and "counts as", rows with Compendium/Custom and edited tags, "–" with hidden "no weight on record", Delete with the shared undo bar, empty line.
- Add Exercise: Recent / My Activities / Common Activities, ranked search, estimate with working and weight lines, own number, stays open with "Added {name}", empty states for no match and for an empty list (public stand-in).
- Edit Exercise and New Activity per the UI-SPEC, including Delete Activity's confirm.

## Task Commits

1. **Task 1 (tracer): Remaining, formula line, meters** - `7a6d883`
2. **Task 2: Exercise section and Add Exercise** - `aec100e`
3. **Crate support for Task 3 (two small additions, see deviations)** - `0504bc0`, `d03950f`
4. **Task 3: Edit Exercise and New Activity** - `b974bf3`

Tracer gate: auto mode is on, so the tracer's verify (`npm run check`, plus the acceptance greps) was re-run before expanding; both passed.

## Deviations from Plan

**1. [Rule 2 - Missing data] `ExerciseView` gained `minutes` and `frozen_text`.** Edit Exercise needs the duration as a number and the crate's own "kept as they were" sentence (MET and weight, a custom rate, or no weight on record). Without them the page would parse "45 min" and build sentences, which the plan forbids. Added in `app/src/tracker/diary.rs` with a test (`exercise_row_carries_minutes_and_the_frozen_line`); `exercise::trim` is now `pub(crate)`. Commit `0504bc0`.

**2. [Rule 2 - Missing data] `ActivityRow` gained `basis` (custom rows only).** The edit pencil must open Edit Activity with the activity's value, and no command returns the profile's activities. Added with an assertion in `activities_before_typing`. Commit `d03950f`.

**3. [Rule 2] Sentences for two budget states.** `budget_note` is only set for "before"; for "never" and "unavailable" the crate has no text, so the page carries "Set a daily calorie target to see what's left each day." and "Your targets can't be read right now, so the daily budget isn't shown." (static copy, no numbers).

**4. [Judgment] SourceTag change moved into Task 1** (it needs the template tag and a `title`); `tag` is `FoodTag | string` and a `title` prop was added.

**5. [Judgment] Use estimate is staged, not previewed.** The page cannot work out the frozen-basis estimate (the entry carries only the override once one exists), so Use estimate empties the box (placeholder "Estimated when you save") and the crate recomputes on Save Changes. For a row with no override the box shows the current figure as a hint, which is stale until saved if the duration is changed.

**6. [Judgment] The no-target line replaces the Remaining cell by sitting under the cells in the formula line's slot** rather than inside the cell row, so it can wrap and hold the Set Your Targets button.

**7.** `ongoto` in App.svelte reuses the sidebar's guarded navigation (`busyEditing`, `parkReview`, scroll reset) instead of the plan's bare `section = s`.

**8.** The plan's `onerror` prop on Edit Exercise is not declared (nothing used it).

## Known Stubs

None.

## Threat Flags

None. T-04-15 holds: text interpolation only, no `{@html}` in any new or changed component (grep 0). T-04-16: the page sends numbers; the crate validates.

## Verification

- `npm run check`: 0 errors, 0 warnings. Crate tests 259 pass; desktop crate 68 pass. Contrast tool passes.
- Not run: the three human checks (Add Exercise flow, Edit/New Activity flow, narrow layout) and the browser check from CLAUDE.md. No browser tool was available in this run and the page needs the Tauri backend, so these are left for end-of-phase UAT.

## Risks for later plans

- Log Weight (04-06) adds a button to the Diary header; the bar and `.nav` wrap rules are in `DiaryPage.svelte`.
- The seven cells shrink to about 84px at the 840px column; "over by 12 g" wraps under the figure there. Check at 720, 900 and 1180px (the plan's backstop).
- Edit Exercise placeholder for an un-overridden row is the figure at open time; it does not follow a changed duration until saved.

## Self-Check: PASSED

- Files exist: Meter, AddExerciseDialog, EditExerciseDialog, NewActivityDialog under `desktop/src/lib/`.
- Commits `7a6d883`, `aec100e`, `0504bc0`, `d03950f`, `b974bf3` are ancestors of HEAD.
- Acceptance greps met for all three tasks; `npm run check` and both crate suites pass.
