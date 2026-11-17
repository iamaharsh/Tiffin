# Phase 4: Targets, Exercise and Body - Research

**Researched:** 2026-11-17
**Domain:** Calorie and macro target engine, MET-based exercise energy, body log with weight trend, all stored in the existing journal (Rust crate `recipe_box` + Tauri 2 + Svelte 5)
**Confidence:** MEDIUM-HIGH (storage and code patterns verified in this repo; the safety numbers beyond the cited ones are design choices tagged `[ASSUMED]`)

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

**Carried forward (locked in ROADMAP.md, STATE.md, research and earlier phases; do not re-open)**
- The profile and dated target records go in `journal\profile.json` (`tracker::journal::Profile`, PROFILE_FORMAT 1 today; extend it with serde defaults and a format bump that goes through the snapshot path). Exercise and body records go in the journal month files. Writes go through `mutate_journal`.
- Extend `journal::bundle_from_disk`, `check_bundle`, `restore_bundle` and the 02-02 backup and restore tests, so that exercise and body records are backed up, restored by "everything", and kept out of folder sync.
- The formula is Mifflin-St Jeor × activity factor, adjusted for the goal rate. The activity level means daily life without logged workouts, and the profile screen says so in one line.
- Exercise adds net `(MET − 1) × kg × hours`, labelled in the app. The add-back percentage defaults to 100%.
- Floors, the rate cap, the minimum age and the BMI guard are clamped in the `recipe_box` crate, never in the UI. When a request is adjusted, the app shows the original, the result and the reason. Research confirms the exact floors (1200/1500 kcal or 0.8 × BMR) and the cap wording.
- Targets are dated. A past day is judged against the target in force on that day, and history is never recomputed from today's weight.
- Body values are stored canonically (kg, cm, as `f64`) and converted only at the edge. A rate is never stored without its unit.
- The shell sends the local day to every exercise and body command (TRK-02).
- MET values come from the 2024 Adult Compendium, are cited and unaltered, live in `app/data/mets.tsv`, and the file header records the version. Email the maintainers before any public release (STATE.md).
- The weight trend is an EWMA. Charts are a reusable SVG component that uses only d3 scales.
- Rust returns display-ready view structs, and the UI does no nutrition or target maths. Nothing uses alarming red.

**Targets page and profile**
- **D-01:** A new **Targets** sidebar page (`Section` gains `'targets'`). The profile (sex, birth date, height, activity level, goal) is at the top, then the calorie target with a "how it was worked out" breakdown (BMR, activity, goal adjustment, any clamp), then macros and the weekday plan. Settings does not hold targets.
- **D-02:** **Per-field unit pickers.** Height has its own cm or ft/in picker, and weight, the goal rate and the goal weight each have a kg or lb picker. Each field's chosen unit is remembered in the profile, and values are still stored canonically.
- **D-03:** Sex is **Male / Female / Other**. Other uses the midpoint offset (−78) and says so. The researcher picks the floor rule for Other (for example the midpoint or the higher floor) and states it.
- **D-04:** The goal rate is Lose / Maintain / Gain with presets (0.25, 0.5, 0.75 or 1 kg per week, and the lb equivalents 0.5, 1, 1.5 or 2) plus a custom box. There is also an optional **goal weight**, which the forecast needs (D-17).
- **D-05:** A **manual calorie target** ("Use my own number") is allowed. The calculated value and its breakdown still show for reference. A manual number below the floor is raised to the floor and the reason is shown, the same rule as for goal rates.

**Weight as the formula input**
- **D-06:** **The body log is the only source of weight.** A weight typed on the Targets page is saved as today's weigh-in. The formula uses the trend weight once there are enough weigh-ins, and the latest weigh-in before that. There is no separate profile weight. — **Reversibility:** costly — `profile.json` and the goal engine are built around reading weight from the body log; adding a separate field later means a migration and deciding which one wins.
- **D-07:** When the trend weight drifts from the weight the current target was built on, the app **offers** an update and never changes the target by itself. A quiet note on the Targets page, also shown after logging a weight, says for example "Your trend weight is 2.1 kg lower. Update target to 1,890 kcal?" Accepting it creates a new dated target effective today. The researcher or planner picks the drift threshold.

**Macros**
- **D-08:** Protein can be set as **g per kg (or g/lb) of body weight**, alongside grams and percent. With protein set this way, fat and carbs can fill the remaining calories.
- **D-09:** Each macro keeps the mode the user chose. In percent mode the grams rescale when the calorie target changes, in grams mode the grams stay fixed and the shown percent changes, and in g/kg mode the grams follow the weight. Every macro shows grams, percent and kcal together (4/4/9). Percent mode must still sum to 100%.
- **D-10:** The presets (balanced, high-protein, low-carb, keto) fill in the fields. They do not lock a mode.

**Weekday plans**
- **D-11:** **Named templates plus a weekday picker** (Cronometer's Macro Scheduler). The user makes templates such as "Training" and "Rest", each with its own calories and macros, and assigns one to each weekday. The diary shows which template applies to the day shown.
- **D-12:** A template's calories are an **offset from the calculated target** (Training +300, Rest −200), so all templates move together when the weight or goal changes. The safety floor applies to each day's resulting number. Template changes are dated like targets (D-06 carried rule).

**Diary budget display**
- **D-13:** The diary summary bar (Phase 3 D-02) gains **Remaining** kcal with the formula line ("Target 2,100 + Exercise 240 − Food 1,700") and thin progress bars for protein, carbs (net carbs, matching the diary) and fat as eaten / goal. When the user goes over a target, it shows in a calm amber with "over by 120", never red. Exercise counts at the add-back percentage.

**Exercise**
- **D-14:** The Diary gets a fifth **Exercise** section after Snacks, with its own Add button. Each row shows the activity, the duration and the kcal ("−320 kcal"), and the section feeds the Remaining line.
- **D-15:** The activity picker searches about 100+ Compendium activities, with recents shown first (the same pattern as food). The user can also save **custom activities** (a name plus a MET value or kcal per hour). These are stored apart from the cited table and never mixed into `mets.tsv`.
- **D-16:** The add-back percentage setting lives on the **Targets page**, beside the calorie target, with a one-line note that estimates are rough.
- **D-17a:** A **kcal override sticks**. It is shown with a small "edited" tag and a "Use estimate" link. Changing the duration only recomputes entries that are still on the estimate.
- **D-17b:** An entry **freezes** its MET, duration, the weight used (the trend weight on that day) and its kcal at log time. Later weigh-ins never rewrite past workouts, the same rule as frozen food.
- **D-17c:** Exercise rows are copied by "Copy yesterday" and undo as one step together with the food (Phase 3 D-12 and D-13).
- **D-17d:** Exercise entries carry a source field (Compendium, custom, and later "workout"), so the future Workouts tab (Deferred) can add its sessions' calories to this same section without a format change.

**Body log and weight chart**
- **D-18:** A new **Body** sidebar page (`Section` gains `'body'`). The weight chart is at the top with its range picker and forecast, and a log table by date with one column per measure is below it. A **"Log weight"** button in the Diary header handles the daily weigh-in.
- **D-19:** The built-in measures are weight, body fat %, waist, hips, chest, neck, arms and thighs. The user can **add their own** measures (a name and a unit kind). Each measure holds one value per day.
- **D-20:** Saving a second value for the same day and measure **replaces** it. The field shows today's value for editing, edits and deletes work, and there is an undo bar like the diary's.
- **D-21:** The plausibility check **asks once, then saves**. For example "That's 70 kg less than yesterday. Save anyway?", with the value still editable. Only impossible values (≤ 0, above about 500 kg) are refused outright.
- **D-22:** The chart ranges are **2 weeks, 1 month, 3 months, 6 months, 1 year and All**. Raw weigh-ins are dots, the EWMA trend is a line, and a dashed goal line shows when a goal weight is set.
- **D-23:** The **forecast date** shows only after about 2 weeks of data with at least 5 weigh-ins and a trend moving toward the goal. Otherwise the app shows a quiet "Not enough data yet" (the planner may tune the exact thresholds).
- **D-24:** The tone is **neutral and trend-first**. The headline is the trend ("Trend 78.4 kg, −0.3 kg/week"), not today's scale number. There are no praise or warning colours for up or down days, and a short note says daily swings are normal.

### Claude's Discretion
- The exact floor rule for sex = Other, the drift threshold for the D-07 prompt, and the EWMA smoothing factor.
- Which roughly 100+ Compendium activities to ship and how to name them for search (keep values unaltered).
- The layout of the Targets page sections and the template editor, within `DESIGN.md`.
- Whether the "Log weight" control in the Diary header is a small dialog or an inline field.
- The rounding of displayed body values (for example weight to 0.1 kg or lb).

### Deferred Ideas (OUT OF SCOPE)
- **Workouts tab inspired by openGym** (https://github.com/DuarteSantos8/openGym). The owner wants a full strength-training tab: routines (per weekday or A/B/C rotation), guided sessions with sets, reps, RIR/RPE and a rest timer, history editing, PR detection, and possibly progression rules, 1RM curves and a muscle map. The owner chose (2026-11-17) to make it a **new phase after Phase 4** (for example 4.1), built natively in Svelte and Rust with openGym as a reference only. The constraints are:
  - openGym is AGPL-3.0 and Tiffin is MIT, so no openGym code is copied.
  - openGym's exercise media (© Gym visual) is licensed for openGym only, so none of it is used.
  - Any exercise list must come from a redistributable source.
  - Workout sessions feed their calories into the Diary's Exercise section through D-17d.
  - Add it with `/gsd-phase` (insert after 4).
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| GOAL-01 | Enter sex, birth date, height, weight, activity level; metric or imperial | Profile struct with per-field unit prefs, canonical kg/cm `f64`, age from the shell's local day, weight from the body log (D-06) |
| GOAL-02 | Goal lose/maintain/gain at a rate; Mifflin-St Jeor target with explanation | `tracker/goals.rs` pure engine returning a `Breakdown`; constants verified (Mifflin 1990) |
| GOAL-03 | Floors, rate caps, adjusted request shown with reason | Clamp order and draft sentences below (Safety Rules); Harvard 1,200/1,500 and CDC/NHS 0.5-1 kg/week cited |
| GOAL-04 | Macro goals in grams or percent, presets | `MacroMode` enum (Grams / Percent / PerKg / Rest) and `resolve()` with validation; preset splits (ASSUMED) |
| GOAL-05 | Diary remaining = target + exercise − food; macros vs goal; no red | `DayView.budget` struct built in the crate; `--warn` amber token exists in `app.css` |
| GOAL-06 | Dated targets | `Profile.targets: Vec<TargetSet>` full snapshots keyed by `effective_from`; lookup = last record ≤ day |
| GOAL-07 | Per-weekday targets | Named templates (kcal offset + macro spec) and a 7-slot weekday map inside each `TargetSet`; `model::weekday` exists |
| EXER-01 | Log ~100+ activities, estimate kcal from MET and weight | Full Compendium 2024 table into `mets.tsv` (script + hand-fix list), net formula, frozen basis |
| EXER-02 | Override estimated kcal | `kcal_override: Option<f64>` sticks; estimate frozen separately |
| EXER-03 | Exercise adds to budget with add-back %, no double count | Net `(MET−1)` + non-exercise activity factors; add-back % stored in the dated `TargetSet` |
| BODY-01 | Log weight, body fat, measurements; one per day per measure; edit/delete | `BodyEntry` in month files, replace-on-same-day, soft delete + undo |
| BODY-02 | Weight chart: raw + smoothed trend, selectable range | Rust computes points (EWMA over calendar days); `d3-scale` `scaleLinear` only, over day numbers |
| BODY-03 | Forecast date for goal weight | Regression slope on trend; thresholds below (planner may tune, D-23) |
</phase_requirements>

## Summary

Phase 4 is mostly pure logic in the `recipe_box` crate plus three screens. Everything it needs to store fits the existing journal design: the profile and dated targets go in `profile.json`, and exercise and body records go in the month files as two new lists, with the same `uid / modified / deleted_at` shape as `DiaryEntry`. The save gate already does what the carried-forward decisions need (forced history copy when a file's `format` is below the build's, `.bak` rotation, quarantine of damaged files, newer-format lock), so a format bump (`JOURNAL_FORMAT` 2 to 3, `PROFILE_FORMAT` 1 to 2) gets the "snapshot path" for free. Backup and restore already serialise `JournalMonth` and `Profile` through serde, so new fields travel automatically; the work there is tests that prove it, not new code.

Three things in the existing code need a fix before Phase 4 can rely on them. `Journal::profile_mut` marks the profile dirty even for a read and never stamps the format (a format-1 profile would be re-saved as format 1 with format-2 data in it). There is no read-only profile accessor, and the diary page would call one on every view. And `DiaryUndo` only knows food entries, so exercise rows cannot undo together with food (D-17c) until it carries exercise and body lists. One ordering conflict also needs a plan-level decision: D-06 makes the body log the only weight source and the formula in 04-01 needs a weight, but the body log is plan 04-03. The recommendation is to put the record type, a minimal weight write and the EWMA trend function in 04-01 and leave the chart, measures, plausibility prompts and forecast to 04-03.

The safety numbers are well supported at the level the project needs. Harvard Health states the 1,200 (women) and 1,500 (men) floors, CDC and NHS both state 1 to 2 lb (0.5 to 1 kg) a week, and Mifflin-St Jeor's constants were confirmed. The 0.8 × BMR rule, the 1%-of-body-weight cap, the BMI 18.5 guard, the activity multipliers and the preset splits have no authoritative source found in this session and are tagged `[ASSUMED]` in the Assumptions Log. The Compendium PDF transcribes well with `pdftotext -raw` (about 99.7% of rows parse mechanically) but has 4 duplicated activity codes and about 20 irregular rows, so the table needs a script plus a short hand-fix list, and the owner should ask the maintainers for their Excel copy.

**Primary recommendation:** Build `tracker/goals.rs`, `exercise.rs` and `body.rs` as pure functions over a `Journal`, bump the journal formats once (in 04-01, declaring both new record lists), store every target as a full dated snapshot, and extend `DiaryUndo`, `copy`, `day_view` and the 02-02 backup tests rather than adding parallel mechanisms.

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| BMR, TDEE, goal delta, floors, caps, BMI guard, explanations | Crate (`recipe_box::tracker::goals`) | Tauri command (thin) | Project rule: clamps live in the crate, never in the UI; reusable for web/mobile |
| Macro resolution (grams/percent/g per kg, presets, validation) | Crate | — | Same rule; UI shows resolved grams, percent and kcal only |
| Dated target lookup, weekday template, day budget (remaining, macro progress) | Crate (`diary::day_view` extension) | Tauri `view()` helper | One lookup used by Diary now and Home/Reports in Phase 5 |
| MET table, net kcal, override and recompute rules | Crate (`tracker::exercise`) | `app/data/mets.tsv` compiled in | Pure maths; table compiled in like `foods.tsv` |
| Weight/measure storage, one-per-day, plausibility, undo | Crate (`tracker::body`) | Tauri commands | Same journal write path as the diary |
| EWMA trend, range slicing, regression, forecast date | Crate | — | Chart gets display-ready points; UI does no maths |
| Unit conversion kg/lb, cm/ft-in and rounding for display | Crate (view structs) | UI only for the picker choice | Rounding drift is a pitfall; convert once, at the edge, in Rust |
| Pixel mapping of chart points, axes, hover, data-table toggle | Browser (Svelte `LineChart` + `d3-scale`) | — | Pure presentation; scales map numbers to pixels only |
| Persistence, atomic write, snapshot, backup, restore | Crate (`journal.rs`, `storage.rs`) | — | Existing path, extended |
| Local-day and weekday | Shell supplies `YYYY-MM-DD`; crate parses with `Day::parse` | — | TRK-02 |

## Standard Stack

### Core
| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| serde / serde_json | 1 (already in `app/Cargo.toml`) | Profile and record (de)serialisation | Existing journal format; `#[serde(default)]` structs give free forward compatibility [VERIFIED: app/Cargo.toml `serde = { version = "1", features = ["derive"] }`] |
| (none new in Rust) | — | Mifflin, EWMA, regression, unit conversion are a few lines each over `f64`; day maths exists in `model.rs` | Avoids a dependency for ~100 lines of tested arithmetic |
| d3-scale | 4.0.3 (registry latest, modified 2026-11-03) | `scaleLinear` for chart x/y mapping | Locked decision "d3 scales only" [VERIFIED: npm registry `npm view d3-scale version` returned 4.0.3] |
| @types/d3-scale | 4.0.9 | TypeScript types (`svelte-check` is the style gate) | Verdict OK from the legitimacy check. Check first whether `d3-scale@4.0.3` ships its own types; `npm view d3-scale@4.0.3 types` printed nothing, so install `@types/d3-scale` |

### Supporting
| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| `pdftotext` (xpdf 4.06, on PATH) | 4.06 | One-off extraction of the Compendium PDF text in `app/tools/build_mets.py` | Offline build only, not runtime; same status as `build_foods.py` |
| Python 3 | 3.14.4 (no PDF libraries installed) | The build script | `python -I` for any script that reads downloaded files |

### Alternatives Considered
| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| d3-scale | Hand-written linear scale (about 10 lines) | Cheaper and no supply-chain flag, but the owner locked "d3 scales only"; keep d3-scale, flagged below |
| Full 1,114-row MET table | Hand-picked ~150 rows | Earlier research (SUMMARY.md) suggested a curated subset. A subset needs the same transcription care for its rows and invents a selection bias; ship all rows with a `common` flag for the ~120 shown before typing |
| `scaleTime` | `scaleLinear` over day numbers | `scaleTime` works in local midnight/UTC and brings back the TRK-02 timezone trap; day numbers (days since 1970-01-01, as `model::days_from_civil` gives) avoid it |

**Installation:**
```bash
cd desktop && npm install d3-scale @types/d3-scale --save-exact
npm audit signatures   # d3-scale@4.0.3 carries SLSA provenance; confirm after install
```

**Version verification:** `npm view d3-scale version` = 4.0.3 (modified 2026-11-03T06:52:58Z), `npm view @types/d3-scale version` = 4.0.9. [VERIFIED: npm registry this session]

## Package Legitimacy Audit

| Package | Registry | Age | Downloads | Source Repo | Verdict | Disposition |
|---------|----------|-----|-----------|-------------|---------|-------------|
| d3-scale | npm | 10+ yrs (4.0.3 published 2026-11-03) | ~102M/wk | github.com/d3/d3-scale | SUS (`too-new`: latest version only 14 days old) | Flagged: planner must add `checkpoint:human-verify` before install |
| d3-array | npm (transitive) | 10+ yrs (3.2.5 published 2026-11-03) | ~150M/wk | github.com/d3/d3-array | SUS (`too-new`) | Flagged (transitive, same cause) |
| d3-time, d3-format, d3-interpolate, d3-time-format | npm (transitive) | 10+ yrs, all modified 2026-11-03 | very high | github.com/d3/* | SUS (`too-new`) | Flagged (transitive, same cause) |
| @types/d3-scale | npm | published 2025-02-05 | ~98M/wk | github.com/DefinitelyTyped/DefinitelyTyped | OK | Approved |

**Why SUS is almost certainly benign:** the whole d3 organisation re-published its packages on 2026-11-03 (d3-array 3.2.5, d3-time 3.1.1, d3-format 3.1.3, d3-interpolate 3.0.2, d3-time-format 4.1.1, d3-scale 4.0.3 all show `time.modified` that day), `d3-scale@4.0.3` has an npm SLSA provenance attestation, and there is no `postinstall` script (`signals.postinstall: null`). The human-verify step should confirm this: look at the d3-scale release notes on GitHub, run `npm audit signatures`, and check `npm ls` shows only d3-* packages. If the owner would rather not take a two-week-old release, `npm install d3-scale@4.0.2 --save-exact` (published 2021-09-24) is the fallback; its d3-* dependencies still resolve to the new releases, so the check is about the same.

**Packages removed due to [SLOP] verdict:** none
**Packages flagged as suspicious [SUS]:** d3-scale and its d3-* transitive dependencies (planner inserts `checkpoint:human-verify` before `npm install`)

*No new Rust crates are recommended, so there is nothing to audit on crates.io.*

## Architecture Patterns

### System Architecture Diagram

```
 Svelte pages                      Tauri commands (thin)                 recipe_box crate (rules)                     Disk (journal\)
 ------------                      ---------------------                 ------------------------                     ---------------
 TargetsPage ── invoke ─────────►  goals::targets_view(today)  ───────► goals::compute(profile, weight_basis, today)  ─► profile.json
   (profile, unit pickers,         goals::save_profile(...)     mutate_  │  BMR → TDEE → goal delta → rate cap          (targets: Vec<TargetSet>,
    macros, templates, add-back)   goals::accept_update(today)  journal  │  → floor → BMI guard → Breakdown +            units, custom measures,
                                                                         │    Adjustments (original, result, reason)     custom activities)
                                                                         └► macros::resolve(spec, kcal, kg)
 DiaryPage ── diary_day ────────►  diary::view(st, day, today) ───────► diary::day_view()
   summary bar: Remaining,          fills planned_count                    ├ month entries → food totals
   macro bars, Exercise section                                            ├ exercise entries → kcal list
                                                                           └ goals::target_for_day(profile, day) ──────► (read only: Journal::profile())
 AddExerciseDialog ── log_exercise► exercise::log(...)  mutate_journal ─► exercise::add(j, day, activity, minutes, weight_basis)
   (recents first, mets.tsv search)                                        └ net kcal = (MET−1) × kg × h; freezes met, kg, kcal ─► YYYY-MM.json (exercise: [...])
 BodyPage / LogWeightDialog ───►   body::set_value(day, measure, v, confirmed) ► body::check() → NeedsConfirm | saved ──► YYYY-MM.json (body: [...])
   LineChart (d3-scale only) ◄──   body::weight_chart(range, today) ◄──── body::trend (EWMA over days), slope, forecast
 Settings › Backups ───────────►   backup_into / restore_file (unchanged) ► journal::bundle_from_disk / restore_bundle (months + profile as-is)
                                    sync-folder copy: journal = None (PRIV-01)
```

### Recommended Project Structure
```
app/
├── data/
│   └── mets.tsv                 # NEW: 2024 Adult Compendium rows, header cites the version
├── tools/
│   └── build_mets.py            # NEW: pdftotext -raw → mets.tsv, with the hand-fix list and count checks
└── src/tracker/
    ├── mod.rs                   # + pub mod goals; pub mod exercise; pub mod body;
    ├── journal.rs               # JournalMonth + exercise/body lists, Profile fields, format bumps, profile() reader, DiaryUndo carries them
    ├── diary.rs                 # day_view gains budget + exercise rows; copy() copies exercise; previous_day_count counts both
    ├── goals.rs                 # NEW: Sex, Activity, Goal, units, TargetSet, Breakdown, compute(), macros, templates, target_for_day()
    ├── exercise.rs              # NEW: mets table loader, search, net_kcal(), add/edit/delete, custom activities
    └── body.rs                  # NEW: BodyEntry ops, check_weight(), trend(), weight_basis(), chart points, forecast
desktop/src-tauri/src/
├── goals.rs  exercise.rs  body.rs   # NEW thin command modules, registered in invoke_handler
desktop/src/lib/
├── TargetsPage.svelte  BodyPage.svelte  LineChart.svelte  AddExerciseDialog.svelte  LogWeightDialog.svelte  (NEW)
└── api.ts                       # Section gains 'targets' | 'body'; typed wrappers and mirrored view types
```

### Pattern 1: Full-snapshot dated targets
**What:** Every change to the plan appends (or, on the same day, replaces) one complete `TargetSet`; a day is judged by the last record whose `effective_from` is on or before that day. A day before the first record has no target (the diary shows totals only, no Remaining).
**When to use:** All of GOAL-06, GOAL-07, D-12, D-16.
**Why snapshots, not field-level history:** the weekday templates, the macro specs, the add-back percentage and the calorie base all have to be frozen together for a past day; one record per change is the smallest model that does it.
**Example:**
```rust
// Source: design for this phase, following journal.rs patterns
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Default)]
#[serde(default)]
pub struct TargetSet {
    pub effective_from: String,         // YYYY-MM-DD, checked with Day::parse on write
    pub base: BaseTarget,               // Calculated { breakdown } or Manual { kcal, breakdown_for_reference }
    pub basis_weight_kg: f64,           // the weight the target was built on (D-07 drift check, g per kg macros)
    pub macros: MacroSpec,              // default macros
    pub templates: Vec<Template>,       // { id, name, kcal_offset: i32, macros: MacroSpec }
    pub week: [Option<u32>; 7],         // template id per weekday, index 0 = Sunday
    pub addback_pct: u8,                // 0..=100, default 100 (D-16)
}

pub fn target_for_day<'a>(targets: &'a [TargetSet], day: &str) -> Option<&'a TargetSet> {
    targets.iter().filter(|t| t.effective_from.as_str() <= day).max_by(|a, b| a.effective_from.cmp(&b.effective_from))
}
```
`YYYY-MM-DD` strings compare correctly as text, so no date parsing is needed in the lookup. Records whose `effective_from` fails `Day::parse` (a hand-edited or restored file) are skipped, never fatal.

### Pattern 2: Journal read accessor that never dirties the file
**What:** Add `Journal::profile(&mut self) -> Result<&Profile, String>` (loads, does not set `profile_dirty`), and make `profile_mut` stamp `format = PROFILE_FORMAT` like `month_mut` does for months.
**Why:** `day_view` reads the profile on every diary view. Today the only accessor is `profile_mut`, which sets `profile_dirty = true`; a read through it would rewrite `profile.json` on the next save and, because it never stamps the format, would re-save a format-1 file as format 1 containing format-2 data.
Verified current code:
```rust
// app/src/tracker/journal.rs:295-304
    pub fn profile_mut(&mut self) -> Result<&mut Profile, String> {
        if let Some(p) = self.locked("profile") {
            return Err(p.refusal().into());
        }
        if self.profile.is_none() {
            self.profile = Some(self.load("profile", Profile::default())?);
        }
        self.profile_dirty = true;
        Ok(self.profile.as_mut().unwrap())
    }
```
In `day_view`, call `j.profile().ok()` so a locked or damaged `profile.json` leaves the diary working without a budget (the same "each file guards itself" rule the journal already follows).

### Pattern 3: One undo step for food, exercise and body
**What:** Extend `DiaryUndo` with `before_exercise: Vec<ExerciseEntry>`, `added_exercise: Vec<String>`, `before_body: Vec<BodyEntry>`, `added_body: Vec<String>` (all `Default`, so every existing `DiaryUndo { day, before, added }` literal and test using `..Default::default()` keeps compiling), and have `diary::undo` restore them the same way it restores food. `diary::copy` copies live exercise rows of the source day with new uids and the same frozen values, and `add` for exercise calls `take_undo()` like a single food add (Phase 3 D-12).
Verified current shape: `pub struct DiaryUndo { pub day: String, pub before: Vec<DiaryEntry>, pub added: Vec<String> }` (journal.rs:76-81).
**Also change:** `previous_day_count` must count exercise rows too, and the page's empty-state test (`view.slots.every(...)`) must consider the exercise list, or "Copy Yesterday" stays disabled on a day that only had exercise.

### Pattern 4: Frozen exercise entry with a sticky override
```rust
pub struct ExerciseEntry {
    pub uid: String, pub day: String, pub logged_at: u64, pub modified: u64,
    pub deleted_at: Option<u64>,
    pub name: String,
    pub source: ExerciseSource,        // Compendium(code) | Custom(name) | Workout (reserved, D-17d)
    pub basis: ExerciseBasis,          // Met(f64) | KcalPerHour(f64)   (net kcal per hour for the custom kind)
    pub minutes: f64,
    pub weight_kg: Option<f64>,        // weight used at log time; None when unknown
    pub est_kcal: Option<f64>,         // net estimate, recomputed from the FROZEN basis and weight when minutes change
    pub kcal_override: Option<f64>,    // sticks (D-17a); None = "use estimate"
}
// effective kcal = kcal_override.or(est_kcal); None means unknown, never 0
```
With no weight on record, a Compendium entry has `est_kcal = None`: the dialog says "Add a weight to estimate calories, or enter your own number" and only an override can save it.

### Anti-Patterns to Avoid
- **Recomputing a past day from today's profile or weight.** The day budget reads only the `TargetSet` in force; the exercise kcal reads only the entry's frozen fields.
- **Two format bumps in one phase.** Declare both new lists in the single 04-01 bump (types only for `exercise` in 04-01) so no build between plans has to guess; see Pitfall 1.
- **Reading the profile through `profile_mut`.** See Pattern 2.
- **UI maths.** The Targets page prints `Breakdown` lines and macro grams/percent/kcal as the crate returns them; the chart receives final points and the scales only map them.
- **`scaleTime` or `new Date(string)` for chart days.** Use day numbers and the existing local-day helpers.
- **Trusting NaN safety from `save_key`.** The round-trip check catches NaN in a required `f64` (a `null` fails to parse) but not in an `Option<f64>`, where `null` reads back as `None` and the value silently disappears. Every command must reject non-finite numbers at the crate boundary, like `BAD_AMOUNT` does for the diary.

## Safety Rules for the Goal Engine (the ROADMAP research questions)

Order of operations in `goals::compute`, all in the crate:

1. **Age** from `birth_date` and the shell's `today` (never the clock). Under 18: no calculated target (explain, offer manual only with the floor); the Mifflin sample was ages 19 to 78. [CITED: PubMed summary of Mifflin et al. 1990]
2. **BMR** = 10 × kg + 6.25 × cm − 5 × age + s, with s = +5 male, −161 female, −78 other (the midpoint, (5 + −161) / 2). [CITED: Mifflin MD, St Jeor ST et al., Am J Clin Nutr 1990;51(2):241-7]
3. **Maintenance (TDEE)** = BMR × activity factor.
4. **Requested daily change** = rate (kg/week) × 7,700 / 7 kcal, negative for Lose, positive for Gain. [ASSUMED: 7,700 kcal per kg is the usual approximation; it overstates long-run loss, which is the safe direction for a floor]
5. **Rate cap** (adjusts the rate first, so the explanation can say "you asked X, Tiffin used Y"): Lose: `min(1.0 kg, 1% of body weight)` per week, and `min(…, 0.5 kg)` when BMI < 25. Gain: 0.5 kg per week. CDC and NHS both state 1 to 2 lb (0.5 to 1 kg) a week as the steady pace. [CITED: cdc.gov/healthy-weight-growth/losing-weight, nhs.uk/live-well/healthy-weight/very-low-calorie-diets ("aim to lose 1 to 2lbs, or 0.5 to 1kg, a week")]; the 1% rule, the BMI < 25 tier and the gain cap are [ASSUMED] (see A4).
6. **BMI guard:** BMI < 18.5 turns Lose into Maintain with an explanation. [ASSUMED: WHO underweight threshold]
7. **Floor** applies to a Lose result: `target = max(requested, min(floor, maintenance))`. Floor = `max(sex_floor, 0.8 × BMR)` with sex_floor 1,200 (female), 1,500 (male). The `min(floor, maintenance)` guard stops the floor from raising a small person's "lose" target above their own maintenance. Maintain and Gain are never below maintenance, so the floor never binds there.
   - Harvard Health: "calorie intake should not fall below 1,200 a day in women or 1,500 a day in men" except under the supervision of a health professional. [CITED: harvardhealth.org/staying-healthy/calorie-counting-made-easy (redirect target of health.harvard.edu)]
   - `0.8 × BMR` has no source found; it is a project design choice from the ROADMAP note and stays `[ASSUMED]`.
8. **Sex = Other (D-03 discretion): use the higher floor (1,500).** Rationale: the app cannot know which floor fits, and the higher one cannot under-feed; the `min(floor, maintenance)` guard removes the downside for small people. The BMR offset stays at the midpoint (−78) as D-03 locked, and the explanation says both.
9. **Manual target (D-05):** raised to `max(sex_floor, 0.8 × BMR)` with no maintenance guard (a manual number is not a deficit request); the original number and the reason are kept in the record.
10. **Weekday template (D-12):** `day_kcal = base + template.kcal_offset`, then the same floor with the same rule; the result and any raise are returned as `DayTarget { kcal, adjusted_from: Option<i32>, reason, template_name }`.

**Activity factors (describe daily life without workouts, because exercise is added separately):**
| Level (UI name) | Factor | One-line description |
|---|---|---|
| Mostly sitting | 1.2 | Desk, study or home most of the day |
| Light movement | 1.375 | On your feet some of the day (errands, teaching, retail) |
| On your feet | 1.55 | On your feet most of the day (nursing, serving, cooking) |
| Physical work | 1.725 | Hard physical work most of the day (trades, farm, courier on foot) |
The standard multipliers are the usual Harris-Benedict-style set; the "extra active 1.9" level is dropped because it describes training, which this app logs separately. [ASSUMED: multipliers from training knowledge, see A1]

**Draft user-facing sentences (constants in the crate, so both a UI and a later web build show the same text; avoid "safe" and "recommended", PITFALLS 17):**
- Rate cap: "You asked to lose {req} a week. Tiffin limits loss to {cap} a week (about 1% of your weight), in line with the 0.5 to 1 kg (1 to 2 lb) a week that the CDC and NHS describe as a steady pace. Your target uses {cap} a week."
- Floor: "That request works out to {raw} kcal a day. Tiffin doesn't set a target below {floor} kcal without a health professional, so your target is {floor} kcal. If you are worried about your eating, a doctor or dietitian can help."
- BMI: "Your BMI is under 18.5, so Tiffin won't set a weight-loss target. Your target is set to keep your weight."
- Under 18: "Tiffin can't work out a calorie target for anyone under 18. A doctor or dietitian can help with that."
- Manual below floor: "Your own number, {raw} kcal, is below {floor} kcal, so Tiffin uses {floor} kcal."
Each `Adjustment { kind, original, adjusted, reason }` also carries both numbers separately so the page can show "You asked for X, you got Y" without parsing prose.

**Drift prompt (D-07 discretion):** offer an update when `|trend_weight − basis_weight_kg| ≥ max(2.0 kg, 2.5% of basis weight)` **and** the recomputed target differs from the current one by at least 25 kcal. Each kg moves Mifflin BMR by 10 kcal, so about 12 to 17 kcal a day after the activity factor; a weight-only trigger below 2 kg would offer changes too small to matter, and the kcal condition keeps a pointless prompt from appearing. [ASSUMED, A9] Accepting creates a new `TargetSet` with `effective_from = today` (same-day edits replace the same-day record). Dismissal is not stored; the note simply reappears while the condition holds.

**Macro rules (D-08 to D-10):**
```rust
pub enum MacroMode { Grams(f64), Percent(f64), PerKg(f64) /* protein only */, Rest /* carbs or fat only */ }
pub struct MacroSpec { pub protein: MacroMode, pub carbs: MacroMode, pub fat: MacroMode }
// resolve(spec, kcal, basis_weight_kg) -> Result<Resolved{ protein_g, carbs_g, fat_g, (pct, kcal) each }, Vec<Problem>>
```
- kcal per gram 4 / 4 / 9, one constant block. Percent specs of all three modes must sum to 100 within ±0.5; with a `Rest` slot the other two may be anything that leaves a non-negative remainder.
- With protein as `PerKg`, fat and carbs fill the remaining calories: the remainder is split by the user's fat share of the remainder (default from the active preset's fat:carb ratio) or one of them is `Rest`.
- Validation at the resolved calorie number (PITFALLS 18): reject or flag when a resolved gram value is negative, fat < 20% of kcal (the lower AMDR bound, [ASSUMED]) or protein exceeds the budget. `PerKg` uses `basis_weight_kg` stored in the same `TargetSet`; so "grams follow the weight" (D-09) means they follow it **when the user accepts a target update**, not live; this keeps a past day's macro goals fixed (interpretation, see A13).
  - **Superseded at plan check (2026-11-17):** D-09 is locked ("in g/kg mode the grams follow the weight"), so `PerKg` resolves against the weight as of the day judged (`body::weight_basis(day)`, built only from weigh-ins on or before that day), with `basis_weight_kg` as the fallback; today and later days follow each weigh-in, and a past day keeps its grams. See 04-01 and 04-02.
- Presets fill the fields as percent specs; [ASSUMED, A10]: balanced P20/C50/F30, high-protein P30/C40/F30, low-carb P30/C20/F50, keto P20/C5/F75.
- The diary compares net carbs eaten (as D-13 says) against the carb goal in grams; display "over by N" in the `--warn` amber, not red.

## Exercise: MET data and net energy

**Edition and terms:** the 2024 Adult Compendium of Physical Activities (third update; Herrmann SD, Willis EA, Ainsworth BE et al., J Sport Health Sci 2024;13(1):6-12), hosted at pacompendium.com, standardised so 1 MET = 3.5 mL/kg/min. [CITED: pubmed.ncbi.nlm.nih.gov/38242596, pacompendium.com]
- The maintainers' home page says it is free for commercial use and asks: "Please do not change MET values or combine activities with different MET levels." It also asks users to cite the website or publication. It does **not** address embedding the values in software or redistributing them; the maintainers invite questions at the contact address on the site (compendiumpa@gmail.com), and an Excel copy is available on request. [CITED: pacompendium.com]
- The adult-compendium page lists two PDFs (the 2024 table and a tracking guide) and states no licence or terms. [CITED: pacompendium.com/adult-compendium]
- The journal article is CC BY-NC-ND 4.0, which governs the article, not necessarily the table. [CITED: search result for the JSHS article; treat as unconfirmed]
- **Action for the owner before `mets.tsv` is committed:** the repository is already public and MIT-licensed (STATE.md), so committing the table publishes it. Email the maintainers (embedding in a free open-source app, credit line, request the Excel file) and keep the reply. Record the answer in the file header and in the repo credits; PRIV-03 (Phase 5) adds the in-app credit. This is a human checkpoint, not something the plan can automate.
  - **Superseded by Open Question 1's resolution (owner, 2026-11-17):** no checkpoint; `mets.tsv` is committed locally, the public repo receives only release snapshots, and those ship a header-only stand-in until the maintainers reply (04-09).

**Does the PDF transcribe cleanly? Mostly, with known exceptions** (tested this session on the PDF from `pacompendium.com/wp-content/uploads/2024/01/2024-adult-compendium_1_2024.pdf`, 375 KB):
- `pdftotext -layout` is **misleading**: multi-line description cells are vertically centred, so descriptions appear shifted against the code and MET columns. Do not parse the `-layout` output. `pdftotext -raw -enc UTF-8` (and `-table`) give one `Heading CODE MET description` row per line, with the first rows reading, for example, `Bicycling 01003 14.0 Bicycling, mountain, uphill, vigorous`. [VERIFIED: extraction run this session]
- With the regex `^(.+?) (\d{5}) (\d{1,2}\.\d) (.*)$`, 1,091 rows parse as complete lines; 15 more are "heading code MET" with the description on the following one or two lines, and 5 more start with the code because the heading sits on its own line (for example `Dancing`, then `03011 6.3 Ballet exercises …`). That is 1,111 code-and-MET lines against the 1,114 activities the maintainers state; the remaining 3 need locating by hand. [VERIFIED: extraction run this session; 1,114 is CITED from the search summary]
- Four activity codes appear twice with different activities and values in the source PDF: `12355` (running hilly terrain 16.0, running downhill 9.0), `15450` (kickboxing 7.3, kickball 7.0), `17350` (Teabag walk 8.0, treadmill 3.0 to 3.4 mph 3.8), `18202` (scuba general 5.3, scuba recreational 6.8). [VERIFIED: extraction output lines 659/662, 777/779, 942/949, 988/991] So **the code is not a unique key**; give `mets.tsv` its own `id` column (the code, with `-2` appended for the second occurrence in PDF order).
- Some rows have non-ASCII punctuation that comes through as a replacement character (for example "Children’s games", "Brukin’s"); write the file as UTF-8 and compare those rows by eye.
- MET values run from 1.0 to 23.0 in the parsed rows; a few values print as `8.00`. Keep the printed number; do not round or rescale.
- The `Inactivity` heading (17 rows) has MET ≈ 1 and so logs about 0 kcal net; mark those rows hidden in the picker rather than editing values.

**Recommended `mets.tsv` shape** (header lines start with `#` and record the version, source URL, citation, retrieval date and the maintainers' reply):
```
# 2024 Adult Compendium of Physical Activities, Herrmann et al., J Sport Health Sci 2024;13(1):6-12, pacompendium.com. MET values unaltered.
id	code	heading	met	description	common
01003	01003	Bicycling	14.0	Bicycling, mountain, uphill, vigorous	0
```
Ship **every row** (about 1,114, roughly 130 KB, compiled in with `include_str!` like `foods.tsv`), keep `description` verbatim, and set `common = 1` for about 120 rows that appear before typing (running paces, walking, cycling, swimming, resistance training, yoga, HIIT, rowing, hiking, dancing, housework). Search runs over `heading` and `description`. A friendly display label is allowed as an extra column; the MET value and the description text are never edited. `build_mets.py` must assert: row count equals the expected total, every `id` is unique, every MET is a number from 1.0 to 23.0, and a hard-coded spot check of about 20 known rows (for example 02050 resistance vigorous 6.0, 12020 jogging general 7.5, 01003 14.0) matches. The hand-fix list lives in the script as data with a comment saying which PDF page each came from.

**Net energy:** `kcal = (MET − 1) × weight_kg × minutes / 60`, clamped at 0 for MET ≤ 1. This avoids counting resting metabolism twice, because the activity factor already covers a day's baseline. Label it in the app as "net" (D-locked). [CITED: Compendium definition 1 MET = 3.5 mL/kg/min, about 1 kcal per kg per hour; net formula is a locked project decision and PITFALLS 8]

**Which weight:** the trend weight on that day if the body log has enough weigh-ins, otherwise the latest weigh-in on or before that day, otherwise unknown (D-06, D-17b). The chosen weight is stored on the entry.

**Remaining budget (GOAL-05, D-13):**
```
credited_exercise = round(exercise_kcal_sum × addback_pct / 100)
remaining         = target_kcal + credited_exercise − food_kcal       (all whole numbers, computed from the displayed integers)
```
Compute from the rounded components so the printed formula line always adds up (PITFALLS 21). If the day's food calories are unknown (`Totals.calories == None`) show Remaining as "–" with a short reason; unknown is never 0 (TRK-03).

**Custom activities (D-15):** stored in `profile.json` (`activities: Vec<CustomActivity { uid, name, basis }>`), never in the table. A custom MET goes through the same net formula; a kcal-per-hour custom is treated as already net and says so.

## Body log, trend and forecast

**Records:** `BodyEntry { uid, day, measure: String, value: f64, logged_at, modified, deleted_at }` in the month files. `measure` is one of `weight`, `body_fat`, `waist`, `hips`, `chest`, `neck`, `arms`, `thighs`, or the uid of a `CustomMeasure { uid, name, kind, archived }` in the profile. A custom measure that has entries is archived, never deleted. `MeasureKind { Mass, Length, Percent, Number }` drives display unit and hard limits (Mass (0, 500] kg, Length (0, 400] cm, Percent (0, 100), Number > 0).
- Uniqueness is per live `(day, measure)`: a second save updates the live entry in place (keeps the uid, new `modified`, previous entry in the undo's `before`); a delete is soft (`deleted_at`).
- Plausibility (D-21): `body::check_weight(previous_weight_kg, new_kg) -> Check { Ok | NeedsConfirm(sentence) | Refused(sentence) }`; refuse ≤ 0 or > 500 kg; ask once when the change from the latest earlier weigh-in exceeds `max(2 kg, 5% of it)` [ASSUMED, A12]. The command takes `confirmed: bool`; the second call saves.
- Display rounding (discretion): weight 0.1 kg or 0.1 lb, body fat 0.1 %, lengths 0.1 cm or 0.1 in. Store the converted `f64` unrounded; a lb → kg → lb round trip at 0.1 lb must come back unchanged (add a table test). Constants: 1 lb = 0.45359237 kg and 1 in = 2.54 cm, exact by definition [ASSUMED].

**EWMA trend (discretion: smoothing factor):** `trend₀ = first weigh-in`; for the next weigh-in after a gap of `d` days, `α_d = 1 − (1 − 0.1)^d`, `trend = trend_prev + α_d × (w − trend_prev)`. α = 0.1 per day is the Hacker's Diet "10% exponentially smoothed moving average"; scaling by the gap handles missed days. [CITED: fourmilab.ch/hackdiet (Walker, The Hacker's Diet) via search summary; the gap-scaling form is [ASSUMED] but follows from the same decay]
- Days with several raw values cannot occur (one per day); days with none are not interpolated on the chart. The line joins the trend points that exist.
- "Enough weigh-ins" for the formula (D-06): use the trend once there are at least 5 weigh-ins in the last 28 days, else the latest weigh-in. [ASSUMED, same threshold as the forecast so the app has one idea of "enough"]

**Forecast (D-23 thresholds, planner may tune):** least-squares slope of the trend over the last 28 days. Show a date only if the window has at least 5 weigh-ins spanning at least 14 days, a goal weight is set, the slope points toward it, and `|slope| ≥ 0.05 kg/week`; otherwise "Not enough data yet" (or "Your trend is flat" when the data is enough but the slope is not). `days = (goal − trend_now) / slope_per_day`; if more than 730, say "More than 2 years at this pace". If the trend is already at or past the goal, say so and show no date.

**Chart data contract (the UI does no maths):** `weight_chart(range, today) -> { points: [{ day: i32, raw: Option<f64>, trend: Option<f64> }], goal: Option<f64>, y_min, y_max, headline: "Trend 78.4 kg, −0.3 kg/week", forecast: Forecast, table: Vec<Row> }`. `LineChart.svelte` takes numbers and uses `scaleLinear` for x (day numbers) and y; ticks come from `scale.ticks()`; tick labels use the existing `dayLabel` helper. Required: `role="img"` with an `aria-label` summary, a "Show as table" toggle with the same rows, `prefers-reduced-motion` respected, no red, colours from CSS variables (`--accent`, `--ink-3`, `--warn`). The component is reused by Phase 5.

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Atomic file write, `.bak` rotation, quarantine, newer-format lock | A second write path for profile or body files | `Journal::save_dirty` / `save_key` | Already enforces "snapshot before migration" and data-safety rules; tested in `journal.rs` |
| Day parsing, weekday, day arithmetic | New date code | `Day::parse`, `model::days_from_civil`, `model::weekday` (0 = Sunday), `diary::day_number`, `shift` | TRK-02; four tested helpers exist |
| Undo | A second undo slot | `Journal::set_undo/take_undo` + extended `DiaryUndo` | Slot already follows the last good save and is dropped on restore |
| Failed-write rollback | Try/restore logic | `mutate_journal` (calls `discard_unsaved` on any error) | Existing |
| Backup/restore of new records | New bundle fields | The existing `JournalBundle { months, profile }` serialises the new lists | Only tests and an optional sanity check in `check_bundle` are needed |
| Unique ids | New id scheme | `diary::new_uid()` | Existing |
| Chart pixel mapping | Own scale/tick code | `d3-scale` `scaleLinear` (locked) | Tick choice and domain handling are the fiddly parts |
| Modal dialogs, recents-first search shell, segmented control, toasts | New components | `Dialog.svelte`, `AddFoodDialog.svelte` pattern, `Segmented.svelte`, the diary's undo toast | Project conventions |
| Fuzzy activity search | A new matcher | The token search already used for foods (`foods::search_with`), or a simple case-insensitive token `contains` over 1,114 short rows | 1,114 rows do not need an index |

**Key insight:** the dated-record, frozen-value and one-undo-slot patterns from Phases 2 and 3 already solve the hard part; Phase 4's risk is in the numbers and the migrations, not in new infrastructure.

## Runtime State Inventory

> Not a rename or migration phase, but it adds fields to files that already exist on the owner's disk, so the data-format part applies.

| Category | Items Found | Action Required |
|----------|-------------|------------------|
| Stored data | `journal\YYYY-MM.json` at `format` 2 (from Phase 3) and possibly no `profile.json` yet | Bump to format 3 and profile format 2; first save of each file takes a forced history copy through the existing path; add a test with a format-2 month file that gains exercise and body rows |
| Live service config | None — verified: no server, no external service stores target or body data | None |
| OS-registered state | None — verified: nothing registers these names with Windows | None |
| Secrets/env vars | None — verified: no env var or secret is read for this feature | None |
| Build artifacts | `app/data/mets.tsv` is compiled in with `include_str!`; no old artifact carries a stale copy | `cargo build` picks it up |

**Cross-version risk:** a Phase-3 build opens a format-3 month or format-2 profile read-only and leaves it out of its own backup (existing `newer_than` rule, which is what the bump is for). The real-data-folder warning in STATE.md applies: do not run an old build against `%APPDATA%\RecipeBox` after the Phase-4 build has saved.

## Common Pitfalls

### Pitfall 1: Format bumps done twice or not at all
**What goes wrong:** adding `body` and `exercise` lists without raising `JOURNAL_FORMAT` lets a Phase-3 build re-save a month and silently drop them; raising it in two plans means a middle build has to guess.
**How to avoid:** one bump in 04-01 (`JOURNAL_FORMAT` 3, `PROFILE_FORMAT` 2) with both lists declared (`#[serde(default, skip_serializing_if = "Vec::is_empty")]`); update the tests that pin the numbers: `profile_keeps_its_own_format` asserts `(PROFILE_FORMAT, JOURNAL_FORMAT) == (1, 2)` and text containing `"format": 1` / `"format": 2`; `format_1_month_loads_and_is_written_as_format_2` and `format_upgrade_is_copied_inside_the_snapshot_window` mention format 2.
**Warning signs:** a test that writes a `"format": 2` profile and expects read-only will start failing, which is the cue.

### Pitfall 2: Profile saved without the format stamp
**What goes wrong:** `profile_mut` does not stamp the format; the forced-history-copy check compares the file on disk, so every save of a format-1 file keeps copying, and the new data sits in a file that claims format 1.
**How to avoid:** set `p.format = PROFILE_FORMAT` in `profile_mut`; test that a format-1 `profile.json` is copied byte for byte to `journal/history/` before its first rewrite and then reads format 2.

### Pitfall 3: Double counting exercise
**What goes wrong:** a "very active" factor plus logged workouts, or gross MET added to a BMR-based target.
**How to avoid:** the activity descriptions above exclude workouts; entries store net kcal; the profile page says so in one line. Test: logging a 60-minute run changes Remaining by exactly `(MET−1) × kg` at 100% add-back and never changes the target.

### Pitfall 4: A floor that raises a "lose" target above maintenance
**What goes wrong:** a small sedentary person with maintenance 1,320 kcal and a 1,500 floor gets "lose" turned into a surplus.
**How to avoid:** `target = max(requested, min(floor, maintenance))` for calculated targets; unit-test the fixture.

### Pitfall 5: Remaining that does not add up on screen
**What goes wrong:** "Target 2,100 + Exercise 240 − Food 1,700 = 641" because each figure was rounded after subtracting.
**How to avoid:** compute `remaining` from the whole numbers that are printed.

### Pitfall 6: Past days change when the add-back percentage or a template changes
**What goes wrong:** the percentage lives outside the dated record.
**How to avoid:** `addback_pct` is inside `TargetSet` (see Pattern 1); test: change it today, yesterday's Remaining is unchanged.

### Pitfall 7: Unknown weight becomes zero kcal
**What goes wrong:** an exercise logged before any weigh-in shows "−0 kcal".
**How to avoid:** `est_kcal: Option<f64>`; the dialog asks for a weight or an override; the Remaining line treats unknown exercise as not counted and says why in a hint.

### Pitfall 8: Misleading charts
**What goes wrong:** one typo (81 vs 18.1) wrecks the axis; gaps drawn as data; praise/blame colours.
**How to avoid:** the plausibility check, no interpolation, neutral colours, and a one-line "daily swings of a kilo or two are normal" note.

### Pitfall 9: NaN or infinity in an optional number
**What goes wrong:** see Anti-Patterns; `Option<f64>` NaN round-trips as `None`.
**How to avoid:** `is_finite()` checks in every `goals`, `exercise` and `body` entry function, with `Result<_, String>` messages in full sentences.

### Pitfall 10: Copy Yesterday ignoring exercise
**What goes wrong:** `previous_day_count` and the empty-state check only count food, so a day with only exercise cannot be copied.
**How to avoid:** extend both (Pattern 3).

### Pitfall 11: Duplicate Compendium codes used as keys
**What goes wrong:** two activities share a code; a lookup returns the wrong MET.
**How to avoid:** the `id` column with `-2` suffix; entries freeze `met` and `name` anyway, so history never depends on the table.

## Code Examples

### Mifflin-St Jeor with the project's offsets
```rust
// Source: Mifflin et al. 1990 (constants); offsets +5/-161 from the paper's sex-split form; -78 is their midpoint (D-03)
pub fn bmr(kg: f64, cm: f64, age: u32, sex: Sex) -> f64 {
    let s = match sex { Sex::Male => 5.0, Sex::Female => -161.0, Sex::Other => -78.0 };
    10.0 * kg + 6.25 * cm - 5.0 * age as f64 + s
}
```

### Floor with the maintenance guard
```rust
// Source: design for this phase (Safety Rules 7 and 9)
fn floor_kcal(sex: Sex, bmr: f64) -> f64 {
    let sex_floor = match sex { Sex::Female => 1200.0, Sex::Male | Sex::Other => 1500.0 };
    sex_floor.max(0.8 * bmr)
}
pub fn lose_target(requested: f64, maintenance: f64, floor: f64) -> f64 { requested.max(floor.min(maintenance)) }
```

### Net exercise energy
```rust
// Source: (MET - 1) x kg x hours, locked in STATE.md; clamp for MET <= 1
pub fn net_kcal(met: f64, kg: f64, minutes: f64) -> f64 { ((met - 1.0).max(0.0) * kg * minutes / 60.0) }
```

### EWMA over calendar days
```rust
// Source: Hacker's Diet 10% smoothing (alpha = 0.1 per day), gap-scaled
pub fn trend(points: &[(i32, f64)]) -> Vec<(i32, f64)> { // (day number, kg), ascending, one per day
    let mut out: Vec<(i32, f64)> = Vec::with_capacity(points.len());
    for &(d, w) in points {
        let t = match out.last() {
            None => w,
            Some(&(pd, pt)) => pt + (1.0 - 0.9f64.powi((d - pd).max(1))) * (w - pt),
        };
        out.push((d, t));
    }
    out
}
```

### Weekday for a template lookup
```rust
// model.rs:96-99 is `/// 0 = Sunday` / `pub fn weekday(day: i32) -> u32`; day number from diary::day_number(day)?
let wd = model::weekday(diary::day_number(day)?) as usize;     // 0 = Sunday, matches TargetSet.week[0]
let template = ts.week[wd].and_then(|id| ts.templates.iter().find(|t| t.id == id));
```

### Journal month with the new lists (one bump)
```rust
// journal.rs: JournalMonth gains, after `complete`
#[serde(skip_serializing_if = "Vec::is_empty")] pub exercise: Vec<ExerciseEntry>,
#[serde(skip_serializing_if = "Vec::is_empty")] pub body: Vec<BodyEntry>,
// pub const JOURNAL_FORMAT: u32 = 3;   pub const PROFILE_FORMAT: u32 = 2;
```

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| 2011 Compendium (MET values, about 800 rows) | 2024 Adult Compendium, 1,114 activities, 912 with measured values and 202 estimated | JSHS, January 2024 | New activity codes and revised values; do not mix editions in one file |
| Gross MET × kg × h added to the budget | Net (MET − 1) and a separate add-back percentage | Common practice in careful trackers | Prevents double counting and over-eating-back |
| Raw daily weight chart | EWMA trend with raw dots | Hacker's Diet and its descendants | The trend, not the scale number, is the headline (D-24) |

**Deprecated/outdated:** using today's weight to recompute history; "extra active 1.9" as a default factor for people who log workouts.

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | Activity multipliers 1.2 / 1.375 / 1.55 / 1.725 and the four level names | Safety Rules | Targets run 5-10% high or low; cheap to retune (one table) |
| A2 | 0.8 × BMR as an additional floor (the 1,200/1,500 floors are cited) | Safety Rules 7 | A tall, heavy user gets a higher floor than expected; one constant |
| A3 | 7,700 kcal per kg | Safety Rules 4 | Slightly over- or under-states pace; standard approximation |
| A4 | Rate caps: 1% of body weight, 0.5 kg when BMI < 25, gain cap 0.5 kg/week (the 0.5-1 kg/week range itself is cited) | Safety Rules 5 | Over-restrictive or too lax for some users; the owner should confirm |
| A5 | BMI < 18.5 blocks a loss goal | Safety Rules 6 | Standard threshold, low risk |
| A6 | Minimum age 18 | Safety Rules 1 | Owner is an adult; matters for a future web build |
| A7 | Sex = Other uses the higher (1,500) floor | Safety Rules 8 | Slightly stricter than needed for a small person; guarded by the maintenance rule |
| A8 | EWMA alpha 0.1 per day, gap-scaled; "enough weigh-ins" = 5 in 28 days | Body log | Trend lags or jitters; one constant (alpha is cited, gap scaling and the 5-in-28 rule are not) |
| A9 | Drift threshold max(2 kg, 2.5%) and ≥ 25 kcal change | Safety Rules | Prompt too chatty or too quiet; discretion item |
| A10 | Preset splits (20/50/30, 30/40/30, 30/20/50, 20/5/75) and fat ≥ 20% validation | Macro rules | Presets feel wrong; trivial to edit |
| A11 | Forecast thresholds (5 weigh-ins, 14 days, |slope| ≥ 0.05 kg/week, 730-day cap) | Body log | Forecast appears too early or never; D-23 allows tuning |
| A12 | Plausibility: ask when change > max(2 kg, 5%) | Body log | Over-asking; discretion |
| A13 | "Grams follow the weight" (D-09) means at each dated target record (when the user accepts an update), not live | Macro rules | Superseded at plan check: D-09 is locked, so the grams follow the weight as of each day; past days stay fixed because later weigh-ins never enter their weight |
| A14 | The add-back percentage is stored in the dated target record | Pattern 1 | If it should be one global setting, past Remaining values would change with it |
| A15 | lb/in conversion constants are exact by definition | Body log | None |
| A16 | The article's CC BY-NC-ND licence does not govern the table; maintainers' reply needed | Exercise | Redistribution not allowed; the owner's email resolves it before commit |

**If the owner wants any of A4, A9, A13 or A14 changed, say so before planning; the others are tuning constants.**

## Open Questions (RESOLVED)

1. **Does the Compendium maintainers' answer allow shipping the full table in an MIT repository?**
   - What we know: free commercial use, "do not change MET values or combine activities", cite the source; embedding is not addressed.
   - What's unclear: whether redistribution inside open-source software is acceptable.
   - Recommendation: the owner emails before `mets.tsv` is committed; plan a `checkpoint:human-verify` task, and make the file header and README credit carry the reply.
   - **RESOLVED (owner, 2026-11-17):** commit `mets.tsv` locally now, no checkpoint. The file header says permission is pending, and the public release snapshot leaves `mets.tsv` out until the maintainers reply. The owner sends the permission email (drafted during planning) as user setup.
2. **Under-18 users.** The calculated path refuses; should a manual number be allowed? Recommendation: allow manual only with the floor, plus the "talk to a doctor or dietitian" sentence. The owner is an adult, so this only matters for the later web build.
   - **RESOLVED (planner default, per owner's decide-yourself preference):** follow the recommendation. `manual_target` for an under-18 profile keeps the floor and shows the "talk to a doctor or dietitian" sentence.
3. **Which of the three missing Compendium rows** (1,111 found vs 1,114 stated) are absent? Resolve in `build_mets.py` by diffing against the maintainers' Excel file if they send it; otherwise by scanning the raw text for code/MET lines the regex missed.
   - **RESOLVED:** `build_mets.py` reports the found count, and the `mets.tsv` header records the count and any missing codes. A short table does not block the plans.

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| Rust / cargo | crate and shell tests | ✓ | cargo 1.99.1, rustc 1.99.1 | — |
| Node / npm | `npm run check`, `d3-scale` install | ✓ | node v26.4.0, npm 11.17.0 | — |
| `pdftotext` (xpdf) | `build_mets.py` one-off extraction | ✓ | 4.06 (`-raw`, `-table`, `-enc UTF-8` work; no `-bbox`, no `pdfinfo`) | Ask the maintainers for the Excel file |
| Python | `build_mets.py` | ✓ | 3.14.4, no PDF libraries (no PyMuPDF, no pdfplumber) | Use `pdftotext` output only |
| Internet (pacompendium.com) | download the PDF once | ✓ | PDF downloaded to the scratchpad, HTTP 200 | — |
| WebView2 / Tauri runtime | manual UAT of the new pages | assumed present (the app already runs) | — | — |

**Missing dependencies with no fallback:** none.

## Validation Architecture

> `workflow.nyquist_validation` is `false` in `.planning/config.json`, but the orchestrator asked for this section explicitly, so it is included.

### Test Framework
| Property | Value |
|----------|-------|
| Framework | Built-in Rust test harness (`#[cfg(test)]`) in `app/` and `desktop/src-tauri/`; `svelte-check` + `tsc` for the front end (no JS unit-test framework exists) |
| Config file | none (`app/Cargo.toml`, `desktop/src-tauri/Cargo.toml`, `desktop/package.json` `check` script) |
| Quick run command | `cargo test --manifest-path app/Cargo.toml tracker::` (46 tests passed in 0.24 s this session) |
| Full suite command | `cargo test --manifest-path app/Cargo.toml` then `cargo test --manifest-path desktop/src-tauri/Cargo.toml` then `cd desktop && npm run check` |

### Phase Requirements → Test Map
| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| GOAL-01 | kg and lb, cm and ft/in produce identical internal numbers; lb→kg→lb at 0.1 round-trips | unit | `cargo test --manifest-path app/Cargo.toml tracker::goals::tests::units` | ❌ Wave 0 |
| GOAL-02 | Fixtures: 25 y male 80 kg 180 cm; 60 y female 55 kg 155 cm 0.75 kg/week; BMR constants; Other uses −78 | unit | `... tracker::goals::tests::bmr_and_target` | ❌ Wave 0 |
| GOAL-03 | floor, `min(floor, maintenance)` guard, rate cap, BMI guard, under-18, manual below floor each return original + result + reason | unit | `... tracker::goals::tests::clamps` | ❌ Wave 0 |
| GOAL-04 | percent sums to 100, PerKg + Rest fill, negative remainder rejected, presets resolve non-negative at 1,200 and 4,000 kcal | unit | `... tracker::goals::tests::macros` | ❌ Wave 0 |
| GOAL-05 | remaining = target + exercise × pct − food from rounded parts; unknown food → None; over → amber flag not red | unit + visual check | `... tracker::diary::tests::budget` and `npm run check` | ❌ Wave 0 |
| GOAL-06 | target in force on a past day unchanged after a later change; same-day change replaces; day before first record has none | unit | `... tracker::goals::tests::dated_targets` | ❌ Wave 0 |
| GOAL-07 | weekday template offset applies by weekday (Sunday = 0); floor applies to the day's number | unit | `... tracker::goals::tests::weekday_templates` | ❌ Wave 0 |
| EXER-01 | `mets.tsv` row count, unique ids, MET range, ~20 spot-check rows; net formula; unknown weight → None | unit | `... tracker::exercise::tests::table_and_net` | ❌ Wave 0 |
| EXER-02 | override sticks across a duration change; "use estimate" clears it; estimate recomputes from frozen weight | unit | `... tracker::exercise::tests::override_rules` | ❌ Wave 0 |
| EXER-03 | add-back 0, 50, 100%; run does not change the target; copy yesterday copies exercise; one undo for food + exercise | unit | `... tracker::diary::tests::exercise_copy_undo` | ❌ Wave 0 |
| BODY-01 | one live value per (day, measure); replace keeps uid; soft delete + undo; confirm-once flow; refusal ≤ 0 and > 500 | unit | `... tracker::body::tests::records` | ❌ Wave 0 |
| BODY-02 | EWMA fixtures incl. gaps; range slicing; headline text; no interpolation | unit | `... tracker::body::tests::trend` | ❌ Wave 0 |
| BODY-03 | forecast thresholds, direction, 730-day cap, already at goal | unit | `... tracker::body::tests::forecast` | ❌ Wave 0 |
| TRK-05 (carry) | backup holds exercise, body and profile targets; sync-folder copy holds none of them; restore everything brings them back; format-2 month and format-1 profile in an old backup restore and upgrade with a history copy; a newer-format profile or month is refused | integration | `cargo test --manifest-path desktop/src-tauri/Cargo.toml settings::tests` | ✅ extend `sync_folder_backup_has_no_journal`, `restore_everything_copies_journal_first`, `bad_diary_in_backup_changes_nothing` |
| Format | profile and month format bumps copy first; `profile()` never dirties; `profile_mut` stamps format | unit | `cargo test --manifest-path app/Cargo.toml tracker::journal::` | ✅ update `profile_keeps_its_own_format`, add new |

### Sampling Rate
- **Per task commit:** `cargo test --manifest-path app/Cargo.toml tracker::` (plus `settings::tests` when journal/backup code changed)
- **Per wave merge:** both `cargo test` suites and `cd desktop && npm run check`
- **Phase gate:** full suite green, then `/gsd-verify-work`, plus the manual checks below

### Wave 0 Gaps
- [ ] `app/src/tracker/goals.rs`, `exercise.rs`, `body.rs` with their `#[cfg(test)]` modules (no framework install needed)
- [ ] `app/tools/build_mets.py` and `app/data/mets.tsv` (with the count and spot-check asserts), plus a crate test that parses the compiled-in table
- [ ] Sentinel records for the backup tests: an exercise entry with a name like `SENTINEL-EXERCISE-…`, a body weight such as `123.456`, and a profile with a target, so `text.contains(...)` can prove sync-folder exclusion
- [ ] Manual UAT (no UI test framework): imperial entry on the Targets page; an unsafe request shows original + result + reason; weekday template shown in the diary; exercise "edited" tag and "Use estimate"; weight chart ranges, headline and "Not enough data yet"; amber (not red) over-target text; keyboard and screen-reader pass on the chart's table toggle; light and dark mode contrast

## Security Domain

> `security_enforcement` is on (ASVS level 1, block on high).

### Applicable ASVS Categories

| ASVS Category | Applies | Standard Control |
|---------------|---------|-----------------|
| V2 Authentication | no | Local single-user app |
| V3 Session Management | no | — |
| V4 Access Control | no | No accounts; Tauri capabilities stay `core:default` plus the existing theme permission; no new fs permission needed |
| V5 Input Validation | yes | Crate-side checks: `Day::parse` for every day, `is_finite()` and range checks for every number, length caps on names (custom activity, custom measure, template names), enum parsing by serde; embedded `mets.tsv` is trusted build data |
| V6 Cryptography | no | None added; no secrets |
| V8 Data Protection | yes | Health data stays in `journal\`, never in the sync folder (PRIV-01), never logged (PRIV-02); no outbound request carries profile or body values |
| V12 Files | yes | `write_atomic` for every file; `restore_bundle` keeps its month-key whitelist; a record's `day` is validated when read for lookups, never used as a path |

### Known Threat Patterns for this stack

| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| NaN/infinity or huge numbers in a record silently corrupting totals | Tampering | `is_finite()` + range checks at the crate boundary; the save gate's read-back check as a backstop |
| Malicious or damaged backup injecting bad month keys or newer formats | Tampering | Existing `check_bundle` (extend with a cap on list sizes if the planner wants a defence against a hostile file) |
| Health values reaching logs, error strings or the sync folder | Information disclosure | Error strings carry kinds and sentences, not payloads; extend the sentinel backup test to the new records |
| Untrusted PDF fed to `pdftotext` during the offline build | Tampering / DoS | Download into its own empty folder, run `python -I`, review the generated `mets.tsv` diff; the PDF is not part of the repo or runtime |
| Oversized names or thousands of custom activities bloating `profile.json` | DoS | Length and count caps on custom lists |

## Project Constraints (from CLAUDE.md)

- Rust edition 2021, logic in the `recipe_box` crate; no Windows-only APIs in core logic (these modules are pure).
- Fallible functions return `Result<T, String>` with full-sentence user messages; `format!` with context; shared error text as constants.
- `write_atomic` for any new file that holds user data (none new: profile and month files use the journal's save path).
- Every `#[tauri::command]` returns `Result<T, String>`; state changes through `mutate_journal`; do not lock `Shared` and write the store directly.
- Add a command in its feature module, register it in `invoke_handler` in `desktop/src-tauri/src/lib.rs`, add a typed one-line wrapper in `desktop/src/lib/api.ts`, mirror view types by hand.
- Svelte 5 runes (`$props`, `$state`, `$derived`, `$effect`), attribute events (`onclick`), `Snippet` children, native `<dialog>` via `Dialog.svelte`, CSS variables from `app.css` (never hard-coded colours), accessibility labels on icon-only controls, every `await api.*` in `try/catch` with `fail`.
- No `any`; `npm run check` is the style gate. No Prettier/ESLint; keep the surrounding file's style (long lines and one-line match arms in Rust are the norm; do not reformat wholesale).
- Known shortcuts get a `// shortcut: <limit>, <when to upgrade>` comment.
- Every new module has a `//!` doc and a `#[cfg(test)] mod tests` block; new release checks can also go in `selftest.rs`.
- Nothing uses alarming red; follow `DESIGN.md` (tokens such as `--warn`, `--warn-wash`, `--protein`, `--carbs`, `--fat` exist [VERIFIED: desktop/src/app.css lines 52-53, 70-72]).
- GSD workflow enforcement: file edits go through a GSD command. The user's global instructions add that finished frontend work gets both reviewers (`web-design-guidelines` and Impeccable audit/critique) merged into one list; plan a UI-review task at the end of 04-01 and 04-03 (the egui exclusion does not apply: this is a web UI).
- `ui_phase` is enabled and the ROADMAP marks this phase "UI hint: yes": run `/gsd-ui-phase 4` before planning if a `04-UI-SPEC.md` is wanted for the Targets page, template editor, diary budget bar, exercise dialog and Body page.

## Sources

### Primary (HIGH confidence)
- This repository, opened this session: `app/src/tracker/journal.rs` (lines 14-21, 76-113, 295-304, 336-363, 415-505 and the whole test module), `app/src/tracker/day.rs`, `app/src/tracker/diary.rs` (1-520), `app/src/model.rs` (55-150), `desktop/src-tauri/src/lib.rs` (340-400), `desktop/src-tauri/src/diary.rs` (1-200), `desktop/src-tauri/src/settings.rs` (120-310, 595-820), `app/src/storage.rs` (640-840), `desktop/src/lib/DiaryPage.svelte`, `desktop/src/lib/api.ts` (195-284), `app/Cargo.toml`, `desktop/package.json`, `.planning/config.json`, Phase 3 CONTEXT and 03-02 summary, `.planning/research/PITFALLS.md`, `ARCHITECTURE.md`/`SUMMARY.md` (greps)
- Test run: `cargo test --manifest-path app/Cargo.toml tracker::` → 46 passed
- 2024 Adult Compendium PDF downloaded and extracted with `pdftotext -raw -enc UTF-8` (this session)
- npm registry: `npm view d3-scale …`, `d3-array`, d3-* dependencies; gsd package-legitimacy check

### Secondary (MEDIUM confidence)
- [pacompendium.com](https://pacompendium.com/) and [pacompendium.com/adult-compendium](https://pacompendium.com/adult-compendium/) via WebFetch: citation, "do not change MET values", free commercial use, Excel on request, PDF only on the site
- [PubMed 38242596](https://pubmed.ncbi.nlm.nih.gov/38242596/) and [PMC10818145](https://pmc.ncbi.nlm.nih.gov/articles/PMC10818145/): the 2024 Compendium article (1,114 activities, 1 MET = 3.5 mL/kg/min as read from search summaries)
- [Harvard Health, calorie counting made easy](https://www.harvardhealth.org/staying-healthy/calorie-counting-made-easy): 1,200 / 1,500 floors, fetched directly
- [CDC losing weight](https://www.cdc.gov/healthy-weight-growth/losing-weight/index.html) (about 1 to 2 pounds a week) and [NHS](https://www.nhs.uk/live-well/healthy-weight/very-low-calorie-diets/) (1 to 2 lb, or 0.5 to 1 kg, a week), fetched directly
- Mifflin MD, St Jeor ST et al., Am J Clin Nutr 1990;51(2):241-7 (constants, 498 subjects aged 19-78), via search summaries of the paper and calculators
- [The Hacker's Diet](https://fourmilab.ch/hackdiet/www/subsection1_4_1_0_8.html): the 10% exponentially smoothed trend (search summary)

### Tertiary (LOW confidence)
- Secondary blogs on the 1% per week rule and a BMI guard (not used as authority; tagged `[ASSUMED]`)
- Training knowledge for activity multipliers, preset splits, 7,700 kcal/kg, BMI 18.5

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH for Rust (no new crates), MEDIUM for d3-scale (flagged SUS by age only, provenance present)
- Architecture and storage patterns: HIGH (read the code and ran the tests)
- Safety numbers: MEDIUM (floors and rate range cited; caps, BMI, factors assumed)
- Compendium data: MEDIUM-HIGH on structure (extraction tested), MEDIUM on redistribution terms (not stated by the maintainers)
- Pitfalls: HIGH for storage and backup, MEDIUM for numeric design choices

**Research date:** 2026-11-17
**Valid until:** 2026-12-17 (the d3 packages and any Compendium reply are the fast-moving parts)
