---
phase: 04-targets-exercise-and-body
plan: 04
subsystem: tracker-exercise-and-commands
tags: [rust, tauri-commands, journal, met, compendium, undo]
status: complete

requires:
  - phase: 04-targets-exercise-and-body
    provides: ExerciseEntry and CustomActivity shapes, body::weight_basis, the diary budget (04-01, 04-02); mets.tsv and its stand-in (04-09)
provides:
  - "tracker::exercise: net_kcal, ActivityRef, Estimate, estimate, log, edit, delete, save_activity, delete_activity, activities (Recent, My Activities, Common, ranked search), the compiled-in table loader"
  - "DayView.exercise (ExerciseSection, ExerciseView) with net total and the add-back note"
  - "DiaryUndo.before_exercise / added_exercise / before_body / added_body; undo restores them with food in one step"
  - "Copy Yesterday copies live workouts; previous_day_count counts them"
  - "Tauri commands exercise_activities, exercise_estimate, log_exercise, edit_exercise, delete_exercise, save_activity, delete_activity"
affects: [04-05 Diary exercise screens, 04-06 body log (uses the body undo lists), 04-08]

actuals:
  tokens: 19000
  tasks: 3
  commits: 5
commits: 5
plan_head_before: 2e42076beb064512a4bd9b6cdcf2bf0dec33bf61
plan_head_after: 239373b8086c4ea2a8bbae527388ecb2860508b3

tech-stack:
  added: []
  patterns:
    - "a compiled-in table behind a OnceLock where an empty table is a normal case (public stand-in), with the table passed as a parameter so tests run both ways"
    - "an edit recomputes only from the entry's own frozen basis and weight, never the live body log or table"

key-files:
  created:
    - app/src/tracker/exercise.rs
    - desktop/src-tauri/src/exercise.rs
  modified:
    - app/src/tracker/diary.rs
    - app/src/tracker/journal.rs
    - app/src/tracker/goals.rs
    - app/src/tracker/mod.rs
    - desktop/src-tauri/src/diary.rs
    - desktop/src-tauri/src/lib.rs

key-decisions:
  - "Typed search ranks (description starts with the words) first, then a recent activity, then the person's own, then table order; Recent wins ties among equal matches"
  - "A MET entry with no weight keeps est_kcal None and weight_kg None for life; editing it later never borrows a newer weight"
  - "A kcal-per-hour activity stores no weight (it needs none) and is net"
  - "Copy of a whole day copies live workouts with new uids and the same frozen values; copy of one meal copies none"
  - "estimate returns an error for a duration the log would refuse, so the page decides when to ask"

requirements-completed: [EXER-01, EXER-02, EXER-03]

coverage:
  - id: D1
    description: "Exercise logs with a frozen net estimate, unknown (never 0) with no weight, and the person's own number sticks until Use estimate"
    requirement: EXER-02
    verification:
      - kind: test
        ref: "tracker::exercise::tests::{net_formula, log_freezes_weight_and_estimate, unknown_weight_is_not_zero, override_sticks_and_use_estimate_clears, edit_uses_the_frozen_weight}"
        status: pass
    human_judgment: false
  - id: D2
    description: "Remaining follows the entry at the add-back percentage; the target never changes"
    requirement: EXER-03
    verification:
      - kind: test
        ref: "tracker::diary::tests::day_view_lists_exercise, desktop exercise::tests::exercise_moves_remaining_not_the_target"
        status: pass
    human_judgment: false
  - id: D3
    description: "The compiled table parses as 04-09 recorded (1,111 rows, unique ids, spot values) and the crate and all its tests also pass on the header-only stand-in"
    requirement: EXER-01
    verification:
      - kind: test
        ref: "tracker::exercise::tests::{table_and_spot_checks, stand_in_table_is_empty_and_refuses_compendium, hidden_rows_never_listed, compendium_log_freezes_the_row}; full app suite re-run with the stand-in swapped in (258 pass)"
        status: pass
    human_judgment: false
  - id: D4
    description: "Picker lists: Recent (8, 60 days), My Activities, Common grouped by heading, ranked search, hidden rows never shown"
    requirement: EXER-01
    verification:
      - kind: test
        ref: "tracker::exercise::tests::{activities_before_typing, search_ranks_recent_first}"
        status: pass
    human_judgment: false
  - id: D5
    description: "Delete with undo, Copy Yesterday with exercise, one undo for food and exercise, previous_day_count counts workouts, body undo lists restore"
    requirement: EXER-02
    verification:
      - kind: test
        ref: "tracker::exercise::tests::exercise_delete_and_undo, tracker::diary::tests::{copy_includes_exercise, previous_day_count_counts_exercise, undo_restores_body_lists}, desktop exercise::tests::{edit_then_undo_keeps_the_override_rules, delete_exercise_then_undo_puts_it_back, copy_yesterday_copies_exercise_and_undoes_with_food}"
        status: pass
    human_judgment: false
  - id: D6
    description: "Whether the 130 common rows (04-09) and the Exercise row wording read well on screen"
    verification: []
    human_judgment: true
    rationale: "No screen exists until 04-05"

duration: 35min
completed: 2026-11-20
---

# Phase 4 Plan 04: Exercise logic and commands Summary

**Exercise logs with a frozen net estimate from MET values and the weight on that day (unknown, never 0, with no weight), keeps the person's own number until Use estimate, deletes and copies with Copy Yesterday under one undo shared with food, and reads the cited 2024 Compendium table compiled in, with the crate and every test also passing on the empty public stand-in.**

## Accomplishments

- `exercise.rs` in the crate: `net_kcal`, `log`, `estimate`, `edit`, `delete`, `save_activity`, `delete_activity`, `activities`. Log freezes name, source, MET, weight and estimate; edit recomputes only from those frozen values.
- Diary: fifth Exercise section (`DayView.exercise`) with true minus signs, "MET 7.5" or "your estimate", "at 82.4 kg" in the person's unit, the net total and "counts as −144" under a partial add-back. Remaining moves by the entry's kcal times the add-back; the target does not.
- `DiaryUndo` now covers exercise and body lists, and `undo` restores them in the same month write as food. 04-06 can use the body lists without touching journal.rs again.
- Picker: Recent (8 distinct, 60 days, up to today), My Activities (alphabetical), Common grouped by heading in file order, and one ranked list when typing. Hidden Inactivity rows never appear.
- Public stand-in: the loader reads zero rows without a panic and refuses a Compendium id with "That activity isn't in the list.". I swapped the stand-in (from `build_mets.py --stand-in`, checked OK) over `mets.tsv`, ran the whole app suite (258 pass), then restored the file (tree clean).
- Seven desktop commands, each writing through `mutate_journal` and answering with `diary::view`.

## Task Commits

1. **Task 1 (tracer): log a custom activity, see it in the diary** - `b3f2096` (feat)
2. **Task 2 RED** - `35063d5` (test); **GREEN** - `2d3636d` (feat)
3. **Task 3 RED** - `f07d1d9` (test); **GREEN** - `239373b` (feat)

Tracer gate: auto mode is on, so the tracer's verify was re-run end to end (crate, desktop and `npm run check` all green) before expanding.

## TDD Gate Compliance

RED entries (Rust, `cargo test`, which the classifier has no adapter for, so `gsd_run check tdd-red-evidence` was not run; the failures were read by hand):
- Task 2 RED: 5 of 6 target tests failed on their own assertions against a stubbed loader and picker (row count 0 vs 6, empty groups, empty recent). `hidden_rows_never_listed` passed on the stub because it asserts absence; it does bite once rows exist (the sample table has a hidden row; the real table is checked when full).
- Task 3 RED: 7 crate tests failed on assertions (previous_day_count 0 vs 1, body list mismatch, copy count) or on the stub's `Err("todo")`; 3 desktop tests failed the same way.
GREEN commits follow each RED commit. No REFACTOR commit.

## Deviations from Plan

**1. [Rule 3 - Blocking] Visibility edits outside the listed files.** `goals::date_text` is now `pub(crate)` (reuse of "Nov 17"), `diary::shift` and `diary::HISTORY_DAYS` are `pub(crate)` (the 60-day recents), and the desktop `Logged`, `Changed`, `Undone`, `Copied` fields are `pub(crate)` so the exercise commands and tests share the types. No behaviour change.

**2. [Judgment] Search ranking order.** The plan's action text says recent first, then starts-with; its behaviour line says recent wins among equal matches. I took the second: starts-with, then recent, then own, then table order.

**3. [Rule 2] Search cap of 100 rows** so one typed letter does not send the whole table through the bridge. Not in the plan.

**4. `STAND_IN` is `#[cfg(test)]`** (only tests need to tell the table from the stand-in), avoiding a dead-code warning. The acceptance grep still matches.

**5. `NewExercise`** appears in the plan's artifact list but no action defines it; not built.

**6. Added one desktop test**, `activity_lists_read_without_writing`.

## Known Stubs

None.

## Threat Flags

None beyond the plan's register. T-04-12 (range checks, day parse, refs resolved before any write), T-04-13 (60-character name, 200 activities) and T-04-14 (values read as printed, table never written) are covered by tests.

## Risks for 04-05

- **Wire shapes differ in casing.** `ActivityRef` is snake_case (`{"compendium": "12020"}`, `{"custom": uid}`). `CustomActivity.basis` is serde's default (`{"Met": 5.8}`, `{"KcalPerHour": 600}`). `Estimate.note` is a string or null.
- **Picker modes.** A blank query returns `recent`, `mine`, `common` and empty `rows`; typed words return `rows` only. Switch on the query.
- **`exercise_estimate` returns an error** for a blank, zero or above-1,440 duration; call it only with a positive duration.
- **Edit semantics.** `kcal: null` keeps an existing override. To drop it the page must send `use_estimate: true` (clearing the Calories box in Edit Exercise should do that). A MET entry logged with no weight stays unknown when edited.
- **Public build.** With the stand-in table, Common is empty, so the picker shows only Recent and My Activities until permission arrives; design the empty state for it.
- Unknown rows have `kcal` and `kcal_text` null: print "–" with the screen-reader text.
- Copy of one meal copies no exercise; Copy Yesterday copies both and its count includes workouts.

## Self-Check: PASSED

- Files exist: `app/src/tracker/exercise.rs`, `desktop/src-tauri/src/exercise.rs`.
- Commits `b3f2096`, `35063d5`, `2d3636d`, `f07d1d9`, `239373b` are ancestors of HEAD.
- Acceptance greps met: 4 public fns in exercise.rs, `include_str!` and `STAND_IN` present, `edit` has no `weight_basis`, all seven commands registered in lib.rs.
- `cargo test` for the crate (258 pass, also with the stand-in) and the desktop crate, and `npm run check` (0 errors, 0 warnings) pass.
