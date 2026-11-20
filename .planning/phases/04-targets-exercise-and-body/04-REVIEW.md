---
phase: 04-targets-exercise-and-body
reviewed: 2026-11-20T00:00:00Z
depth: standard
files_reviewed: 40
files_reviewed_list:
  - app/src/tracker/body.rs
  - app/src/tracker/diary.rs
  - app/src/tracker/exercise.rs
  - app/src/tracker/goals.rs
  - app/src/tracker/journal.rs
  - app/src/tracker/mod.rs
  - app/tools/build_mets.py
  - desktop/package.json
  - desktop/src-tauri/src/body.rs
  - desktop/src-tauri/src/diary.rs
  - desktop/src-tauri/src/exercise.rs
  - desktop/src-tauri/src/goals.rs
  - desktop/src-tauri/src/lib.rs
  - desktop/src-tauri/src/settings.rs
  - desktop/src/App.svelte
  - desktop/src/app.css
  - desktop/src/lib/AddExerciseDialog.svelte
  - desktop/src/lib/BodyPage.svelte
  - desktop/src/lib/DiaryPage.svelte
  - desktop/src/lib/EditExerciseDialog.svelte
  - desktop/src/lib/EditMeasurementsDialog.svelte
  - desktop/src/lib/Icon.svelte
  - desktop/src/lib/LineChart.svelte
  - desktop/src/lib/LogMeasurementDialog.svelte
  - desktop/src/lib/LogWeightDialog.svelte
  - desktop/src/lib/MacroEditor.svelte
  - desktop/src/lib/ManageMeasuresDialog.svelte
  - desktop/src/lib/Meter.svelte
  - desktop/src/lib/NewActivityDialog.svelte
  - desktop/src/lib/Segmented.svelte
  - desktop/src/lib/Sidebar.svelte
  - desktop/src/lib/SourceTag.svelte
  - desktop/src/lib/TargetsPage.svelte
  - desktop/src/lib/TemplateDialog.svelte
  - desktop/src/lib/api.ts
  - desktop/src/lib/targets.svelte.ts
  - desktop/tools/body-dialogs-check.mjs
  - desktop/tools/chart-check.mjs
  - desktop/tools/contrast-check.mjs
findings:
  critical: 1
  warning: 4
  info: 9
  total: 14
  necessity: 1
status: issues_found
---

# Phase 4: Code Review Report

**Reviewed:** 2026-11-20
**Depth:** standard
**Files Reviewed:** 40
**Status:** issues_found

## Summary

I reviewed the goal engine, exercise, body log, journal format bump and backup/restore bundle, the Tauri command layer, the wire types in `api.ts`, and the Svelte pages and dialogs. I read the `build_mets.py` parser and the three check scripts less closely.

What holds up:
- Every new write command goes through `mutate_journal`, and none touches `library.json`.
- Day, uid and range inputs are validated at the crate boundary.
- The Rust serde shapes match `api.ts`: the adjacent-tagged `MacroMode`, the externally tagged `ExerciseBasis`, the snake_case `ActivityRef`, and the `2w`/`1m` range renames.
- The journal and profile format bumps copy the old file to history first. Backup and restore round-trip exercise, body and targets, and the sync-folder copy stays clear of them.
- Weight and height units convert through single constants.
- I found no data-loss or silent-corruption bug in the journal write path.

The main defect is that the Targets page and Save work from the live trend weight, not from the target in force. That breaks the "never changes by itself" decision (D-07). There are also a floor inconsistency for Maintain and Gain goals, a stale-day problem on the Body page, and an ask-once gap in Log Measurement. The three browser findings from the orchestrator are all confirmed in source and listed as Info.

Necessity (category 4) was assessed, using `necessity-review.md`, and gave one Info finding (IN-04).

## Critical Issues

### CR-01: The Targets page shows a recomputed calorie target, not the one in force, and any save silently re-bases it

**File:** `app/src/tracker/goals.rs:1121-1131` (and `1299-1307`, `1401-1430`)
**Issue:** `work()` recomputes the calculated target with `compute(&profile, weight_kg, today)`. `weight_kg` is the live `weight_basis` (the trend weight). `targets_view` builds its draft from the same live weight, then calls `preview`. So for a calculated target the card shows today's recomputed number, not the saved record in force, which the Diary budget uses. Two consequences:

1. **Display mismatch.** The saved target was built on 82 kg and the trend is now 78 kg, but the Targets page shows the 78 kg figure ("In use from Nov 1" under a different number) while the Diary says Target 2,503. The draft equals the saved draft, so no unsaved-changes bar appears and nothing marks the figure as not in force.
2. **Silent re-base on any save.** `draft_from` yields a draft identical to the saved one, so a macro tweak, a template edit or a unit flip makes the page dirty. Save then writes `kcal: k` from the recomputed breakdown as a new record effective today. Weight drift of a few hundred grams moves the stored target by tens of kcal, and below the D-07 threshold (max 2 kg or 2.5%, and 25 kcal) the user never saw an offer.

D-07 and GOAL-06 say the target is never changed by the app itself, and an update is offered and accepted explicitly. `accept_update` and `drift_parts` implement that offer, but `save` bypasses it. The existing drift test (`accepting_a_drift_dates_a_new_target`) never checks that `view.result.kcal` equals the saved record before acceptance, so it did not catch this.

**Fix:** For `TargetSource::Calculated`, take the number from the saved record in force when the draft's body inputs (sex, birth date, height, activity, goal, rate, a typed weight) are unchanged from the saved profile. Recompute only when one of them changed. For example, in `work()`:

```rust
let inputs_changed = d.weight_edited || profile_differs(&profile, &stored) || in_force.is_none();
// Unchanged inputs: keep the record in force, so a macro or template edit does not re-base the calories.
let breakdown = match (&in_force, inputs_changed) {
    (Some(set), false) if set.manual_kcal.is_none() => Ok(breakdown_from_record(set)),
    _ => compute(&profile, weight_kg, today),
};
```

When `inputs_changed` is false, `basis_weight_kg`, `floor_kcal` and `calculated_kcal` should also be carried over from the record. Add a test: save a target, add weigh-ins that move the trend by 1 kg (below the drift threshold), save a macro-only change, and assert `kcal` and `basis_weight_kg` are unchanged.

## Warnings

### WR-01: A Maintain or Gain target below the floor shows one number on Targets and another on the Diary

**File:** `app/src/tracker/goals.rs:513-515` with `697-706`
**Issue:** Only a Lose request is guarded by the floor, so Maintain and Gain return `(requested, floor)`. `requested` can be below `floor` for a small, sedentary person. For example, a 70-year-old woman, 45 kg and 150 cm, mostly sitting, has maintenance 1,052 and a floor of 1,200. The record stores `kcal = 1052, floor_kcal = 1200`. `weekday_plan` then raises any day below `floor_kcal` even with no template, so the Targets page says 1,052 and every Diary day says 1,200 with "Raised to 1,200, the lowest Tiffin sets". The same hole exists for Gain when `maintenance + gain` is under the floor. The test `maintain is never floored` asserts only `breakdown.kcal`, so the mismatch is untested.

**Fix:** Make the floor the same for every goal in `compute`, and keep the maintenance guard for Lose only. The simplest option is to store `floor_kcal = min(floor, maintenance)` for Maintain and Gain too, so `weekday_plan` never lifts a no-template day above the target:

```rust
} else {
    (requested, floor.min(requested))
};
```

Add a Diary-level test (`day_target`) for the 45 kg / 150 cm Maintain case.

### WR-02: Log Measurement keeps "Save Anyway" when the date or measure changes after the confirm question

**File:** `desktop/src/lib/LogMeasurementDialog.svelte:87-94` (handlers at `46-49`)
**Issue:** `confirm` is cleared only by `oninput` on the value box and by the unit segmented control. The Date input and the Measure select have no such handler. The question is tied to a specific day's previous weigh-in ("That's 70 kg less than your last weigh-in"). If the person changes the day, the next Save still sends `confirmed = true` for a day that was never asked about, and an implausible weight is saved with no prompt. The Log Weight dialog fixes its day, so it does not have this gap.

**Fix:** Reset the question on both controls, for example `oninput={edited}` on the date input and `onchange={edited}` on the select. Clear it in the same place as `invalid`.

### WR-03: The Body page's "today" is fixed at mount and goes stale past midnight

**File:** `desktop/src/lib/BodyPage.svelte:21`
**Issue:** `const today = api.localDay();` is read once. The Diary and Targets pages both re-read it on `visibilitychange`, but Body does not. Leave Body open overnight and "Log Measurement" opens on yesterday, the future-day limit (`max={today}`) is a day behind, and the chart's right edge never moves. The code comment above that line names the failure it prevents: "a stale day is how a value lands on the wrong date".

**Fix:** Make it state and refresh it as the other two pages do:

```ts
let today = $state(api.localDay());
function visible() { if (document.visibilityState === 'visible') today = api.localDay(); }
// <svelte:document onvisibilitychange={visible} />, and add `today;` to the load $effect's dependencies
```

### WR-04: Clearing the weekly rate box is ignored without any message

**File:** `app/src/tracker/goals.rs:1107`
**Issue:** `kg_value(...)?` returns `None` when `d.rate.value` is `None`, and `.unwrap_or(stored.rate_kg_week)` then silently keeps the stored rate. The Rate custom box is editable, so a cleared box (`numOf` gives `null`) raises no problem, `can_save` stays true, and the card keeps showing the old rate. The user cannot tell that their edit had no effect. The goal-weight field, by contrast, treats `None` as "none".

**Fix:** When the goal is not Maintain and `d.rate.value` is `None`, add `problem("rate", "Enter how much you want to change each week.")` and keep `can_save` false.

## Info

### IN-01: Diary "Remaining" prints no thousands separator while the formula line and Targets do

**File:** `desktop/src/lib/DiaryPage.svelte:318` (crate side: `app/src/tracker/diary.rs`, `Budget.figure`)
**Issue:** Confirmed. `Budget.figure` is a bare `Option<i32>` and the page prints `{b.figure}`, giving "1268" next to a formula line from `kcal_text` that reads "1,268". The Calories cell (`val()` at line 281) and macro grams use the same unformatted pattern, so the whole summary bar is inconsistent. The page header says it does no formatting and prints what the crate returns.
**Fix:** Add `figure_text: Option<String>` to `Budget`, set from `goals::kcal_text(r.abs())`, mirror it in `api.ts`, and print it. Do the same for the calories total, or give `Totals` a text field.

### IN-02: Body table header renders "WEIGHTkg"

**File:** `desktop/src/lib/BodyPage.svelte:221`
**Issue:** Confirmed. `{c.name}{#if c.unit_text} <span class="unit">…` puts the space at the start of an `{#if}` block, and Svelte 5 trims it. `BodyPage.svelte` has no `.unit` rule, so nothing separates the name from the unit. The Edit Measurements dialog has the same markup, but its `.unit` rule gives colour only. It is a flex label with no gap, so it probably renders the same way.
**Fix:** Add `th .unit { margin-left: 4px; }` to the page styles, or use `&nbsp;` inside the span. Apply the same fix in `EditMeasurementsDialog.svelte:86`.

### IN-03: The macro-mode select clips "Percent of calories" at 1180 px

**File:** `desktop/src/lib/MacroEditor.svelte:126` and `150`
**Issue:** Confirmed. The select is fixed at `width: 144px` and the grid column is `144px`. At 14.5px with the arrow and padding, "Percent of calories" needs about 170 px.
**Fix:** Set the column and `select.mode` to `176px` (or `min-width: 144px; width: max-content`), and check that the stacked layout under 640 px still fits.

### IN-04: `accept_update` has an unused `_now` parameter

**File:** `app/src/tracker/goals.rs:1389` (callers `desktop/src-tauri/src/goals.rs:39`, tests)
**Category:** necessity
**Issue:** Phantom parameter: the function writes no timestamp (a `TargetSet` has none), so every caller computes `model::now_secs()` and passes it for nothing. Evidence: `_now` is never read in the body, and `TargetSet` has no `modified` field.
**Fix:** Drop the parameter and the `now_secs()` argument at the three call sites.

### IN-05: The scripted checks are not wired into `npm run check`, and a types package sits in `dependencies`

**File:** `desktop/package.json:11` and `24-27`
**Issue:** `body-dialogs-check.mjs`, `chart-check.mjs` and `contrast-check.mjs` say "run after any change", but `check` runs only `svelte-check` and `tsc`, so they will drift. `@types/d3-scale` is a build-time type package and belongs in `devDependencies`.
**Fix:** Add `"check:ui": "node tools/body-dialogs-check.mjs && node tools/chart-check.mjs && node tools/contrast-check.mjs"` and move `@types/d3-scale` to `devDependencies`.

### IN-06: The full Compendium table is committed while permission to embed is still "reply pending"

**File:** `app/data/mets.tsv:7` and `app/tools/build_mets.py:24`
**Issue:** The file header says permission must be settled "before any public release" and that public snapshots ship the stand-in. The repository is a public MIT snapshot, so this rests on the release process swapping the file. Nothing in the build or tests fails if the full table is shipped, because `full_table()` is `cfg(test)` only.
**Fix:** Add a release-time check, for example a `--check-release` mode in `build_mets.py` that fails when the file is not the stand-in. Confirm the snapshot script runs it.

### IN-07: `goals.rs` is about 1,430 lines of production code in one file

**File:** `app/src/tracker/goals.rs`
**Issue:** The formula and clamps, the macro resolver, the weekday plan, and the whole Targets page view-model and save path (draft, preview, `Work`, `draft_from`, drift) live in one module, plus about 860 lines of tests. CR-01 sits in the seam between the engine and the page view-model.
**Fix:** Move the draft, preview, view and save code (line 788 onward) to `tracker/targets.rs`, leaving `goals.rs` as the pure engine. Do this when CR-01 is fixed, not before.

### IN-08: Edit Exercise refuses durations under one minute that the crate accepts

**File:** `desktop/src/lib/EditExerciseDialog.svelte:69`
**Issue:** `min="1"` makes the browser block submit for 0.5 minutes, while `check_minutes` accepts any value above 0. A workout stored with a fractional duration (for example from a Workouts import later) cannot be saved from this dialog.
**Fix:** Use `min="0.01"` (or drop `min` and let the crate answer).

### IN-09: The forecast says "Not enough data yet." when the trend is moving away from the goal

**File:** `app/src/tracker/body.rs:784-786`
**Issue:** The code returns `NOT_ENOUGH` for the "wrong direction" case, which is not true: there is enough data and it says the opposite. The code comment calls this deliberate ("no new wording"). It is a calm-tone choice but it misleads. D-23 says to show "Not enough data yet" only when there is too little data.
**Fix:** Return `None` for the wrong-direction case (no sentence), or add a neutral line such as "Your trend isn't heading toward your goal yet."

---

_Reviewed: 2026-11-20_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_
