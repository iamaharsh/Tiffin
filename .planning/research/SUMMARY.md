# Project Research Summary

**Project:** Tiffin (code name: Recipe Box), milestone 1: egui removal, data-safety hardening, desktop calorie and health tracker
**Domain:** Local-first recipe manager (Rust crate `recipe_box` + Tauri 2 + Svelte 5, Windows desktop) gaining a Cronometer / MyFitnessPal-style nutrition tracker
**Researched:** 2026-11-13
**Confidence:** MEDIUM-HIGH

## Executive Summary

Tiffin is adding a food diary, macro and calorie targets, exercise, body measurements, barcode and label-photo intake to an app that already has a recipe library, My Foods, a bundled USDA/CNF nutrition table and Windows OCR. Experts building this class of product converge on a few rules: keep the diary offline-first against a bundled food database, freeze nutrition values into each log entry at log time, treat every calorie target as dated history, and keep online lookups (Open Food Facts) to explicit actions only. Every nutrition calculation should live in the pure Rust crate so the later web and mobile builds reuse it, and the Svelte UI should only display numbers Rust returns.

The recommended approach is a strict ordering. First, remove the egui app and fix the two known holes: a damaged `library.json` is treated as first run and overwritten with sample data, and curl receives unvalidated URLs. Only after that, add the tracker in its own storage: diary, exercise and body records go into month-sharded JSON files under `journal\`, next to `library.json`, not inside it. The library is one JSON document that is rewritten, snapshotted and backed up whole; putting years of diary in it would multiply snapshot size, couple the diary's failure to the recipe library's, and let older builds silently strip new fields. New dependencies are few: `rxing` 0.9.4 for barcode decoding in Rust, `jiff` for civil dates, `strsim` for typo tolerance, and `d3-scale`/`d3-shape`/`d3-array` with hand-rolled SVG charts. No database engine is added; the bundled food table (about 12.7k rows, growing to about 18-25k) stays an in-memory index.

The key risks are data loss during the library and egui changes, nutrition values silently changing history (a recipe, My Food or database edit must never rewrite a past day), UTC-based "today" putting late-evening meals on the wrong day, zero-as-unknown nutrients, and calorie targets that are unsafe or silently changed. Each has concrete prevention steps below, and most must land in the phase that introduces the data they protect, because that data cannot be repaired afterwards.

## Key Findings

### Recommended Stack

The existing stack (Tauri 2.12.5, Svelte 5.57.3, Vite 8, ureq 2, scraper, serde JSON store, `image` 0.25) is kept. Only the new pieces are chosen here, verified against crates.io and npm on 2026-11-13; barcode decoding was run in a scratch project.

**Core technologies:**
- `rxing` 0.9.4 (default features off; features `image`, `oned`, `decoders`, `encoding_rs`): pure-Rust ZXing port that decodes EAN-13, UPC-A, EAN-8 and UPC-E from still images. Reuses on WASM and mobile, no C toolchain. Multi-scale retry is mandatory: decoding failed at about 2 px per module. `encoding_rs` is required or the build fails.
- `jiff` 0.2 (civil dates): day arithmetic and "today" from a local date; store diary days as `YYYY-MM-DD`, never UTC timestamps. `chrono` is an acceptable fallback.
- `strsim` 0.11 (Damerau-Levenshtein): typo fallback in food search, used only when a token has no prefix hit.
- `ocrs` 0.14 / `rten` 0.28 (spike only): portable OCR candidate for label photos, adopted only if it beats Windows OCR on the user's real labels.
- `d3-scale` 4.0.3, `d3-shape` 3.2.1, `d3-array` 3.x: math for hand-rolled SVG charts. No chart framework (`layerchart`, `chart.js`, `echarts` rejected as heavy or canvas-based).
- Existing `image` 0.25.10 (EXIF orientation, resize), `ureq` 2.x (leave as is), `serde`/`serde_json`, and the existing in-memory token index in `nutrition.rs` (extend, do not replace).

**Decisions that are not library choices:**
- No SQLite, no tantivy. Branded foods come from Open Food Facts online, not a bundled table (USDA Branded is 432 MB zipped).
- Open Food Facts: v3 product endpoint for barcodes (v2 is deprecated); Search-a-licious for name search; called from Rust only; never search-as-you-type.
- MET values: a hand-curated, unaltered subset (about 100-200 activities) of the 2024 Adult Compendium in `app/data/mets.tsv`, with citation.
- Barcode decoding in the Rust crate, not the webview (`BarcodeDetector` is not available on Windows).
- Windows OCR stays for milestone 1 behind an `OcrEngine` trait; label parsing stays in the crate.

### Expected Features

Derived from Cronometer screenshots (18 of 41 reviewed in detail), MyFitnessPal behaviour, and the repo. Tiffin copies Cronometer's information architecture, not its look.

**Must have (table stakes):**
- Per-day diary with Breakfast, Lunch, Dinner, Snacks, date prev/next and a calendar jump; per-group and daily kcal and macro totals.
- Add entry by search: amount in g, oz, cups, tbsp, servings or counts (only units the food supports); live recalculation; remembered last amount and unit per food.
- Recent and frequent foods shown before typing; quick add (kcal and optional macros, no food attached).
- Copy previous day, copy a meal group, clear day with confirmation and undo; mark day complete (complete days drive averages and trends).
- Daily totals vs targets with remaining kcal, where Remaining = Target + Exercise - Food; net carbs as carbs minus fibre (labelled).
- Targets: Mifflin-St Jeor BMR x activity factor, goal rate with floor and cap, macro grams or percent, presets, a visible target breakdown.
- Profile: sex, birth date, height, weight, activity level (defined as non-exercise daily life), units.
- Exercise log: MET x kg x hours (net, see below), manual kcal override, eat-back percentage setting (default 100%).
- Biometrics: weight, body fat, measurements, one value per day; weight chart with range selector and smoothed trend; energy history chart.
- Barcode from image (file picker and drag-and-drop); label photo to custom food; "can't find it" fallback chain (database, barcode, label photo, manual).
- Diary and biometrics included in backup, snapshot/restore and CSV export; kcal or kJ display.

**Should have (differentiators):**
- "Log this recipe" as N servings or grams eaten, and "log today's planned meals" from meal plans (the strongest reason to use the tracker inside Tiffin).
- Per-weekday targets with named templates (Macro Scheduler), stored as dated target versions.
- Weight trend (EMA) and goal forecast date, worded as "forecast".
- Remaining-macro hints ranked offline from the database and the user's own recipes.
- Streaks (complete days only), water, day notes, nutrition report over a period (complete days only).

**Defer (v2+ or later milestone):**
- Micronutrient panel and nutrient search ("Oracle"): needs widened food data and nutrient columns. Decide the columns before the entry shape freezes, but build later.
- Custom Meals and Repeat Items: copy-day and recents cover most of the need first.
- Adaptive (MacroFactor-style) targets: need weeks of complete-day data.
- Fasting, Snapshots/progress photos, Print report, nutrient balance gauges, sleep, CGM, blood pressure, supplements.
- Anti-features: AI, voice, wearables, live camera, accounts, social, cloud sync of the diary, gamified streaks, red over-target states.

### Architecture Approach

Three layers with one-way dependencies. The Svelte UI (`DiaryPage`, `FoodSearchDialog`, `GoalsPage`, `BodyPage`, `ExercisePage`, `TrendsPage`) shows what Rust returns and does no nutrition math. Tauri command files (`diary.rs`, `foods.rs`, `goals.rs`, `exercise.rs`, `body.rs`, `trends.rs`, plus a new `state.rs` holding `AppState { lib, journal, store, undo }`) are thin wrappers. The crate holds all rules, split into `foods/` (bundled read-only DB, search, portions, Open Food Facts client and cache, barcode decode) and `tracker/` (journal month files, diary, exercise, body, goals, trends). `tracker` depends on `foods` and `model::Nutrition`; neither imports `Library`.

**Major components:**
1. `tracker/journal.rs`: month files (`journal\2026-11.json`) and `profile.json` with lazy load, atomic save with fsync, quarantine of damaged files, a format guard (newer format opens read-only), per-month snapshots on a slow cadence, and `uid` / `modified` / `deleted_at` fields for later sync.
2. `tracker/diary.rs` with frozen entries: each entry stores name, source reference (`Bundled(id)`, `MyFood(uid)`, `Off(gtin)`, `Recipe(uid)`, `Custom`), amount as entered, grams, and the nutrition basis at log time. Totals are computed on read, never stored.
3. `tracker/goals.rs`: pure functions for calorie targets and macro grams, with dated `TargetSet` versions in `profile.json`; a past day is judged against the target that was in force then.
4. `foods/db.rs` (extracted from `nutrition.rs`), `foods/search.rs` (ranking with source priority and recency), `foods/portions.rs` (units to grams from the DB's density and counts), `foods/off.rs` (Open Food Facts with cache and token-bucket limiter, split from `labels.rs`), `foods/barcode.rs` (pure decode from bytes).
5. `state.rs` and `mutate_journal`: a diary write saves only the touched month file and returns a fresh `DayView`; library writes keep using `mutate`.

Storage layout: `library.json` (recipes, pantry, groceries, meals, My Foods, settings; unchanged); `journal\profile.json`; `journal\YYYY-MM.json`; `journal\history\`; `cache\off-products.json` (disposable, outside backup and sync); `photos\` (unchanged). The food table is a read-only asset compiled into the binary.

Two removal-order constraints are structural: the egui app is removed in a specific order (safety net, fix `Store::load`, harden URLs, retarget the Claude inbox flow, remove `is_running()`, delete code, housekeeping, docs), and no tracker code starts before the `Damaged` load result, the reload-free `mutate`, and the single-shell module layout exist.

### Critical Pitfalls

1. **Damaged library treated as first run, plus repair variants.** `Store::load()` returns `None` for both missing and unparseable, and callers seed sample data. Fix: a four-state load result (`Missing | Loaded | Damaged | TooNew`); only `Missing` seeds; copy the damaged file to a dated name; never save over it; never rotate an unparseable primary into `.bak`; add `schema_version`; keep the data folder name stable through the rebrand. Test the matrix (missing, empty, truncated, wrong shape, newer version, damaged primary with good or damaged `.bak`). Phase 1, before any diary exists.
2. **Removing egui in the wrong order.** Hidden logic reachable only from `ui/`, stale shortcuts and installers pointing at the removed exe, the `is_running()` double-writer window, and the Claude inbox skill that hardcodes `app\target\debug\recipe_box.exe --import`. Fix: follow the ordered steps; `grep` for `feature = "egui"`, `eframe` and `rfd` to zero hits; keep the two `ui/groceries.rs` tests by moving them; test the Claude flow after `cargo clean`. Phase 1.
3. **Curl option injection and redirects.** `fetch_bytes` and `fetch_with_system_curl` pass URLs without `--` or `--proto`; redirects can reach `file://`. Fix: one validated entry point in `importer`, rejecting non-http(s), userinfo, and leading `-`; arguments `-q --proto =http,https --proto-redir =http,https --max-redirs 5 --max-time 20 --max-filesize <cap> -- <url>`; tests for `file:///`, `-o x`, `--config x`, `ftp://`, redirect to `file://`. Open Food Facts fetches use the same function. Phase 1.
4. **Diary "today" in UTC.** `model::today()` is `now_secs()/86400`. A meal logged at 8 pm Pacific lands on tomorrow. Fix: the shell passes the local calendar date to every tracker command; the crate never decides "today" for tracker data; store days as `YYYY-MM-DD` chosen at log time; test around midnight and DST. Phase 2.
5. **Missing nutrient treated as zero.** `Nutrition` is seven plain `f32`s, the TSV parser uses `unwrap_or(0.0)`, and OFF import fills 0.0. Fix: diary values are `Option`, shown as "-", never summed as zero; import records a "not reported" marker; daily totals show partial data. Decide the nutrient list and column layout in Phase 2, before entries freeze the shape. Phase 2 (model), Phase 3 (import).
6. **Logged recipe servings or My Food edits rewrite history.** Fix: immutable entry snapshots; reference by `uid`, never numeric `id` (the documented cross-device mislink bug); validate serving counts and ask rather than default to 1; a test that edits a recipe after logging and asserts the day total is unchanged. Phase 2 (shape), Phase 4 (logging).
7. **Unsafe calorie targets and unit confusion.** Fix: clamp in the crate, not the UI (floor of about 1200 kcal female / 1500 male or never below 0.8 x BMR, cap on loss rate, BMI guard, minimum age); show the original request, the clamped result, and the reason; store kg canonically; store targets as dated records; compute from trend weight, not the last weigh-in; change targets only after explicit confirmation. Phase 5.
8. **Exercise double-counting.** Activity level means non-exercise daily life; logged exercise uses net `(MET - 1) x kg x hours` when added on top of a BMR-based target; store kcal per entry so later weight changes do not rewrite history; neutral wording, no "eat back" prompts by default. Phase 7.
9. **Health data in plaintext cloud sync and logs.** Diary and body data stay out of folder sync this milestone (show "diary stays on this PC"); no weights or food names in logs; OFF requests carry only the barcode; add a root `.gitignore` and review `referenceImages/` before commit; "delete" must state that snapshots and backups may keep the entry. Phases 2 and 10.
10. **Open Food Facts and label-OCR data errors.** Crowdsourced values with kJ-only energy, salt for sodium, missing serving size (code falls back to 100 g silently), per-100 mL liquids, and bilingual or "% Daily Value" misreads. Fix: validation pass (macros per 100 g sum below about 100, kcal close to 4P+4C+9F); values shown in an editable draft before saving; never log straight from OCR or OFF; label fixtures with expected output; cache by GTIN. Phase 9.

## Implications for Roadmap

The research supports ten phases in dependency order. The first two are blockers; each later phase depends on at least one earlier one. Names are provisional.

### Phase 1: Cleanup and data safety
**Rationale:** Every later phase depends on a trustworthy load path and a single front end. Removing egui and the `is_running()` guard must come after the damaged-file handling exists; the curl fix is small and independent.
**Delivers:** egui app deleted (`ui/`, `main.rs`, `instance.rs`, `shortcut.rs`, egui and rfd dependencies); `Store::load` returns the four-state outcome with quarantine and a locked store; `mutate` without reload-from-disk; one validated URL function with curl hardening; the Claude inbox flow retargeted to the desktop binary; `.gitignore`; a safety copy of the user's data folder taken before any change; updated architecture docs.
**Uses:** existing `storage.rs` `write_atomic` (add fsync); `Store.read_only` repurposed.
**Avoids:** Pitfalls 1, 2, 3; the "classic app still writing" window.
**Addresses:** cleanup and hardening requirements in PROJECT.md.

### Phase 2: Tracker foundations (no UI)
**Rationale:** Storage shape, identifiers, dates and nutrient representation are expensive to change once data exists.
**Delivers:** `tracker/journal.rs` (month files, profile file, atomic writes, format guard, quarantine, per-month snapshots); shared `read_json_with_backup` and `write_atomic`; `BackupFile` extended with `#[serde(default)] journal` (old backups still restore; "recipes only" or "everything" restore choice); `state.rs` with `mutate_journal`; `foods/db.rs` extracted from `nutrition.rs` with the existing tests as the safety net; `Gtin` newtype (string, check digit); `jiff` dates as `YYYY-MM-DD`; nutrient list and `Option` semantics decided; a synthetic 3-year journal benchmark to confirm write time.
**Avoids:** Pitfalls 4, 5, 6 (entry shape), 10, 11; the "diary in `Library`" anti-pattern.
**Addresses:** data-safety table stakes; backup and export of diary data.

### Phase 3: Food database, search and portions
**Rationale:** A diary entry needs a food to pick, and the database build must be right before anything is frozen from it.
**Delivers:** `build_foods.py` extended to FNDDS and the 2026 CNF (run with `python -I`); spot-check tests (about 25 foods); nutrient-id map in one place; a build-time 4P+4C+9F check; source priority and canonical names to avoid duplicates; `foods::search` with token-prefix ranking, recency and last-used boost, `strsim` fallback; `foods::portions` with density and counts, the cup definition as a setting (default US 236.588 mL); background index load; target 50 ms per keystroke.
**Uses:** `jiff`, `strsim`, existing `ingredients::match_key`.
**Avoids:** Pitfalls 7, 14, 19, 20.
**Addresses:** database search, portion units, typo tolerance.

### Phase 4: Diary core
**Rationale:** The core loop. Depends on Phases 2 and 3.
**Delivers:** four meal slots (stable enum); add entry from database, My Food, or a recipe serving (snapshotted at log time, referenced by `uid`); edit amount, move slot, delete with entry-level undo toast; per-slot and daily totals in Rust (`DayView`); `DiaryPage` and `FoodSearchDialog`; quick add; local date supplied by the shell.
**Implements:** frozen-snapshot pattern; `mutate_journal` command shape.
**Avoids:** Pitfalls 4 (UI date), 6, 21, 22, 23.
**Addresses:** diary, add-entry, quick add, recipe and My Food logging.

### Phase 5: Targets, profile and macro goals
**Rationale:** The diary needs a target to show against. Safety rules must exist before any target is displayed or saved, and are cheapest to get right in one pure module.
**Delivers:** `tracker/goals.rs` (Mifflin-St Jeor, activity factor, goal rate, floor and cap, BMI guard, macro modes grams / percent / g per kg, presets validated at the resolved calorie target); dated `TargetSet` versions; "update target?" prompt after a weight change; target breakdown; `GoalsPage`; neutral over-target styling; clamp explanations; "not medical advice" line.
**Avoids:** Pitfalls 9, 17, 18.
**Addresses:** profile, calorie target, macro goals, presets.

### Phase 6: Speed features
**Rationale:** These make daily use bearable and are cheap once Phase 4 exists.
**Delivers:** recent and frequent foods; copy previous day; copy a meal group; mark day complete (drives averages); clear-day with undo; log today's planned meals from a meal plan; keyboard-first entry; streaks (complete days only); day notes.
**Avoids:** Pitfall 20; copy-as-new-entries rule so history cannot change.
**Addresses:** differentiator (meal-plan logging), speed table stakes.

### Phase 7: Exercise
**Rationale:** Needs weight (from the Phase 5 profile) and feeds the budget in the Phase 4 totals.
**Delivers:** `tracker/exercise.rs` with the MET table (`app/data/mets.tsv`, unaltered, cited); net kcal `(MET - 1) x kg x hours`; manual kcal override; eat-back percentage (default 100%); negative exercise rows in the diary; recent exercises.
**Uses:** the 2024 Compendium subset; email the compendium maintainers before any release.
**Avoids:** Pitfall 8.
**Addresses:** exercise table stakes.

### Phase 8: Biometrics and trends
**Rationale:** Charts need real diary, body and goals data. Trend math is pure and standard.
**Delivers:** `tracker/body.rs` (weight, body fat, measurements, one value per day, edit and delete, plausibility check on entry); EWMA trend over calendar days with gap handling (raw points faint); `tracker/trends.rs` range queries; hand-rolled SVG `LineChart` and bar components (d3 scales only), with a data-table toggle and reduced-motion support; energy history; weight change summary; goal forecast date with a "not enough data" state; dashboard with four cards.
**Uses:** `d3-scale`, `d3-shape`, `d3-array`; the `dataviz` skill for chart work.
**Avoids:** Pitfall 12.
**Addresses:** biometrics and trend charts.

### Phase 9: Barcode and label capture
**Rationale:** Depends on the logging dialog (Phase 4) and the OFF cache rules. The pure decoder can be built and tested in parallel with Phases 2 to 4.
**Delivers:** `foods/barcode.rs` with `rxing`, multi-scale and four-rotation retry, UPC-A to EAN-13 padding, check-digit validation before any network call, decode on a worker thread with an image size cap; `foods/off.rs` (v3 endpoint, token bucket at 12/min product and 8/min search, backoff, permanent GTIN cache, validation pass, custom User-Agent with a contact address the owner supplies); label photo to a draft custom food through the `OcrEngine` trait, with the PowerShell temp-file and execution-policy fixes; a timeboxed bake-off of `ocrs` against Windows OCR on 10-20 real labels.
**Uses:** `rxing` 0.9.4, `image` 0.25, the existing OCR parser.
**Avoids:** Pitfalls 13, 15, 16; path-taking commands (accept bytes only).
**Addresses:** barcode from image, label photo to custom food, not-found chain.

### Phase 10: Release review (privacy, copy, sources)
**Rationale:** Cross-cutting review that cannot happen earlier because the features must exist.
**Delivers:** privacy checklist (logs, exports, snapshots, sync folder, fixtures); About and data-sources screen with Open Food Facts, USDA, CNF and compendium credits and licence text; safety-copy review (no red states, no streak shaming, support resource checked at release); fake demo data only in fixtures; "delete all my health data" with snapshot pruning.
**Avoids:** Pitfalls 10, 17, 25.

### Phase Ordering Rationale

- Phase 1 comes first: the damaged-file and single-writer fixes are prerequisites for any data the tracker writes, and the egui removal must not overlap with new persistence.
- Phase 2 precedes Phases 3 to 9: entry shape, nutrient representation, date type and storage layout are one-way decisions. Micronutrients are not built now, but the nutrient columns are decided here, because any column added later is missing from every earlier entry.
- Phase 3 precedes Phase 4: a diary entry is a frozen copy of a food, so there must be a food search to create one.
- Phase 5 (targets) is separate from Phase 4 (diary); the diary shows totals without a target until Phase 5 lands.
- Phase 7 follows Phase 5: exercise needs the profile weight, and budgets need targets.
- Phase 9 comes last among the data-entry phases: its online and image parts depend on the dialog and cache rules, and its risks are the least certain.

### Research Flags

Phases likely needing deeper research during planning:
- **Phase 3:** current FDC nutrient ids (Atwater general 2047 / specific 2048 vs 1008 for SR Legacy; Foundation Foods energy), NLEA vs total sugars and fat ids, CNF conversion-factor table layout, and a size and time benchmark of the index approach.
- **Phase 5:** exact calorie floors (1200 / 1500 kcal are convention, medium confidence), the rate cap wording, and the support resource for the user's country (verify at release).
- **Phase 7:** Compendium edition (2024 Adult), redistribution terms (site says free for commercial use but asks that MET values not be changed; email the maintainers), and whether the PDF values transcribe cleanly.
- **Phase 9:** `rxing` on real phone photos (decode verified on generated images only); Open Food Facts rate limits (docs say 15 and 10 per minute; one snippet says 100 per minute; design for the lower value and recheck); the OCR bake-off.

Phases with standard, well-documented patterns (skip research-phase):
- **Phase 1:** code-specific and fully mapped from source; the research already contains the ordered plan.
- **Phase 2:** atomic writes, serde, month sharding and backup extension follow the existing `storage.rs` patterns.
- **Phase 4:** frozen-snapshot entries and command shape are fully specified in ARCHITECTURE.md.
- **Phase 6:** copy and recents patterns are standard tracker behaviour.
- **Phase 8:** EWMA and hand-rolled SVG charts are standard; only accessibility details need review.

## Confidence Assessment

| Area | Confidence | Notes |
|------|------------|-------|
| Stack | MEDIUM-HIGH | Versions verified on crates.io and npm 2026-11-13; `rxing` decode verified in a scratch build on generated images only; OCR quality and Compendium redistribution unresolved. |
| Features | MEDIUM-HIGH | Cronometer behaviour read from 18 of 41 screenshots (HIGH); MyFitnessPal behaviour and formulas (floors, activity factors, MET, 7,700 kcal/kg) are from established knowledge, not live-checked (MEDIUM). |
| Architecture | HIGH | Codebase facts read directly from `storage.rs`, `model.rs`, `nutrition.rs`, `labels.rs`, `importer.rs`, `lib.rs`; size estimates are arithmetic (MEDIUM). |
| Pitfalls | MEDIUM-HIGH | Code-checked items (load path, curl, UTC date, zero nutrients, OCR parser) are HIGH; OFF rate-limit figures conflict across sources; USDA id mapping and floor conventions are MEDIUM. |

**Overall confidence:** MEDIUM-HIGH

### Conflicts resolved in this summary

- **Date representation:** ARCHITECTURE.md proposes `day: i32` (days since 1970), following the crate's existing convention; STACK.md and PITFALLS.md propose `YYYY-MM-DD` strings. **I decided:** `YYYY-MM-DD` civil-date strings, because they match the month file names, are readable in exports, and are what the user sees. Convert with `jiff` at the edge if arithmetic is needed.
- **Exercise energy:** FEATURES.md shows gross `MET x kg x hours` in the exercise row; STACK.md and PITFALLS.md require net `(MET - 1)` when added to a BMR-based target. **I decided:** net by default, labelled in the UI, with the convention exposed as a setting.
- **Open Food Facts rate limits:** official docs (STACK, ARCHITECTURE) say 15 per minute for product reads and 10 for search; PITFALLS notes a snippet quoting 100. **I decided:** design for 12 and 8 per minute with backoff, as STACK proposes.
- **Micronutrients:** FEATURES.md defers the panel; ARCHITECTURE.md says the nutrient columns must be decided before the entry shape freezes. **I decided:** keep seven fields (kcal, protein, fat, carbs, fibre, sugars, sodium) plus `Option` semantics for milestone 1, add `serde` defaults for future columns, and build the micronutrient panel in a later milestone.
- **Phase order (targets vs diary):** ARCHITECTURE.md puts goals after the diary core; FEATURES.md puts targets first in the MVP. **I decided:** diary core (Phase 4) first, then targets (Phase 5), because the pure target engine can be built and tested in Phase 5 while the diary already shows totals.

### Gaps to Address

- **Open Food Facts User-Agent contact:** `Tiffin/<version> (<contact>)` needs an owner contact address that the project owner must supply. Do not invent one.
- **Compendium of Physical Activities licence:** the site says free for commercial use and asks that MET values not be changed; the journal article is reported as CC BY-NC-ND (unverified). Email the maintainers before any public release; personal desktop use is low risk in the meantime.
- **USDA public-domain wording and CNF licence:** PROJECT.md asserts public domain for FDC; the fetched pages did not state it. Confirm exact text on fdc.nal.usda.gov and open.canada.ca before release (Phase 10).
- **OCR accuracy on real labels:** Windows OCR versus `ocrs` is unmeasured; the Phase 9 bake-off decides. The label parser's bilingual and "% Daily Value" handling needs fixtures from the user's actual labels.
- **`rxing` on real photos:** only generated barcode images were tested. Collect 3-5 real phone photos from the user for the Phase 9 regression set; keep `zxing-cpp` as the escape hatch behind the same function.
- **Calorie floors and support resource:** 1200 / 1500 kcal and the 1% per week cap are convention; verify wording and the support resource at release.
- **Folder name through the rebrand:** the data folder `%APPDATA%\RecipeBox\` must stay stable (or be migrated with a marker); confirm with the user before any rename.
- **Live verification not run:** WebView2 `BarcodeDetector` support (not needed; the design does not depend on it); activity-factor and eat-back wording against Cronometer and MyFitnessPal help pages.

## Sources

### Primary (HIGH confidence)
- crates.io API, queried 2026-11-13: `rxing` 0.9.4, `jiff` 0.2.43, `strsim` 0.11.1, `ocrs` 0.14.0, `rten` 0.28.0, `image` 0.25.10, `rusqlite` 0.42.0, `tantivy` 0.27.0, `zxing-cpp` 0.5.3, `windows` 0.62.2.
- npm registry, queried 2026-11-13: `d3-scale` 4.0.3, `d3-shape` 3.2.1, `layerchart` 2.10.1, `layercake` 11.0.0, `barcode-detector` 3.2.3, `zxing-wasm` 3.1.6, `tesseract.js` 7.0.0.
- Local scratch build of `rxing` 0.9.4 with the feature set above: EAN-13, UPC-A and EAN-8 decode with blur, padding and 270-degree rotation; failure at about 2 px per module.
- Open Food Facts API documentation, https://openfoodfacts.github.io/openfoodfacts-server/api/ (rate limits, User-Agent, ODbL / DbCL / CC BY-SA, v3 recommended); live calls to `/api/v3/product/3017624010701` and Search-a-licious on 2026-11-13.
- Repository source (read directly): `app/src/storage.rs`, `app/src/model.rs`, `app/src/nutrition.rs`, `app/src/labels.rs`, `app/src/importer.rs`, `app/src/inbox.rs`, `app/src/main.rs`, `app/src/instance.rs`, `desktop/src-tauri/src/lib.rs`, `.planning/PROJECT.md`, `.planning/codebase/CONCERNS.md`.
- Cronometer reference screenshots in `referenceImages/cronometer/` (18 of 41 reviewed).

### Secondary (MEDIUM confidence)
- Chrome shape detection docs (https://developer.chrome.com/docs/capabilities/shape-detection) and MDN Barcode Detection API (experimental): platform support, not verified inside WebView2.
- 2024 Adult Compendium of Physical Activities, https://pacompendium.com/adult-compendium/ (terms quoted from the site; PDF only); paper https://pubmed.ncbi.nlm.nih.gov/38242596/.
- Canadian Nutrient File 2026 edition, Open Government Portal entry (licence wording via secondary source; confirm on open.canada.ca).
- USDA FoodData Central download page, http://fdc.nal.usda.gov/download-datasets/ (release dates and sizes).
- `ocrs` project and model files, https://github.com/robertknight/ocrs and https://huggingface.co/robertknight/ocrs/tree/main (read the model licence before bundling).
- Mifflin-St Jeor equation, activity factors, MET x kg x hours, 7,700 kcal per kg, EMA smoothing, 1200 / 1500 kcal floors: established domain knowledge (formulas HIGH; floor conventions MEDIUM).

### Tertiary (LOW confidence, needs validation)
- OCR on food packaging benchmark, arXiv 2510.03570 (abstract only).
- Calorie tracking and disordered-eating studies (small, not causal): PMC5700836, recatalyst.org article, Duke psychiatry blog (search snippets only).
- Open Food Facts barcode normalisation reference (page not found; GS1 knowledge used; verify in Phase 9).
- USDA Atwater nutrient ids (2047 / 2048) and Foundation Foods energy mapping (from knowledge; verify in Phase 3).

---
*Research completed: 2026-11-13*
*Ready for roadmap: yes*
