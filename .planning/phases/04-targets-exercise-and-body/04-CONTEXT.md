# Phase 4: Targets, Exercise and Body - Context

**Gathered:** 2026-11-17
**Status:** Ready for planning

<domain>
## Phase Boundary

The user gets a safe daily calorie target and macro goals that fit their body and goal. They log exercise and body measurements, and see what is left today and how their weight is trending. Requirements: GOAL-01 to GOAL-07, EXER-01 to EXER-03, BODY-01 to BODY-03. Plans: 04-01 (goal engine and Targets page), 04-02 (exercise), 04-03 (body log and weight chart).

Not in this phase: the Home dashboard, Reports, and charts of calories and macros over time (Phase 5, BODY-04 to BODY-07), barcode and label scanning (Phase 5), and the openGym-style strength Workouts tab (its own new phase, see Deferred).

</domain>

<decisions>
## Implementation Decisions

### Carried forward (locked in ROADMAP.md, STATE.md, research and earlier phases; do not re-open)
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

### Targets page and profile
- **D-01:** A new **Targets** sidebar page (`Section` gains `'targets'`). The profile (sex, birth date, height, activity level, goal) is at the top, then the calorie target with a "how it was worked out" breakdown (BMR, activity, goal adjustment, any clamp), then macros and the weekday plan. Settings does not hold targets.
- **D-02:** **Per-field unit pickers.** Height has its own cm or ft/in picker, and weight, the goal rate and the goal weight each have a kg or lb picker. Each field's chosen unit is remembered in the profile, and values are still stored canonically.
- **D-03:** Sex is **Male / Female / Other**. Other uses the midpoint offset (−78) and says so. The researcher picks the floor rule for Other (for example the midpoint or the higher floor) and states it.
- **D-04:** The goal rate is Lose / Maintain / Gain with presets (0.25, 0.5, 0.75 or 1 kg per week, and the lb equivalents 0.5, 1, 1.5 or 2) plus a custom box. There is also an optional **goal weight**, which the forecast needs (D-17).
- **D-05:** A **manual calorie target** ("Use my own number") is allowed. The calculated value and its breakdown still show for reference. A manual number below the floor is raised to the floor and the reason is shown, the same rule as for goal rates.

### Weight as the formula input
- **D-06:** **The body log is the only source of weight.** A weight typed on the Targets page is saved as today's weigh-in. The formula uses the trend weight once there are enough weigh-ins, and the latest weigh-in before that. There is no separate profile weight. — **Reversibility:** costly — `profile.json` and the goal engine are built around reading weight from the body log; adding a separate field later means a migration and deciding which one wins.
- **D-07:** When the trend weight drifts from the weight the current target was built on, the app **offers** an update and never changes the target by itself. A quiet note on the Targets page, also shown after logging a weight, says for example "Your trend weight is 2.1 kg lower. Update target to 1,890 kcal?" Accepting it creates a new dated target effective today. The researcher or planner picks the drift threshold.

### Macros
- **D-08:** Protein can be set as **g per kg (or g/lb) of body weight**, alongside grams and percent. With protein set this way, fat and carbs can fill the remaining calories.
- **D-09:** Each macro keeps the mode the user chose. In percent mode the grams rescale when the calorie target changes, in grams mode the grams stay fixed and the shown percent changes, and in g/kg mode the grams follow the weight. Every macro shows grams, percent and kcal together (4/4/9). Percent mode must still sum to 100%.
- **D-10:** The presets (balanced, high-protein, low-carb, keto) fill in the fields. They do not lock a mode.

### Weekday plans
- **D-11:** **Named templates plus a weekday picker** (Cronometer's Macro Scheduler). The user makes templates such as "Training" and "Rest", each with its own calories and macros, and assigns one to each weekday. The diary shows which template applies to the day shown.
- **D-12:** A template's calories are an **offset from the calculated target** (Training +300, Rest −200), so all templates move together when the weight or goal changes. The safety floor applies to each day's resulting number. Template changes are dated like targets (D-06 carried rule).

### Diary budget display
- **D-13:** The diary summary bar (Phase 3 D-02) gains **Remaining** kcal with the formula line ("Target 2,100 + Exercise 240 − Food 1,700") and thin progress bars for protein, carbs (net carbs, matching the diary) and fat as eaten / goal. When the user goes over a target, it shows in a calm amber with "over by 120", never red. Exercise counts at the add-back percentage.

### Exercise
- **D-14:** The Diary gets a fifth **Exercise** section after Snacks, with its own Add button. Each row shows the activity, the duration and the kcal ("−320 kcal"), and the section feeds the Remaining line.
- **D-15:** The activity picker searches about 100+ Compendium activities, with recents shown first (the same pattern as food). The user can also save **custom activities** (a name plus a MET value or kcal per hour). These are stored apart from the cited table and never mixed into `mets.tsv`.
- **D-16:** The add-back percentage setting lives on the **Targets page**, beside the calorie target, with a one-line note that estimates are rough.
- **D-17a:** A **kcal override sticks**. It is shown with a small "edited" tag and a "Use estimate" link. Changing the duration only recomputes entries that are still on the estimate.
- **D-17b:** An entry **freezes** its MET, duration, the weight used (the trend weight on that day) and its kcal at log time. Later weigh-ins never rewrite past workouts, the same rule as frozen food.
- **D-17c:** Exercise rows are copied by "Copy yesterday" and undo as one step together with the food (Phase 3 D-12 and D-13).
- **D-17d:** Exercise entries carry a source field (Compendium, custom, and later "workout"), so the future Workouts tab (Deferred) can add its sessions' calories to this same section without a format change.

### Body log and weight chart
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

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Planning
- `.planning/ROADMAP.md` §Phase 4: goal, success criteria, research questions (floors, cap wording, Compendium 2024 edition and terms), plan split 04-01 to 04-03, and the TRK-05 backup carry-over
- `.planning/REQUIREMENTS.md`: GOAL-01 to GOAL-07, EXER-01 to EXER-03, BODY-01 to BODY-03
- `.planning/STATE.md` §Decisions: net MET rule, the Compendium licence note, PROFILE_FORMAT and JOURNAL_FORMAT history

### Research
- `.planning/research/PITFALLS.md`: Pitfall 8 (exercise double counting, net vs gross), 9 (unsafe targets, floors, caps, units, rounding drift, dated targets), 12 (misleading weight charts, noise), 17 (eating-disorder-sensitive design), 18 (macro percent vs grams)
- `.planning/research/ARCHITECTURE.md`: `profile.json` with `targets: Vec<TargetSet { effective_from_day, ... }>`, the `tracker/goals.rs`, `exercise.rs` and `body.rs` module split, `DayView` with remaining and target at that date, and the shell-supplied local day
- `.planning/research/FEATURES.md`: the Cronometer Targets + Profile page, Macro Scheduler, diary energy summary and dashboard weight goal forecast

### Prior phase decisions
- `.planning/phases/03-food-diary/03-CONTEXT.md`: diary layout (D-01 to D-03; the summary bar left room for remaining), undo and copy semantics (D-12, D-13), net carbs (D-16)
- `.planning/phases/02-tracker-data-and-food-database/02-CONTEXT.md`: journal storage, backup and restore, units rules
- `.planning/phases/02.1-tiffin-rebrand-updater-and-sort-control/02.1-CONTEXT.md`: Tiffin naming, the warm dark mode and `Segmented` control

### Design
- `DESIGN.md`: the app's design system (follow it, not Cronometer's look)
- `referenceImages/cronometer/`: Targets + Profile, Macro Scheduler and weight chart screenshots

### Project rules
- `.claude/CLAUDE.md`: `Result<T, String>`, `write_atomic`, `mutate_journal`, Svelte 5 runes, CSS variables, logic in the `recipe_box` crate

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- `tracker::journal::Profile` (app/src/tracker/journal.rs:105): currently only `format`; the goal engine fills it in. `Journal::profile_mut()` (journal.rs:295) is the write path.
- `tracker::journal::{JournalMonth, DiaryEntry}`: month files gain exercise and body record lists with the same uid, modified and deleted_at shape. `tracker::diary` builds the day view that gains remaining and targets.
- `tracker::day::{Day, local_day}`: day keys and weekday for the per-weekday template lookup.
- `mutate_journal` (desktop/src-tauri/src/lib.rs) and the journal undo slot (Phase 3).
- Svelte: `DiaryPage.svelte` (summary bar and sections), `AddFoodDialog.svelte` (recents-first search pattern for the activity picker), `EditEntryDialog.svelte`, `Dialog.svelte`, `Segmented.svelte`, `Sidebar.svelte`, `FoodSearch.svelte`.
- `Section` type in `desktop/src/lib/api.ts:45` gains `'targets'` and `'body'`.

### Established Patterns
- Display-ready Rust view structs, hand-mirrored in `api.ts`. Every `await api.*` call sits in try/catch with `fail`.
- Unknown is never 0. Frozen values at log time. Soft deletes with undo.
- No chart library exists yet. 04-03 adds the reusable SVG chart component (d3 scales only), which Phase 5 reuses.

### Integration Points
- New `tracker/goals.rs`, `tracker/exercise.rs`, `tracker/body.rs` in the crate, and command modules `goals.rs`, `exercise.rs`, `body.rs` in `desktop/src-tauri/src/`, registered in `invoke_handler`.
- `app/data/mets.tsv` (new, compiled in like `foods.tsv`).
- Backup and restore bundle functions for the new record kinds.

</code_context>

<specifics>
## Specific Ideas

- The owner tracks macros by weighing food and eats high-protein, so protein in g/kg is how they think about it.
- Example drift prompt: "Your trend weight is 2.1 kg lower. Update target to 1,890 kcal?"
- Example diary line: "Remaining 640 kcal · Target 2,100 + Exercise 240 − Food 1,700".
- Example body headline: "Trend 78.4 kg, −0.3 kg/week".

</specifics>

<deferred>
## Deferred Ideas

- **Workouts tab inspired by openGym** (https://github.com/DuarteSantos8/openGym). The owner wants a full strength-training tab: routines (per weekday or A/B/C rotation), guided sessions with sets, reps, RIR/RPE and a rest timer, history editing, PR detection, and possibly progression rules, 1RM curves and a muscle map. The owner chose (2026-11-17) to make it a **new phase after Phase 4** (for example 4.1), built natively in Svelte and Rust with openGym as a reference only. The constraints are:
  - openGym is AGPL-3.0 and Tiffin is MIT, so no openGym code is copied.
  - openGym's exercise media (© Gym visual) is licensed for openGym only, so none of it is used.
  - Any exercise list must come from a redistributable source.
  - Workout sessions feed their calories into the Diary's Exercise section through D-17d.
  - Add it with `/gsd-phase` (insert after 4).

</deferred>

---

*Phase: 04-targets-exercise-and-body*
*Context gathered: 2026-11-17*
