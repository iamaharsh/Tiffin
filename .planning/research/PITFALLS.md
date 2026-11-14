# Domain Pitfalls

**Domain:** Calorie / nutrition / health tracker added to an existing Rust + Tauri 2 + Svelte 5 recipe manager (single-JSON-library storage), plus removal of the legacy egui front end and two hardening fixes.
**Researched:** 2026-11-13
**Overall confidence:** MEDIUM-HIGH. Items marked (code) were checked against this repo's source. Items marked (docs) come from official docs fetched this session. Items marked (knowledge) are from established domain knowledge and should be spot-checked at phase-planning time.

## Suggested phase labels used below

The "Phase" lines map to this provisional order. The roadmapper may rename them.

| Label | Scope |
|-------|-------|
| P1 | Cleanup and data safety: egui removal, damaged-library handling, curl hardening, schema versioning |
| P2 | Tracker data model and storage: diary store, ids, dates, units, nullable nutrients |
| P3 | Food database: build pipeline, search, portions and density, dedupe |
| P4 | Diary core: logging, recipe and My Food entries, copy/recents |
| P5 | Profile, targets, macro goals, safety rules |
| P6 | Exercise |
| P7 | Body measurements and trends |
| P8 | Barcode and label scanning |
| P9 | Privacy, safety-copy and release review (cross-cutting, but start the copy in P5) |

---

## Critical Pitfalls

Mistakes that cause data loss, rewrites, or harm.

### Pitfall 1: A "damaged" library is still treated as "first run" (and variants of it)
**What goes wrong:** `Store::load()` returns `None` for both missing and unparseable (code: `app/src/storage.rs:79-92`, `desktop/src-tauri/src/lib.rs:545-557`). A naive fix (add an error branch) still leaves four ways to lose data once a diary exists:
1. `write_atomic` copies the current file to `.bak` before every save. If the primary is corrupt and anything saves, the corrupt file poisons `.bak` and the last good copy is gone.
2. A zero-length or truncated file (no `fsync`, code: `storage.rs:55-64`) is classified "missing" by a naive `exists()`/`len()` check.
3. A newer-schema file opened by an older build: serde ignores unknown fields, the older build re-saves, and the new diary/profile fields are silently erased. Unknown enum variants make the parse fail and look "damaged".
4. Renaming the data folder with the Tiffin rebrand (`%APPDATA%\RecipeBox\`) makes the library "missing", so the user gets sample data and an empty diary.
**Why it happens:** The load result has two states where it needs at least four: Missing, Ok, Damaged, TooNew.
**Consequences:** Years of diary and weight history replaced by sample data. This is the project's stated core value.
**Prevention:**
- Make load return an enum `Missing | Ok(lib) | Damaged{path, reason} | TooNew{found, supported}`. Only `Missing` seeds data, and sample data must never include diary, profile or biometric rows.
- On `Damaged`: copy (not move) the file to `library.damaged-<UTC stamp>.json`, show a blocking message, offer "restore from .bak / snapshot" and "start fresh", and refuse every save until the user chooses.
- Validate the primary parses before rotating it to `.bak`. Never rotate a file that does not parse.
- Add `schema_version` to the library and diary files. Refuse to save (open read-only) when the file's version is newer than the build supports.
- When `.bak` is used silently today (`storage.rs:79-92`), show a notice that the last change was not recovered.
- Keep `%APPDATA%\RecipeBox\` as the folder name through the rename, or migrate it explicitly with a copy and a marker.
- Test matrix: missing, empty file, truncated JSON, valid JSON wrong shape, newer version, damaged primary + good `.bak`, damaged primary + damaged `.bak`.
**Detection:** A test that loads a garbage `library.json` and asserts the file bytes are unchanged after startup. Any code path that calls `save` before the user has acknowledged a damaged state.
**Phase:** P1 (must precede any diary data existing).

### Pitfall 2: Removing egui in the wrong order, or removing too much
**What goes wrong:** The Tauri crate links the `recipe_box` crate with `default-features = false`, so `app/` is half UI and half shared logic. Deleting `app/src/ui/` first can orphan logic that only the UI exercised, and removing the `is_running()` guard before the classic exe is truly gone opens a window for two writers. Desktop shortcuts, installers and auto-start entries may still point at the old exe (`app/src/shortcut.rs`). `app/src/selftest.rs` and the egui screenshot checks are the only coverage for some behaviour.
**Why it happens:** Shared rules live in `app/src/ui/*.rs` (groceries, pantry, meals duplicates per CONCERNS.md), and `cfg(feature = "egui")` gates are scattered.
**Consequences:** Behaviour silently lost, build breaks late, or a user double-launches an old binary against the new schema (see Pitfall 1, TooNew).
**Prevention:**
- Order: (a) land schema_version and TooNew guard, (b) delete `main.rs`, `ui/`, egui dependencies and the `egui` feature in one change, (c) only then delete `instance::is_running()` and the read-only mode, (d) grep for `cfg(feature` and `egui`/`eframe` to zero hits.
- Before deleting, list each non-UI function currently only reachable from `ui/` and keep or port it. Keep the tests that live in `ui/groceries.rs`.
- Update installer and shortcut code so nothing launches the removed binary. Keep data-folder name stable.
- Keep `cargo test` for `app/` and `desktop/src-tauri/` green after each step; do not batch deletions with behaviour changes.
**Detection:** `cargo build -p recipe_box` fails or warns about dead code only after the deletion; `grep -rn "feature = \"egui\"" app desktop`.
**Phase:** P1.

### Pitfall 3: curl hardening done in callers, or only half done
**What goes wrong:** Adding `--` and `--proto` to one call site leaves others. Known gaps (code: `importer.rs:88-135`, CONCERNS.md): `fetch_bytes` has no `--`, no `--proto`; `file://` falls through; the classic path never checked the scheme; `fetch_with_system_curl` has no `--proto`. Also easy to miss:
- curl reads `~/.curlrc` / `%APPDATA%\_curlrc` unless `-q` is the first argument.
- Redirects: a validated `https://` URL can redirect to `file://`, `ftp://` or a private IP unless `--proto-redir =http,https` is set and redirects are capped.
- No size or time cap: an attacker page can serve gigabytes (`--max-filesize`, `--max-time`, `--max-redirs`).
- `curl` resolved from `PATH` on Windows can be hijacked; prefer `%SystemRoot%\System32\curl.exe`.
- Option injection is the real risk (arguments are passed via `Command::arg`, not a shell), so `--` plus a parsed-URL check is the fix, not shell escaping.
- Downloaded bytes then go to the image decoder: cap decoded dimensions (decompression bombs).
- New code in this milestone adds more untrusted fetches (Open Food Facts product JSON and its image URLs). They must go through the same function.
**Prevention:**
- One validated entry point in the importer fetch module: parse with the `url` crate, require scheme `http`/`https`, reject userinfo (`user:pass@`), reject empty host, reject leading `-` before parsing. Callers cannot bypass it because the curl-spawning helper is private to that module.
- Argument order: `curl -q --proto =http,https --proto-redir =http,https --max-redirs 5 --max-time 20 --max-filesize <cap> -L -s -S -o - -- <url>`.
- Optional: refuse loopback/private literal IPs. Low priority for a desktop app, but a cheap check for literal hosts.
- Tests (CONCERNS.md lists these as missing): `file:///C:/Windows/win.ini`, `-o x`, `--config x`, `ftp://`, `gopher://`, `https://u:p@host`, `http://127.0.0.1:1`, redirect to `file://` (use a local test server). Assert the function returns an error before spawning curl.
**Detection:** `grep -n "Command::new(\"curl\")"` should show exactly one call site; every other fetch uses it.
**Phase:** P1 (before OFF fetches in P8 are added).

### Pitfall 4: Diary "day" computed in UTC
**What goes wrong:** `model::today()` is `now_secs() / 86400`, which is the UTC day (code: `model.rs:94-96`). A meal logged at 8 pm in Vancouver (UTC-8) lands on tomorrow's diary. The same trap exists in the frontend (`new Date().toISOString().slice(0, 10)` is UTC). Additional traps:
- The window stays open past midnight, so a cached "today" goes stale.
- DST makes 23- and 25-hour days, so "day = 86400 s" arithmetic breaks.
- Travel and timezone changes shift when a "day" starts. Shift workers and late-night eaters want "day ends at 4 am" (Cronometer-style option).
- Storing diary times as UTC timestamps and re-deriving the day later changes history when the user changes timezone.
- Sync between devices in different zones (later milestones).
**Prevention:**
- Store the diary day as a calendar date string `YYYY-MM-DD` chosen at log time (the user's local date, or the date the user navigated to), plus an optional informational time-of-day. Never derive the day from a timestamp after the fact.
- Do date arithmetic on calendar dates (add/subtract days with a date type), not on seconds. The repo has `civil_from_days` helpers and no `chrono`; either add `chrono` (Local) or pass the local date in from the frontend and validate it in Rust. Decide once, in P2, and make `today()` accept it as input so it can be tested.
- Frontend: build the local date from `getFullYear()/getMonth()/getDate()`, never `toISOString()`. Re-evaluate "today" on window focus and at midnight.
- Tests: a clock at 23:30 local with a UTC-8 offset; DST transition days; the app open across midnight.
**Detection:** The first manual test after 4 pm Pacific shows tomorrow's diary. Any `now_secs()/86400` in new tracker code.
**Phase:** P2.

### Pitfall 5: Missing nutrient treated as zero
**What goes wrong:** The existing structures cannot represent "unknown". `Nutrition` is seven plain `f32`s (code: `model.rs:182-190`); the food table parser uses `v.parse().unwrap_or(0.0)` (`nutrition.rs:92-94`); the OFF importer fills `0.0` for absent nutrients (`labels.rs:268-275`, though it records a `missing` list). In a tracker this makes a food with no fibre data look like "0 g fibre" and silently lowers daily totals, sodium and sugar included. Different sources cover different nutrients: USDA SR Legacy has gaps (added sugars, vitamin D, many fractions), Foundation Foods often has analytical gaps, CNF differs again, and OFF is whatever the contributor typed.
**Prevention:**
- Diary and food records use `Option<f64>` (or a map of nutrient id to value) so absent is distinct from zero. Daily totals show "partial data" for a nutrient when any logged entry is missing it.
- Keep the seven-field `Nutrition` for recipes if needed, but do not extend its all-zero semantics to the diary. Decide the nutrient list for the tracker in P2 (energy, protein, fat, saturated, carbs, fibre, sugars, sodium at minimum) and design the table schema so adding a column does not need a rewrite.
- Import scripts record a per-food, per-nutrient "not reported" marker instead of 0.
- Never sum "per 100 g" values across foods; sum computed amounts.
**Detection:** Fibre or sodium totals that look implausibly low; a test food with a null nutrient that shows `0` in the UI.
**Phase:** P2 (model), P3 (import).

### Pitfall 6: Logged recipe servings change when the recipe changes
**What goes wrong:** If a diary entry stores only `recipe_id` and a serving count, then editing the recipe, changing its ingredient amounts, or the existing estimator bump (which recalculates every non-manual recipe on startup, code: `ui/mod.rs:296-306`) silently rewrites last month's totals. Deleting the recipe (or trashing, or a sync that re-ids it, code: `recipe_id` numeric, `model.rs:381,391`) orphans the entry. "Servings" is free text on recipes ("Serves 4-6", "makes 12 cookies"); parse failures give 0 or 1 and divide by zero.
**Prevention:**
- I decided: a diary entry is an immutable snapshot. At log time store: display name, source kind (usda/cnf/off/myfood/recipe/quick), reference ids (recipe `uid`, My Food uid, GTIN) for "log again" and navigation, the amount and unit as entered, grams resolved, and the full nutrient values computed for that amount.
- Totals read the snapshot values only. Editing a recipe or My Food never changes past entries. Offer an explicit "update my past entries" action on My Food edit only if asked for later.
- Reference by `uid`, never numeric `id`. The existing sync bug (meals pointing at the wrong recipe) came from numeric ids; do not repeat it. Give My Foods a stable `uid` too.
- Make recipe serving count a validated positive number at log time; if it cannot be parsed, ask the user instead of defaulting to 1.
- Recipe nutrition is typically computed from raw ingredient weights; when the user weighs cooked portions, the per-gram value differs. Offer "log by grams of the cooked recipe" only if the recipe has a cooked total weight; otherwise log by serving and say so.
**Detection:** A test that edits a recipe after logging and asserts the day's total is unchanged; a test that bumps the estimator version the same way.
**Phase:** P2 (entry shape), P4 (logging).

### Pitfall 7: Volume to grams guessed with a single density
**What goes wrong:** Logging "1 cup" needs a food-specific density. Using 1 g/mL for everything is wrong by 2x for flour (about 120 g/cup) versus sugar (about 200 g/cup), and for oil (0.92), honey (1.42), milk (1.03). Related traps: US cup 236.6 mL versus the 250 mL metric cup common in Canadian recipes; fl oz (volume) versus oz (weight); tablespoon 15 mL (US/CA) versus 20 mL (AU); imperial versus US pints and gallons; "1 medium banana" differs per source; raw versus cooked (rice about 365 kcal/100 g dry, about 130 cooked; the user weighs bowls, so this is high-impact); edible portion versus as-purchased (bones, peel); grams as "g" versus ml for drinks (OFF reports liquids per 100 mL under `_100g` keys, code: `labels.rs:265`).
**Prevention:**
- Offer only the units a food can support: always g, oz, and "serving" (if known); volume units only when that food has a portion row (USDA `food_portion` gram weight, CNF conversion factors table, My Food `serving_ml`, OFF `serving_quantity` with a volume). Otherwise disable cups and prompt for grams; do not fall back to water density without telling the user ("estimated" badge).
- Decide the cup size once (Canada: 250 mL) and put it in settings; keep it consistent with `ingredients.rs`/`nutrition.rs` recipe conversion. Reuse the existing density logic rather than writing a second table, and add a test that recipe nutrition and diary nutrition agree for the same food and amount.
- Carry cooked/raw in the food name and search ranking; never merge a raw and a cooked entry as duplicates.
- Make unit handling pure functions in `recipe_box` with a table-driven test.
**Detection:** A "1 cup flour" entry equal to "1 cup sugar" in grams; the diary and the recipe page disagree on the same food.
**Phase:** P3.

### Pitfall 8: Exercise calories double counted, and gross vs net confusion
**What goes wrong:** Three independent errors:
1. Activity multiplier plus logged exercise. If "activity level" is "moderately active" (which already includes habitual workouts) and the user also logs a run, the run is counted twice and the target inflates.
2. MET energy `MET x kg x hours` includes resting metabolism (1 MET). Adding the full value on top of a BMR-based target double counts the resting part; the net figure is `(MET - 1) x kg x hours`.
3. Estimates are noisy; weightlifting and generic MET entries are commonly overestimated, and eating back 100 percent makes a deficit disappear.
**Prevention:**
- I decided: the activity level in the profile describes non-exercise daily movement (sedentary to lightly active default), logged exercise adds net calories, and the profile screen says so in one line. A "count X percent of exercise calories" setting (default 100, with a note that estimates are rough) is a later enhancement, not a first-phase need.
- Use `(MET - 1)` and use the current weight (trend weight if available). Store the MET value and duration per entry, plus the resulting kcal so editing weight later does not rewrite history.
- Use one published MET source (the Compendium of Physical Activities; the 2024 update changed values, confirm the version) and record the version in the data file header. Do not hand-type MET values.
- Do not show a daily "you earned N calories, eat more" prompt by default (see Pitfall 17).
**Detection:** Target jumps by more than 20 percent when a workout is logged on a "very active" profile; kcal per hour for a 80 kg runner far above about 700 at moderate pace.
**Phase:** P5 (profile wording), P6.

### Pitfall 9: Unsafe calorie targets and goal rates
**What goes wrong:** Mifflin-St Jeor times an activity factor minus `rate x 7700 kcal/kg / 7` (about 1100 kcal/day for 1 kg/week) can produce targets below a safe floor for small, older or sedentary users. Related errors:
- Missing floors: a common convention is 1200 kcal for women and 1500 kcal for men as a minimum without supervision, which major apps enforce. Treat as MEDIUM confidence and double check the exact numbers when writing copy.
- Rate caps: cap loss at roughly 1 percent of body weight per week and no more than 1 kg/week; lower the cap near a healthy BMI.
- Body composition and age: Mifflin-St Jeor is not valid for under 18 and is unreliable at extremes; pregnancy and breastfeeding need different handling.
- `sex` binary in the formula: the formula has a +5 / -161 offset. For other/unspecified, ask which to use or use the midpoint (-78), and say so.
- Unit confusion: "0.5/week" in kg versus lb is a 2.2x difference. Do not store a rate without its unit; store canonical kg and convert in the UI. Height in ft/in, weight in lb: convert at the edge only.
- Rounding drift: lb -> kg -> lb repeated gives 175.2 -> 175.19. Store canonical kg as `f64`, keep display rounding in the UI, or store the entered value and unit.
- Target recomputed from a noisy last-weighed value makes the daily target jump. Compute from trend weight (Pitfall 12) and recompute only on profile changes or on an explicit "update my target" action.
- Overwriting the goal destroys history: past days' targets must stay as they were.
**Prevention:**
- Clamp in `recipe_box` code, not in the UI: floor, rate cap, minimum age, BMI guard (no loss goal when BMI < 18.5; gentle copy). When a user's request is clamped, show the original request, the clamped result and the reason; never silently change it.
- Store target history as dated records (effective-from date); a day's target is looked up by date.
- Unit tests with fixtures: 25 y male 80 kg 180 cm; 60 y female 55 kg 155 cm with a 0.75 kg/week goal; assert floors; assert kg and lb input produce the same internal numbers.
**Detection:** A generated target under the floor; two different targets for the same profile entered in kg versus lb.
**Phase:** P5.

### Pitfall 10: Health data stored and synced in plaintext without anyone deciding to
**What goes wrong:** Diary, weight, body-fat, measurements and profile are sensitive health data. Today everything lives in plaintext JSON in `%APPDATA%`, is copied into snapshots and backups (which never delete), is written whole into the cloud-folder sync file (OneDrive/Dropbox, code: `storage.rs:463-495`), and can show up in files that look harmless:
- The health export CSV/JSON that sits in Downloads (`app/src/health.rs`).
- The repo: there is no root `.gitignore`, and `referenceImages/cronometer/` (41 screenshots) may contain real personal data; test fixtures and `app/shots/demo-data/` must use fake numbers.
- Logs: `build-activity.log` and similar must never receive weights, food names or error messages that embed them.
- Recipe inbox / `--import` (code: single-instance and inbox): it accepts input from other apps, so keep the inbox from ever reading or writing diary data.
- Backups and snapshots keep "deleted" entries; users may expect deletion to remove data.
- OFF lookups send the barcode and the IP to a third party. That is acceptable, but profile fields (weight, height, age) must never go into any outbound request.
- Later web/mobile: Canada's PIPEDA and provincial health laws, and app store health-data rules, apply once there is a server; designing a separable diary store now makes encryption and account deletion tractable.
**Prevention:**
- Put the diary and biometrics in their own files (Pitfall 11) so sync, backup and export decisions can be made per data class. Add a setting "include health data in folder sync" defaulting to off or at least visible, and say which folder the data goes to.
- Mark in the UI when a backup/export contains health data.
- Add a root `.gitignore` before the tracker work starts (CONCERNS.md already flags the missing one). Review `referenceImages/` for personal data before any commit or share.
- Outbound requests: allow-list the fields (barcode only); add a test that the OFF request URL contains nothing but the code.
- Do not log health values. Use error types that carry kinds, not payloads.
- Deleting an entry should state that snapshots/backups may retain it until they rotate. Offer "delete all my health data" that purges the diary files and prunes snapshots.
**Detection:** `grep` the logs and snapshots for a test weight after a run; check which files in the sync folder contain `weight`.
**Phase:** P2 (storage layout), P9 (review).

### Pitfall 11: Diary stuffed into the single library JSON
**What goes wrong:** Every Tauri write reloads, parses, mutates, serialises and rewrites the whole library, makes a `.bak` copy and sometimes a full snapshot, and the sync file is rewritten whole (code: `lib.rs:322-345`, `storage.rs:55-130`, `storage.rs:463-495`). Recipe edits are rare; diary writes are 5 to 20 per day, often at mealtimes while cooking. Rough size: about 10 entries a day with a stored nutrient snapshot is 300 to 600 bytes pretty-printed each, about 1 to 2 MB per year of diary, plus exercise and weight. After two years every checkbox tick, snapshot, sync and backup carries megabytes of history. Snapshots multiply it. The whole-file model also couples the diary's failure mode to the recipe library's (one corrupt byte loses both) and makes a damaged-file recovery for either harder.
**Prevention:**
- I decided: the diary, exercise, biometrics and target history live outside `library.json`: one atomic-written file per calendar month (`diary/2026-11.json`) using the same `write_atomic` (with the `fsync` fix), each with `schema_version`. The recipe library keeps recipes, My Foods and settings. Profile and goals can stay in a small separate `profile.json`.
- Mutations only rewrite the month being edited; reading a range loads at most a few small files. Cache parsed months in memory with an mtime check.
- Snapshots: take them per file on a schedule, not on every save, and exclude the diary month files from per-edit library snapshots (or keep a rolling N-day diary snapshot). Backups: include the diary directory, but stream or zip rather than building one base64 JSON string (backup note in CONCERNS.md).
- Write compact JSON (no pretty-print) for diary files.
- Entries have stable `uid`s and an `updated` stamp from day one so a later sync can merge by uid. Do not repeat the numeric-id remap bug (CONCERNS.md).
- If research on features shows queries across years (nutrient trends), build a derived daily-totals cache (rebuildable, never the source of truth); if that gets complex, move the diary to SQLite (rusqlite) as a later migration, behind the same Rust API.
- Keep sync of diary out of scope this milestone (sync merge is deferred), but make the files merge-friendly.
**Detection:** Measure save time and library size with a synthetic 3-year diary in a test; set a budget (for example under 50 ms per diary write).
**Phase:** P2.

### Pitfall 12: Weight trend charts that mislead, and measurement noise treated as signal
**What goes wrong:** Daily body weight varies by 1 to 2 kg from water, glycogen and gut contents. Raw lines with a 0.3 kg "up!" annotation cause distress and false conclusions. Other traps: body-fat percentage from consumer bioimpedance scales is only accurate to several percentage points and varies with hydration, so charting to one decimal implies precision that does not exist; mixed kg and lb entries; multiple entries per day; time-of-day inconsistencies; gaps (no entry for 10 days) drawn as straight lines; one typo (81 vs 18.1) wrecking the y-axis; trend lines calculated with a window defined in entries not days.
**Prevention:**
- Compute a smoothed trend on dates (exponentially weighted moving average over calendar days, with gap handling), show raw points faintly, and base target/rate calculations on the trend value.
- Validate inputs on entry (plausible range, large day-to-day jump asks for confirmation); allow edit and delete.
- Canonical kg/cm `f64`; per-day rule: last entry wins or average, decided once.
- Show body fat and measurements with sensible rounding (0.1 kg, 0.5 percent) and let the user hide them. Do not auto-compute "lean mass" from noisy body fat as a headline number.
- Neutral colour for up and down. See Pitfall 17.
**Detection:** A single outlier moves the trend by more than a few tenths; lb users see 175.19.
**Phase:** P7.

---

## Moderate Pitfalls

### Pitfall 13: Open Food Facts data is crowdsourced and sometimes wrong
**What goes wrong:** The official OFF docs say there is no assurance the data is accurate, complete or reliable (docs). Recurring problems (knowledge, confirm on real samples):
- Per-100g versus per-serving mix-ups; values entered under the wrong basis.
- `energy-kcal_100g` absent while kJ is present (the existing code already falls back, `labels.rs:266`); kcal and kJ swapped; kJ divided by 4.184 versus the printed kcal (the label's own rounding differs).
- Salt entered where sodium was meant (sodium = salt / 2.5); mg versus g mistakes.
- Missing serving size: code falls back to 100 g (`labels.rs:258-261`), which makes "1 serving" mean 100 g without telling the user.
- Prepared versus as-sold values (`*_prepared_100g`), liquids per 100 mL under `_100g`, `serving_quantity` sometimes a string.
- Total of macros above 100 g per 100 g; kcal inconsistent with 4P+4C+9F by a wide margin; all-zero nutriments; vandalised or half-entered products; the same product under several barcodes; wrong-country versions of a product (Canadian and US recipes differ).
- Per-user and per-IP rate limits. The fetched OFF docs state 15 requests/min for product reads and 10/min for search per IP, with HTTP 503 and possible IP bans beyond that; a search snippet quoted 100/min for product reads. The figures conflict, so design for the lower number and re-check the docs in P8.
- Licence: data is ODbL, contents DbCL, images CC BY-SA (docs). Local use is fine; bundling OFF data, or redistributing exports of OFF-derived data, triggers attribution and share-alike duties.
**Prevention:**
- A validation pass on every OFF product before it becomes a My Food: macros per 100 g sum <= about 100, kcal within about 25 percent of 4P+4C+9F (alcohol 7 kcal/g adds exceptions), kcal between 0 and 900 per 100 g, serving quantity positive, nutrient names parsed from the official keys. Failures show a "check these numbers" banner and require the user to confirm. Never auto-save OFF data straight into the diary without showing the numbers once.
- Always keep the source stamp (`source`, GTIN, fetch date) on the My Food; the app already has a `source` field.
- Cache looked-up products permanently by GTIN (Pitfall 15) so the same barcode never hits the network twice. Send a custom User-Agent with the app name and a contact address that is not the user's personal address, add a global rate limiter (token bucket) and back off on 503/429. Never use OFF for search-as-you-type; the offline database does search.
- Fail gracefully offline: "Couldn't reach Open Food Facts. You can enter the label by hand or photograph it."
- Show attribution for OFF and image credit in an About/Data sources screen; do not ship OFF dump data inside the installer.
**Detection:** A products fixture set including known-bad payloads (energy only in kJ, salt only, no serving, prepared values) with unit tests.
**Phase:** P8.

### Pitfall 14: Duplicate and near-duplicate foods
**What goes wrong:** The same food appears from USDA Foundation, SR Legacy, FNDDS, CNF, OFF barcode, an older My Food, and a user-created entry. Search shows six "Cheddar cheese" rows with different kcal and the user picks randomly or the wrong one. A second scan of the same barcode creates a second My Food. Long USDA names ("Chicken, broilers or fryers, breast, meat only, cooked, roasted") are unreadable and rank badly. Raw/cooked/canned variants get merged by a naive dedupe.
**Prevention:**
- Source priority and a canonical display name decided in the build tool (`app/tools/build_foods.py`): one row per canonical food by default, with a "show all sources" expander. Order search by: user's own foods and recents, then curated generic (Foundation/CNF), then SR Legacy, then the rest. Show a source badge on every row.
- Never dedupe across raw/cooked/canned or across brands; do dedupe on normalised name plus preparation plus source.
- My Foods keyed by GTIN: re-scanning finds the existing one (and offers to refresh) instead of creating another. Reuse the existing duplicate-detection and merge logic for recipes where possible.
- Do not bundle USDA Branded Foods (hundreds of thousands of entries, large and low-signal); Foundation + SR Legacy + (optionally) FNDDS + CNF cover generics and keep the installer small. Branded comes from OFF online or the user's own foods.
**Detection:** A search test for ten common foods ("egg", "banana", "chicken breast", "rice", "oats", "milk") asserting the top result is the intended entry and that no more than one near-identical row per source appears.
**Phase:** P3.

### Pitfall 15: Barcode normalisation and decoding
**What goes wrong:**
- UPC-A (12 digits) is EAN-13 with a leading 0. A lookup keyed by the raw decoded string finds nothing, or creates two cache entries for one product. Leading zeros are lost if a barcode is ever stored as a number (JSON number, JS `Number`, Excel). The health export CSV opened in Excel turns `0039978003850` into `3.9978E+11`.
- Other forms: EAN-8, UPC-E (8-digit zero-suppressed, must be expanded to UPC-A first), GTIN-14 cases/cartons, ISBN/`978` (books), variable-weight in-store codes (prefix `2`, `02`, or `20-29`) such as packaged deli or meat, which are never in OFF.
- The existing `is_barcode` accepts any 8 to 14 digits with no checksum (code: `labels.rs:199-202`). A misdecoded image yields a valid-looking wrong number and a plausible wrong product.
- Decoder issues: QR and other formats decoded when only UPC/EAN is wanted; rotated and EXIF-oriented phone photos; very large photos (12 MP) blocking the UI thread; HEIC unreadable on Windows without a codec; several barcodes in one photo; photos of a screen (moire); small barcodes in a large frame.
- A path-taking Tauri command (`decode_barcode(path)`) becomes an arbitrary file-read primitive if the webview can pass any path (the capability file grants no fs access today, which is a good property to keep).
**Prevention:**
- One `Gtin` newtype in `recipe_box`: parse from digits, validate the mod-10 check digit, expand UPC-E, reject the in-store prefix range with a clear message, and canonicalise to a 14-digit zero-padded string for cache keys and storage. Always a string in Rust structs, TypeScript types, JSON and CSV (prefix `'`/use quoted text in CSV export or document it).
- Query OFF with the EAN-13 form (pad UPC-A with a leading 0); fall back to the other form if not found.
- Restrict the decoder to UPC-A, UPC-E, EAN-13, EAN-8; try the decoder at the original and a downscaled size, in grayscale, at four rotations, with the "try harder" option; apply EXIF orientation. Run on a worker thread (`spawn_blocking`) with an image-size cap. If more than one valid code is found, ask which one.
- Receive the image through the dialog or drop event in Rust, or read the bytes in the webview and pass bytes with a size cap; do not accept arbitrary path strings from JS.
- Tests: `036000291452` (a valid UPC-A example) and its EAN-13 form; a bad check digit; UPC-E expansion; the repo's existing Nutella code `3017620422003`; leading-zero round-trip through JSON and CSV.
**Detection:** Same product appears as two My Foods; a lookup succeeds for 13 digits but fails for the 12-digit form.
**Phase:** P8 (GTIN type in P2 or P3 so earlier code does not store barcodes as numbers).

### Pitfall 16: Label OCR misreads, wrong basis, and Canadian bilingual layout
**What goes wrong:** Windows OCR output feeds a text parser (code: `labels.rs:112-140`). Known classes of errors:
- OCR character confusion: `O`/`0`, `l`/`1`/`I`, `S`/`5`, `g` read as `9`, `5 g` as `59`, comma versus period decimals (French `6,5 g`).
- `% Daily Value` numbers parsed as amounts (`Fat 8 g 10 %`, `Sodium 480 mg 20 %`). Fat lines nested under Fat ("Saturated", "Trans", "Polyunsaturated") matched as the main fat. "Carbohydrate" versus "of which sugars". "Calories" has no unit; "Calories from fat" appears on old US labels.
- Basis: per serving versus per 100 g versus per package, "as sold" versus "as prepared" two-column tables; two serving measures ("1 cup (250 mL)", "125 mL (87 g)"): the parser must pick grams for `serving_g` and mL for `serving_ml`.
- kJ versus kcal: EU labels print both (kJ first); Canadian Nutrition Facts print Calories only; kJ read as kcal gives about 4.2x overstatement; kcal below kJ by a factor close to 4.184 is the sanity test.
- Bilingual Canadian labels print both languages: "Calories / Calories", "Fat / Lipides", "Protein / Proteines", "per 1 cup (250 mL) / pour 1 tasse (250 mL)", "% Daily Value / % valeur quotidienne". Matching only English labels fails on the French half or double counts when both lines match. The Windows OCR language pack for French may not be installed.
- Sodium (mg) versus salt (g, multiply by 400 to get sodium mg).
- The OCR runs a PowerShell script at a fixed temp path with `-ExecutionPolicy Bypass` (code: `labels.rs:395-410`). More use of OCR makes that CONCERNS.md issue more exposed, and it is Windows-only, so the later web/mobile builds need a different engine behind a trait.
**Prevention:**
- Treat OCR as a draft: always show the parsed values next to the photo in an editable form; saving requires a click. Never log straight from OCR.
- Validate: macros sum, kcal vs 4P+4C+9F, kJ/kcal ratio about 4.184, values within sane ranges for the serving size, `sodium_mg` less than serving mass.
- Parse by anchored line patterns, accept English and French labels, ignore text immediately followed by `%` as a DV, and use the first number after the nutrient keyword that has a unit.
- Add a fixtures folder of real Canadian and US label OCR transcripts (text only, no photos with personal content) with expected output. Include a bilingual label, a dual-column "as prepared" label, and a decimal-comma label.
- Hide the PowerShell path behind an `Ocr` trait in core logic and fix the temp-file/exec-policy issues in P1.
**Detection:** A label with "Fat 8 g 10 %" returning 10 g fat; kJ value in the kcal field.
**Phase:** P8 (OCR hardening items, the temp file fix, in P1).

### Pitfall 17: Safety and eating-disorder-sensitive design
**What goes wrong:** Calorie trackers can worsen disordered eating in vulnerable users. A 2021 study of 1,357 adults found previous calorie-app users reported more disordered eating (more so for weight/shape motives), and a 2017 clinic study found about 75 percent of patients with an eating disorder had used MyFitnessPal and about 73 percent of those felt it contributed. These are small and not causal, but the design lessons are widely accepted (docs: see Sources). A JMIR review found about a fifth of apps allowed underweight goal setting. Common mistakes:
- No minimum target, or targets that silently fall below it after a weight change.
- Red numbers, "over!", streaks, badges, "net calories" celebration, exercise "earn more food" framing.
- Allowing loss goals at low BMI, or rates above guidance.
- Gating nothing for minors, pregnancy or breastfeeding.
- Making the weight screen impossible to hide, forcing daily weigh-ins.
- A one-off disclaimer wall that no one reads, or the opposite: nagging banners.
**Prevention:**
- Hard rules in code (Pitfall 9): floors, rate cap, BMI guard, age minimum, plus a visible explanation when a request is clamped.
- Neutral colours for over and under target; no streak or badge mechanics; do not frame exercise as currency; no "you can eat N more" after workouts by default (show the number in the budget but not as a prompt).
- Settings to hide weight, body-fat, and calories (a "macros only" view); allow tracking without a weight goal ("maintain" is the default goal).
- Short, non-alarming copy at goal setup and when a clamp happens: "this app won't set a target below X; if you are worried about your eating, talk to a doctor or a dietitian," with a link to a support resource for the user's country. Verify the resource name and URL at release time (US: NEDA; Canada: NEDIC) rather than hard-coding phone numbers now.
- The app currently serves one known user, but build the guardrails now: they will be needed for the web/mobile releases and are cheap in a Rust core function.
- Avoid medical claims in UI copy ("recommended", "safe") unless backed. "Estimated" and "starting point" are honest.
**Detection:** Review checklist in P9: try goals at extremes, check that no red/green moralising remains, check that every clamp path shows its explanation.
**Phase:** P5 (rules), P9 (copy and review).

### Pitfall 18: Macro goals as percent versus grams
**What goes wrong:**
- Percent goals of calories (4/4/9, alcohol 7) drift when the calorie target changes with weight or exercise, so protein in grams silently shrinks; high-protein users usually think in g/kg or grams.
- Percentages that do not sum to 100, or sum to 100 only before rounding.
- Computing "percent of calories" from the logged kcal (which includes fibre, alcohol and label rounding) versus from macros (`4P+4C+9F`): the two differ and the UI shows numbers that appear to disagree.
- Fibre and net carbs: whether `carbs` includes fibre must be defined once. The USDA "carbohydrate, by difference" includes fibre; labels differ by country.
- Presets (high protein, low carb) producing fat negative or carbs below zero at low calories.
- Exercise calories: should macro grams scale with the exercise budget? Decide.
**Prevention:**
- I decided: each macro goal has a mode (grams, percent of calories, or grams per kg body weight for protein) and the target in grams is resolved for each day and stored with that day's target record. Percent goals resolve against the base calorie target (without exercise calories), and the UI shows the resolved grams beside the percent.
- Validate presets at the entered calorie target: reject or rebalance when the resolved grams are negative or below a floor (for example fat at least 20 percent of kcal or at least about 0.5 g/kg, protein at least a stated minimum).
- Define carbs as total carbohydrate and show fibre separately. State the energy conversion factors in one place in code.
- Show remaining macros in grams, with the percent as secondary information.
**Detection:** A test where changing weight changes the day's protein grams without the user touching macro settings; percent displays summing to 99 or 101.
**Phase:** P5.

### Pitfall 19: USDA and CNF nutrient mapping errors in the build pipeline
**What goes wrong:** (knowledge, MEDIUM; verify against the current data dictionary)
- USDA FoodData Central energy: SR Legacy uses nutrient id 1008 (kcal), but Foundation Foods usually report energy as Atwater General (2047) or Atwater Specific (2048) instead, so an importer that reads only 1008 produces zero calories for Foundation foods.
- Fibre, sugars and fat have several ids (for example, total sugars versus NLEA sugars; total lipid versus NLEA fat). Picking the wrong one or two silently changes values.
- CNF uses its own nutrient codes (energy kcal and kJ are separate rows; protein, fat, carbohydrate, fibre, sugars, sodium each have a code) and a separate conversion-factor table for household measures; refuse (edible portion) percentages exist in both datasets.
- Food portion rows (`food_portion`) give gram weights for household measures; Branded Foods have only `household_serving_fulltext` and `serving_size`.
- Values are per 100 g of edible portion; per-100 g for liquids may be per 100 mL in some labels.
- Today's data is a 1.3 MB TSV embedded with `include_str!` and parsed into a token index on the UI thread at first use (code: `nutrition.rs:83-100`), with `per100` as seven floats. A larger database in the same form slows startup and bloats the exe.
**Prevention:**
- Put the nutrient-id map in one place in `app/tools/build_foods.py`, with a test comparing about 25 spot-check foods to known label values (egg, banana, rice cooked, rice raw, olive oil, chicken breast raw/cooked, oats, whole milk, cheddar, lentils, tofu) for kcal and macros.
- Add a build-time check: kcal within about 15 percent of 4P+4C+9F for each row; flag and list the rows that fail instead of silently accepting.
- Emit a compact data file (SQLite with FTS, or a sorted binary with an offline-built index) loaded with a file read, not `include_str!`, and build the search index in a background thread at startup. Do not ship Branded Foods.
- Record dataset versions and licence text (USDA public domain; CNF Open Government Licence - Canada) in an About/Data sources screen.
**Detection:** The build tool prints rows with zero energy; the spot-check test fails.
**Phase:** P3.

### Pitfall 20: Slow, high-friction logging
**What goes wrong:** Trackers die from friction, not features. Missing recents/frequent, "copy yesterday", remembering the last-used unit and amount per food, or search latency above about 100 ms (a full scan of 10k foods per keystroke on the UI thread) make daily use painful. The user weighs gram-measured bowls, seitan and protein powder, so gram entry must be the fast path.
**Prevention:**
- Search in a backend command on a worker thread with debounced input; target under 50 ms for generic foods. Rank by recents/frequency, then by exact token match, then by source priority.
- Default the amount field to the last-used amount and unit for that food, and to grams for foods without a household measure.
- Provide quick add (kcal and macros only) as an escape hatch so the diary never blocks.
- Keyboard-first entry in the Svelte UI (Enter to add, arrow keys for results).
- Show instant recalculation client-side from the selected food's per-gram values; the final snapshot is calculated by Rust on save, and tests assert both agree.
**Detection:** Time-to-log for a typical meal in manual testing; measured keystroke-to-results latency.
**Phase:** P3, P4.

---

## Minor Pitfalls

### Pitfall 21: Floating-point and rounding in totals
**What goes wrong:** `f32` sums over many entries drift and "sum of rounded" differs from "rounded sum" by a few kcal; a day of 12 entries shows 1,997 while the macro line implies 2,000.
**Prevention:** Use `f64` for tracker maths, compute totals from stored per-entry values at read time (never store derived daily totals as the source of truth), round only for display (kcal to the nearest integer, grams to 0.1), and test totals with awkward values.

### Pitfall 22: Meal categories as free strings
**What goes wrong:** Breakfast/Lunch/Dinner/Snacks stored as display strings breaks on rename or translation, and "Snacks" becomes a typo family.
**Prevention:** Store a stable enum or id per meal slot; labels come from the UI. Leave room for custom meal names later.

### Pitfall 23: Undo and edit semantics on diary entries
**What goes wrong:** The existing `mutate_keeping_undo` was built for recipe-level undo. Diary edits are small and frequent; undoing can resurrect a stale snapshot of the whole library, undoing other changes.
**Prevention:** Diary mutations use entry-level undo (restore the previous entry from memory), not whole-library rollback. Keep the library snapshot path for restore only.

### Pitfall 24: Unit changes after data exists
**What goes wrong:** A user switches kg to lb (or cm to in, kJ to kcal) and all stored values are reinterpreted, or the target rate keeps its old number.
**Prevention:** Canonical units on disk (kg, cm, kcal, g, mL), unit preference as a display setting only, conversion in one module with property tests for round-trips.

### Pitfall 25: Test and demo data that looks real
**What goes wrong:** Screenshots, fixtures and sample libraries committed with real weights or foods; sample data seeded into a real library.
**Prevention:** Obvious fake values in fixtures, the sample library excludes tracker data (Pitfall 1), and a repo hygiene pass before any share.

### Pitfall 26: Calories-in versus label rounding disagreements
**What goes wrong:** Labels round kcal to the nearest 5 or 10 and macros to 0.5 g, so a food's printed kcal is not equal to 4P+4C+9F. A strict equality check rejects valid foods.
**Prevention:** Use tolerance-based sanity checks (about 15 to 25 percent, with a lower bound for very low-calorie foods) and warn rather than block.

---

## Phase-Specific Warnings

| Phase Topic | Likely Pitfall | Mitigation |
|-------------|---------------|------------|
| P1 egui removal | Orphaned logic, stale shortcuts, double-writer window (2) | Ordered deletion, grep to zero `cfg(feature = "egui")`, keep data folder name |
| P1 damaged library | Four-state load missed, `.bak` poisoned, TooNew erased by old build (1) | Enum result, validate before rotate, `schema_version`, quarantine copy, block saves |
| P1 curl | Fix in callers, redirects, `.curlrc`, no caps (3) | Single validated entry, `-q --proto --proto-redir -- url`, tests for `file://` and `-` |
| P2 storage layout | Whole-library rewrites with diary; health data in cloud sync (10, 11) | Per-month diary files, `uid`s, `schema_version`, per-file snapshot policy, sync toggle |
| P2 dates | UTC day, midnight rollover, DST (4) | Calendar-date strings, local-date inputs, tests across midnight |
| P2 model | Missing nutrient equals zero (5), immutable entry shape (6) | `Option` nutrients, snapshot entries, reference by uid |
| P3 food DB | Nutrient id mapping, duplicates, bloated bundle, slow startup (14, 19, 20) | Spot-check tests, source priority, no Branded bundle, background index |
| P3 portions | Volume to grams guessed (7) | Only offer units with portion data; estimated badge; one cup definition |
| P4 diary | Recipe edits change history; servings parse (6) | Snapshot entries, validated serving count |
| P5 targets | Unsafe floors, rate units, jumpy targets, history rewritten (9, 17, 18) | Core-side clamps with explanations, dated target records, trend weight input |
| P6 exercise | Double counting, gross MET (8) | Activity level excludes exercise, `(MET-1)`, stored kcal per entry |
| P7 trends | Noise treated as signal, outliers, unit rounding (12, 24) | EWMA over dates, input validation, canonical kg |
| P8 barcode | UPC-A/EAN-13, zeros lost, no checksum, path-taking command (15) | `Gtin` newtype as string, mod-10 check, bytes not paths |
| P8 OFF | Bad data, rate limits, licence (13) | Validation pass, permanent cache, rate limiter, attribution |
| P8 OCR | DV parsed as amount, kJ vs kcal, bilingual, temp-file exec (16) | Draft-then-confirm form, sanity checks, label fixtures, per-run temp name |
| P9 review | Plaintext health data, copy tone, repo hygiene (10, 17, 25) | Privacy checklist, `.gitignore`, review of exports and logs, safety-copy review |

## Items that need deeper phase research

- P3: current FDC data dictionary nutrient ids and portion tables, CNF conversion-factor table layout, and a size/time benchmark of SQLite+FTS versus an index built into a binary file.
- P8: current OFF rate limits (sources conflict), the OFF barcode-normalisation reference, and Rust barcode crates (candidate `rxing`) on real phone photos.
- P5: exact floor and rate-cap numbers and the support-resource names for the user's country.
- P6: which Compendium edition to use and licence for embedding MET values.

## Sources

- Open Food Facts API introduction (rate limits, User-Agent, licences, no accuracy assurance): https://openfoodfacts.github.io/openfoodfacts-server/api/ (docs, fetched this session; HIGH for statements quoted, but the rate-limit figures conflict with a search snippet quoting 100 requests/min for product reads, so MEDIUM until rechecked)
- Open Food Facts API cheat sheet (field names, nutrition_data_per, energy units): https://openfoodfacts.github.io/openfoodfacts-server/api/ref-cheatsheet/ (docs, MEDIUM)
- Open Food Facts barcode-normalisation reference: page URL guessed returned 404; barcode points above are from general GS1 knowledge (MEDIUM, verify in P8)
- USDA FoodData Central data dictionary and Global Branded Food Products documentation: https://fdc.nal.usda.gov/portal-data/external/dataDictionary and https://fdc.nal.usda.gov/GBFPD_Documentation (search results only, not opened; serving and portion field names MEDIUM; Atwater nutrient ids from knowledge, MEDIUM)
- Calorie tracking and eating-disorder research: https://pmc.ncbi.nlm.nih.gov/articles/PMC5700836 and https://recatalyst.org/3499/showcase/the-mental-health-impact-of-myfitnesspal/ and https://psychiatry.duke.edu/blog/trouble-tracking (search snippets only, LOW-MEDIUM; findings are small studies, not causal)
- Repo evidence: `.planning/PROJECT.md`, `.planning/codebase/CONCERNS.md`, `app/src/labels.rs`, `app/src/model.rs` (`today()`, `Nutrition`, `MyFood`), `app/src/nutrition.rs` (food table parse)
- Mifflin-St Jeor formula, 7700 kcal/kg, MET net-versus-gross, GTIN structure, mod-10 check digit, 1200/1500 kcal floors: established domain knowledge (HIGH for formulas and GTIN, MEDIUM for floor conventions)
