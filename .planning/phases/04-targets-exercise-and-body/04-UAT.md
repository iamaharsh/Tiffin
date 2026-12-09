---
status: partial
phase: 04-targets-exercise-and-body
source: [04-VERIFICATION.md]
started: 2026-11-30T20:31:00Z
updated: 2026-11-30T20:41:00Z
---

## How these were run

Ten days after the phase closed. Driven by Claude with Playwright against the live web version
(https://tiffin.fyi, Tiffin 0.5.4) in a throwaway browser profile with the sample library. The web version
runs the same screens and the same crate as the desktop app, but a different bridge between them, so a
result here is evidence for the desktop app and not proof. **Nothing was run in the desktop window.**

## Current Test

Test 6 (screen reader) needs a person.

## Tests

### 1. Saved target is not moved by a weigh-in or a macro-only save (CR-01 closure)
expected: The calorie card equals the target in force; a macro-only save leaves calories and basis weight unchanged.
result: pass
note: "Trend moved from 80 to 81.1 kg. The card stayed at 1,856 with resting energy 1,750 before and after a macro-only save. The Diary that day showed 2,156, which is 1,856 plus the +300 Training template."

### 2. Drift offer, Update Target and dismissal
expected: The offer names the change and new kcal; accepting dates a new record today and earlier days keep the old target; dismissing changes nothing.
result: pass
note: "At 83.2 kg trend: 'Your trend weight is 3.2 kg higher. Update target to 1,901 kcal?' on Targets and after Log Weight. Escape (focus was on Not Now) left the target unchanged; the Not Now button itself was not pressed. Update Target, with the browser clock moved to Dec 1, gave 1,901 from that day and left Nov 30 at 2,156."

### 3. Templates and weekday plan
expected: Each weekday uses its own template number, raised to the floor with a note when needed.
result: pass
note: "Monday 2,156 (+300), Sunday 1,656 (-200). Changed to -600: 1,500 with 'Raised to 1,500, the lowest Tiffin sets.'"

### 4. Exercise: log, edit, Use estimate, custom activity, undo, Copy Yesterday
expected: A workout is logged with an estimate that can be overridden; undo and Copy Yesterday include it.
result: pass
note: "Fixed and released in 0.5.5 on 2026-11-30; a workout logs on the live site. Checked in full on a local web build: Built-in and custom workouts logged with an estimate; calories overridden; Use estimate restored it; delete and Undo worked; Copy the Previous Day brought the workouts. Desktop not run."
first_run: "On the live site no workout could be logged: 'DataCloneError: Failed to execute postMessage on Worker: #<Object> could not be cloned.' 130 common activities listed; 'running' returned 73."

### 5. Body: edit measurements, manage measures, delete a value
expected: One value per day per measure; edit and delete work; an archived measure keeps its history and leaves the pickers.
result: pass
note: "A row edited 83.6 to 82.5; a Calf measure added and archived (gone from the picker, 'Archived (1)'); clearing a value removed the row; focus returned to the opener. The archived measure had no values, so keeping history was not checked."

### 6. Keyboard and screen reader across Targets, Add Exercise, Log Weight, Log Measurement, chart table
expected: Focus stays in each dialog, controls are labelled, meters and chart have text equivalents, no alarming red.
result: pass
reported: "Owner ran Narrator across the pages on 2026-12-09 and reported it went well."
note: "Seen in passing: focus moved into New Template and Log Measurement and returned to the opener from New Template, Log Weight, Edit measurements and Manage Measures; controls had accessible names. No screen reader was used and the chart table was not read."

## Also seen (success criteria)

- Criterion 1: the shown numbers match a hand calculation (1,750 resting, 2,406 maintenance, 1,856 target). An unsafe 2 kg a week was limited to 0.5 kg with both the request and the reason shown. ft/in and lb were not tried.
- Criterion 4: the trend and chart show. The goal forecast was not checked (no goal weight set).

## Found during these checks (web only, not Phase 4 alone)

1. **Saving an edited recipe fails** with the same DataCloneError.
2. **Diary macro figures are unreadable**: values print as e.g. `1.100000023841858` and overlap each other.

Causes:
- `desktop/src/web/transport.ts` `callWorker` posted the screen's live `$state` objects to the worker, which cannot copy them. Tauri turns arguments into JSON first.
- `desktop/commands/src/lib.rs` `dispatch` answered through `serde_json::to_value`, which widens `f32` to `f64`. Tauri writes the text directly.

Fixed on 2026-11-30 and released in 0.5.5: `callWorker` sends a JSON copy, and answers go through `as_sent` with serde_json's `float_roundtrip` in the web build. A local web build was then swept (diary, exercise, recipes, pasted import, groceries, pantry, menus, foods, body, backup, restore, rollback, photo, self-tests) with no further errors. Online import and search were not exercised (they need the helper).

The desktop app is not affected by either; its shell tests pass (27), and it was not run.

## Summary

total: 6
passed: 5
issues: 0
pending: 1
skipped: 0
blocked: 0
