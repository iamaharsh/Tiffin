---
phase: 03-food-diary
plan: 05
subsystem: diary
tags: [tauri, rust, svelte, meal-plan, local-day, gap-closure]

requires:
  - phase: 03-food-diary
    provides: "planned_for and log_planned_in in desktop/src-tauri/src/diary.rs (03-02, 03-04)"
provides:
  - "Overview.today is the viewer's local calendar day number, the same number the diary compares Meal.day with"
  - "overview command takes the webview's local day and returns Result<Overview, String>"
  - "Tests for local day behind UTC, ahead of UTC, across a year end, an invalid day, and saved Meal.day left as stored"
affects: [03-food-diary, meals-planner, groceries]

actuals:
  tokens: 2600
  tasks: 2
  commits: 2
plan_head_before: 7de40259d4d4c28b244bcd2b14cd88a835691824
plan_head_after: 2548b3366c092914f16740df10ce33fd0c13ae9f

tech-stack:
  added: []
  patterns:
    - "Thin tauri command plus a testable builder (overview / overview_of), the same shape diary.rs uses"
    - "The shell supplies the local day string; the page does no day arithmetic"

key-files:
  created: []
  modified:
    - desktop/src-tauri/src/lib.rs
    - desktop/src/lib/api.ts
    - desktop/src-tauri/src/diary.rs
    - .planning/phases/03-food-diary/03-REVIEW-DISPOSITION.md

key-decisions:
  - "No migration of saved Meal.day values: each keeps its stored number and its calendar date; the overview only reads. Reversible, nothing is written."
  - "WR-04 and the Groceries/Pantry UTC day stay out of scope and open"

requirements-completed: [DIARY-10]

coverage:
  - id: D1
    description: "The Meals planner's Today is the diary's local day, so Log Today's Planned Meals lists and logs the meal the planner shows as Today"
    requirement: "DIARY-10"
    verification:
      - kind: unit
        ref: "desktop/src-tauri/src/diary.rs#planner_today_is_the_diary_local_day"
        status: pass
    human_judgment: false
  - id: D2
    description: "Saved Meal.day values are untouched and library.json is byte-identical after the planner and the diary read it"
    requirement: "DIARY-10"
    verification:
      - kind: unit
        ref: "desktop/src-tauri/src/diary.rs#stored_meal_days_keep_their_calendar_date"
        status: pass
    human_judgment: false
  - id: D3
    description: "In a real time zone west of UTC after UTC midnight, the Meals Today column matches the Diary date and Log Today's Planned Meals picks up a meal added on Today"
    requirement: "DIARY-10"
    verification: []
    human_judgment: true
    rationale: "Needs a real clock, a time zone and the planner screen (03-VERIFICATION.md human_verification item 4)"

duration: 12min
completed: 2026-11-17
status: complete
---

# Phase 3 Plan 05: Planner Today Is the Diary's Local Day Summary

**The Meals planner's Today now comes from the same local-day string the diary uses (`tracker::diary::day_number`), so Log Today's Planned Meals lists and logs exactly the meals the planner shows as Today, west or east of UTC and across a year end (CR-01 closed).**

## Performance

- **Duration:** ~12 min
- **Tasks:** 2 of 2
- **Files modified:** 4 (no files created)

## Accomplishments

- `overview` now takes `today: String` (the webview's local YYYY-MM-DD) and returns `Result<Overview, String>`. A new `overview_of(s, today)` builds the view and sets `Overview.today = tracker::diary::day_number(today)?`, replacing `model::today()` (the UTC day).
- `api.overview()` sends `{ today: localDay() }`. `App.svelte` is unchanged: MealsPage, MenusPage and MealDialog already read `ov.today` (3 props), and the value they get is now the local day.
- `planner_today_is_the_diary_local_day` is a table over three cases, each on its own temp dir and state: local behind UTC (2026-11-13 at UTC-5), ahead of UTC (2026-11-14 at UTC+5:30) and a year end (2026-12-31 at UTC-5, where no `2027-01.json` month file is created). It also checks that an invalid day ("2026-02-30") is refused with "isn't a valid date" and never falls back to the UTC day.
- `stored_meal_days_keep_their_calendar_date` proves a meal stored on the old UTC "Today" keeps its number, is listed under its own date, and that `library.json` bytes are unchanged.
- CR-01 recorded as `fixed` by 03-05 in `03-REVIEW-DISPOSITION.md` (open 12 -> 11). WR-04 is left open on purpose.

## Task Commits

1. **Task 1: tracer, overview takes the local day** - `10fabc0` (fix)
2. **Task 2: edge cases, saved days untouched, CR-01 fixed** - `2548b33` (test)

## Decisions Made

- **No migration of saved `Meal.day` values (data safety).** `Meal.day` stays a calendar day number and the planner shows each number under the same date as before (`api.dayLabel` formats in UTC, which is pure calendar arithmetic). Only the column marked "Today" moves. A meal saved through MealDialog's "Today" during the mismatch hours looks exactly like one deliberately planned for the next day, so any rewrite would move meals the person placed on purpose. Nothing is written, so a later migration stays possible. No format bump (`git diff --quiet 6d4ea86 -- app/src` exits 0).
- **Out of scope, left as follow-ups:** WR-04 (`planned_for` offers a recipe with an empty uid that `log_planned_in` refuses; stays `open`), the Groceries "This Week / Next 7 Days" picks (`grocery.rs`) and the Pantry expiry `today`, which still use the UTC day, the first-run sample library's meals planted on `model::today()`, and a window left open across local midnight keeping the old Today until the next `refresh()`.

## User-visible consequence

One time only, and only for meals saved before this fix. A meal someone saved on MealDialog's default "Today" during the mismatch hours was stored on the UTC day. After the fix it keeps that stored date, so it shows one column after the new Today (saved in the evening west of UTC) or one column before it (saved in the early morning east of UTC). Log Today's Planned Meals does not pick it up on the day the person meant, because it offers a meal only on the day its stored date is local today. A meal one column after Today is offered on that later day. A meal one column before Today is never offered again. Nothing is lost: the meal stays on the Meals page, and the Meals page's existing move action can move it, or it can be logged by hand. New meals land on the local Today.

## Deviations from Plan

None - plan executed exactly as written.

**Total deviations:** 0. **Impact:** none.

## Verification

- `cargo test --manifest-path desktop/src-tauri/Cargo.toml --lib`: 56 passed, 0 failed (both new tests ok).
- `cargo test --manifest-path app/Cargo.toml --all-targets`: 189 passed, 0 failed, 2 ignored.
- `cargo test --manifest-path desktop/src-tauri/Cargo.toml --all-targets`: 56 passed (lib), 0 tests in the bin target, 0 failed.
- `npm --prefix desktop run check`: 147 files, 0 errors, 0 warnings.
- All acceptance greps pass: `today: model::today()` count 0, `today={ov.today}` count 3, CR-01 row `fixed | 03-05`, WR-04 row still `open`.

## Open human check

Not run by this agent (needs a real clock and time zone): on a `--data-dir` copy, never `%APPDATA%\RecipeBox`, set Windows to a zone west of UTC after UTC midnight (for example US Eastern at 20:00 or later) and run `npm.cmd run tauri dev` in `desktop/`. Confirm the Meals page's Today column shows the same date as the Diary's date button, and that a recipe added to the plan on "Today" is listed by More > Log Today's Planned Meals and lands in today's diary under its meal slot. Earlier planned meals must still sit under the dates they showed before. This is the one-time consequence above, not a failure, for a meal saved on "Today" before the fix. Recorded for the end-of-phase UAT (03-VERIFICATION.md human_verification item 4).

## Known Stubs

None.

## Threat Flags

None. T-03-22 (the `today` argument) is mitigated by `Day::parse` through `day_number` and a test for "2026-02-30". T-03-23 (saved `Meal.day`) is mitigated by no migration plus the byte-identical `library.json` test.

## Self-Check: PASSED

- FOUND: desktop/src-tauri/src/lib.rs, desktop/src/lib/api.ts, desktop/src-tauri/src/diary.rs, .planning/phases/03-food-diary/03-REVIEW-DISPOSITION.md
- FOUND commits: 10fabc0, 2548b33
