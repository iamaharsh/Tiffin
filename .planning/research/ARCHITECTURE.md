# Architecture Patterns

**Domain:** Local-first recipe manager gaining a nutrition / health tracker (Rust crate + Tauri 2 + Svelte 5), while its legacy egui front end is removed
**Researched:** 2026-11-13
**Overall confidence:** HIGH on the codebase facts and the removal order (read directly from source); MEDIUM on size estimates (arithmetic, not measured); MEDIUM on the future web/mobile sync shape (designed for, not built).

I decided: the diary and biometrics go in **separate month-sharded JSON files next to `library.json`, not inside `Library` and not in SQLite**. The big food database stays a **read-only bundled asset inside the crate**, and the Open Food Facts cache is a **disposable file outside backup and sync**. Reasons and the evidence behind each are below.

## Recommended Architecture

```
Svelte 5 UI (desktop/src/)                 shows what Rust returns, formats nothing nutritional
  DiaryPage  FoodSearchDialog  ExercisePage  BodyPage  GoalsPage  TrendsPage
        |  api.ts (typed invoke wrappers, hand-mirrored types)
        v
Tauri command layer (desktop/src-tauri/src/)
  state.rs      AppState { lib, journal, store, undo }, mutate(), mutate_journal(), startup status
  diary.rs  foods.rs  exercise.rs  body.rs  goals.rs  trends.rs     (new, one file per area)
  grocery.rs pantry.rs meals.rs menus.rs importing.rs settings.rs   (existing)
        |  plain function calls, no UI types cross this line
        v
Crate `recipe_box` (app/src/, library only after egui removal)
  Existing:  model  storage  nutrition  importer  labels(OCR+OFF)  health(export)  inbox  ...
  New  foods/    db (bundled, read-only)   search   portions   off (online + cache)   barcode
  New  tracker/  journal (month files)  diary  exercise  body  goals  trends
        |
        v
Disk under %APPDATA%\RecipeBox\
  library.json (+.bak)            recipes, pantry, groceries, meals, My Foods, settings   [unchanged]
  history\snapshot-*.json         library snapshots, every >=600 s                         [unchanged]
  journal\profile.json (+.bak)    profile + effective-dated targets
  journal\2026-11.json (+.bak)    one file per month: diary entries, exercise, body measurements
  journal\history\                its own, slower snapshot cadence (see below)
  cache\off-products.json         Open Food Facts cache, disposable
  photos\                         [unchanged]
In the binary:  foods.tsv (compressed once it outgrows ~5 MB), read-only, never written
```

Dependency direction is one way: `tracker` -> `foods` -> `model::Nutrition`. `nutrition.rs` (recipe estimation) -> `foods`. Nothing in `tracker` or `foods` imports `Library`; the Tauri layer passes in the pieces they need (My Foods slice, a recipe's per-serving nutrition). That keeps the journal independent of `library.json` and keeps both crates' logic usable from a future web or mobile shell.

### Where the diary and biometrics live

| Option | Verdict | Why |
|--------|---------|-----|
| Inside `Library` (one JSON) | **No** | See "What breaks if the diary joins `Library`" below. |
| Month-sharded JSON files in `journal\` | **Yes** | Bounded write size, isolated blast radius, reuses `write_atomic` and serde, one file per month maps 1:1 to a future sync unit, no new dependency. |
| SQLite (`rusqlite`) | **Not now** | Better ad-hoc queries, but: a C dependency to build on Windows, WAL/journal side-files and cloud-sync folders (OneDrive/Dropbox) corrupt live SQLite files, the one-file `.recipebox` backup and the snapshot code would both need a second code path (`VACUUM INTO` / row export), merge-by-entry for sync becomes custom SQL, and the user cannot open it to look. Trends over years are a few thousand rows; in-memory aggregation is instant. |

Revisit SQLite only if a measured trigger fires: trends over the full history take more than about 100 ms, or the mobile milestone needs indexed queries. Keep all journal access behind one `Journal` struct (`load_month`, `save_month`, `range`) so a swap stays local.

**What breaks if the diary joins `Library`** (numbers are estimates: about 10 entries per day at about 200 B compact JSON, so about 2 KB/day, about 0.7 MB per year compact and 2 to 3 times that pretty-printed):

1. `Store::save` writes with `to_string_pretty` and copies the old file to `.bak` on every change. The real library today is 46 KB. After 3 years of diary it is a few MB rewritten on every food tap.
2. `snapshot()` clones and serialises the whole library every 600 s of activity and keeps `snapshots_to_keep` (default 50). That multiplies the diary by 50 in `history\`: tens to hundreds of MB over a few years, for data that changes every day.
3. `mutate_keeping_undo` re-reads and re-parses `library.json` before every command (`desktop/src-tauri/src/lib.rs:336`). A grocery tick would parse years of diary.
4. One damaged byte in the file takes recipes and diary down together. The diary is the more valuable, higher-churn data and should not share fate with the recipe file.
5. An old binary (a stale `app\target\...\recipe_box.exe`) loads `Library` with serde, ignores unknown fields, and writes the file back **without them**. New fields inside `library.json` can be silently stripped by any older build. A separate file cannot be.
6. Sync: `merge_libraries` merges whole lists with `merge_by` and no tombstones (CONCERNS.md documents the resurrection bug). Diary entries would inherit it.

**Journal file shape (decisions, not full schemas):**

- `JournalMonth { format, month: "2026-11", entries, exercise, body }`. Every record has `uid` (random 128-bit id, not the `{secs}-{id}-{len}` scheme of `Library::new_uid`, which can collide across devices), `modified: u64`, and `deleted_at: Option<u64>` (soft delete, pruned after about 180 days). These three fields cost nothing now and are a migration later.
- Dates are `day: i32` (days since 1970-01-01, the crate's existing convention) holding the **local calendar date the user logged against**, plus `logged_at` for ordering only.
- **Frozen nutrition.** A diary entry stores the food name, the portion (grams plus how the user entered it: 1.5 cup, 2 servings), and a snapshot of the nutrition basis (per 100 g, or per serving when no gram weight is known). Day totals are computed from that on read; totals themselves are not stored. Editing the amount recalculates exactly; changing My Foods, the bundled DB, the OFF cache, or a recipe later never rewrites history.
- Source reference is an enum, `Bundled(id)` / `MyFood(uid)` / `Off(barcode)` / `Recipe(uid)` / `Custom`. Reference recipes by `uid`, **never by numeric `id`**: `Meal.recipe_id` is the documented cross-device mislink bug.
- `journal\profile.json`: height, birth date, sex, activity level, unit preferences, and `targets: Vec<TargetSet { effective_from_day, kcal, macro mode (grams or percent), preset, goal_rate }>`. A past day is judged against the target that was in force then. The calculator (Mifflin-St Jeor x activity, adjusted for goal rate) proposes numbers; the saved numbers are the data. Do not recompute history from today's weight.
- `format` is checked on load. A file with a **newer** format than this build understands is opened read-only and reported, never rewritten. That protects the diary when versions drift between desktop, web and mobile.

**Snapshots, backup, restore, rollback for the journal:**

| Operation | Behaviour | Reason |
|-----------|-----------|--------|
| Every save | Atomic write of that month file only, with `fsync` before rename, `.bak` kept | One tap rewrites about 50 KB, not the library |
| Snapshot | Copy a month file into `journal\history\` before its first write in each 6 h window and before updates, restores, migrations. Keep the last about 28 per month | The 600 s library cadence would create about 144 copies a day |
| One-file backup (`.recipebox`) | Extend `BackupFile` with `#[serde(default)] journal: BTreeMap<String, JournalMonth>` and `profile` | Old backups still read (empty journal) and "one file restores everything" stays true |
| Restore backup | Offer "recipes only" or "everything". A backup with no journal section **never touches the diary**. Restoring a diary takes a full pre-restore copy of `journal\` first | Separate files make this choice possible |
| Version History rollback | Rolls back **`library.json` only** | Rolling back a recipe edit must not erase today's food log |
| Folder sync (`sync_folder`) | Unchanged this milestone: library only. Surface "diary stays on this PC" in the sync settings so nobody assumes otherwise | Matches the PROJECT.md deferral. Future: each month file is the sync unit, merged by `uid` and `modified` with `deleted_at` as tombstone |

Because writers are one process, `mutate_journal` does **not** reload from disk on every command (see the removal section: the reload exists only for the classic window). The in-memory `Journal` is authoritative; months are loaded lazily and cached.

### Where the food databases live

| Source | Home | Written by | In backup / sync |
|--------|------|-----------|------------------|
| Bundled generic foods (USDA Foundation + SR Legacy, Canadian Nutrient File, optionally FNDDS) | `app/data/` compiled into the crate, loaded once into memory (existing `OnceLock`) | The build script `app/tools/build_foods.py` only | No (it ships with the app) |
| My Foods (user's branded and label foods) | `Library.my_foods` (unchanged) | The user | Yes, library backup and sync |
| Open Food Facts results | `cache\off-products.json`, capped (for example 5,000, least recently used evicted) | The app after a barcode or online search | **No**, it is re-fetchable |
| What the user actually ate | Frozen into diary entries | The journal | Yes, via the journal |

Decisions:

- **Read-only asset, separate from user data, stays inside the crate** (`include_bytes!` of a gzip or zstd blob once it is large). It then works on desktop, web (wasm) and mobile with no file path, and is replaced wholesale by an app update. The current 12.7k-food, 1.3 MB TSV is parsed in tens of milliseconds on first use. Even 30k generic foods is small. The only thing that cannot be bundled is branded data (millions of rows), which is exactly what Open Food Facts is for.
- **No SQLite for the food DB.** Typeahead is a scan with word-prefix scoring over about 30k names, which is single-digit milliseconds. The existing `by_token` exact-token index serves ingredient matching; add prefix scoring for diary search rather than a second engine.
- **Move `DbFood`, `db()` and the loader out of `nutrition.rs` into `foods/db.rs`.** `nutrition.rs` is 1,133 lines of recipe matching; the diary needs the same data without importing recipe code. Do this extraction with the existing nutrition tests as the safety net, before adding anything.
- **Decide the nutrient columns before building the bigger DB.** `Nutrition` and `foods.tsv` carry 7 values (kcal, protein, fat, carbs, fiber, sugar, sodium). Diary entries freeze whatever columns existed at log time, so micronutrients added later are missing from every earlier entry forever. PROJECT.md only requires calories and macros, so 7 is enough; if Cronometer-style micronutrients are wanted at all, widen `Nutrition` (serde defaults) and the TSV in the same phase that rebuilds the DB, not after.
- **Open Food Facts facts that shape the design** (from the official API docs, checked 2026-11-13): product read is 15 requests per minute per IP, search is 10 per minute, requests from end users count per user, abuse can get an IP banned, and the docs explicitly say not to use search for search-as-you-type. So: bundled and My Foods search is instant and offline; OFF is reached only by an explicit "search online" press or a barcode, with a custom User-Agent in the form `AppName/Version (contact)`, a timeout, and a graceful offline message. Barcode results go to the cache first, so a repeat scan costs no request.
- **OFF code lives in `foods/off.rs`, not `labels.rs`.** Today `labels::open_food_facts` returns a `LabelGuess` (per serving) and `labels.rs` also holds the Windows-only OCR. The diary needs per-100 g plus serving size. Split the network part out and return an `OffProduct`; keep `labels.rs` for OCR and label parsing. Windows-only OCR stays behind `cfg(windows)` with a "not available" result elsewhere.
- **No new global state.** `nutrition::set_my_foods` and `ingredients::init_decimal_separator` are already process-wide. `foods::search` takes `&[MyFood]` and `&OffCache` as arguments so a web or mobile shell does not inherit another global.

## Component Boundaries

### Crate `recipe_box` (all rules live here)

| Component | Responsibility | Communicates With |
|-----------|---------------|-------------------|
| `model.rs` (existing) | `Library`, `Nutrition`, `MyFood`, `MealType` (reuse for the four diary slots), date helpers | everything |
| `storage.rs` (existing) | Library load, save, snapshot, backup, sync. Gains a shared `read_json_with_backup` returning `Missing / Loaded / Damaged`, and `write_atomic` with `fsync`, both made `pub(crate)` | `tracker::journal` reuses both |
| `foods/db.rs` (new, extracted) | Bundled DB loader and record type | `foods::search`, `nutrition` |
| `foods/search.rs` (new) | Rank bundled + My Foods (+ cached OFF) hits for a query; pure | `foods::db`, `foods::off` cache |
| `foods/portions.rs` (new) | grams / oz / cup / tbsp / servings to grams, using the DB's own `density` and `counts` | `foods::db`, `ingredients` |
| `foods/off.rs` (new) | Open Food Facts lookup by barcode and by text, cache read/write, rate-limit guard | `ureq`, cache file |
| `foods/barcode.rs` (new) | Decode EAN/UPC from image bytes, returns candidate digits; pure, no I/O | `image` |
| `tracker/journal.rs` (new) | Month files and `profile.json`: lazy load, save, snapshot, quarantine of damaged files, format guard | `storage` helpers |
| `tracker/diary.rs` (new) | Entry types, add/edit/remove/copy-day, per-slot and per-day totals, "calories left" | `foods::portions`, `model` |
| `tracker/exercise.rs` (new) | MET table, energy burned from weight and duration | `tracker::body` (latest weight) |
| `tracker/body.rs` (new) | Weight, body-fat, measurements; smoothed trend (exponential moving average) | none |
| `tracker/goals.rs` (new) | Mifflin-St Jeor, activity factor, goal-rate adjustment, macro presets, grams vs percent, effective-dated targets | `tracker::body` |
| `tracker/trends.rs` (new) | Range queries: daily totals vs target, weekly averages, macro split, weight series | `diary`, `body`, `goals` |
| `health.rs` (existing) | Per-recipe export files for Cronometer/MyFitnessPal. Keep as is; name `tracker` deliberately avoids clashing with it | `diary` may reuse `per_serving` |
| `inbox.rs`, `importer.rs`, `rules.rs`, `groceries.rs`, `cooking.rs`, `ingredients.rs` (existing) | Unchanged | |

### Tauri layer (`desktop/src-tauri/src/`)

| Component | Responsibility | Communicates With |
|-----------|---------------|-------------------|
| `state.rs` (new, moved out of `lib.rs`) | `AppState { lib, journal, store, undo }`, `mutate`, `mutate_keeping_undo`, new `mutate_journal`, load outcome and startup problem | every command file |
| `diary.rs` | Day view, add/edit/delete/move entry, copy yesterday, log a recipe serving or My Food | `state`, `tracker::diary`, `foods` |
| `foods.rs` | Food search, online search, barcode from image, label photo to custom food, save OFF product to My Foods | `foods::*`, `labels` |
| `exercise.rs`, `body.rs`, `goals.rs` | Thin commands over the matching `tracker::` module | `state` |
| `trends.rs` | Read-only range queries; no writes | `state` |
| `lib.rs` | `run()` and the handler list only. Do not add feature code here | all |

A command that logs a recipe serving reads the recipe from `lib`, builds a per-serving `Nutrition`, then writes to `journal`, all under one lock and **without** saving `library.json`. Never hold the `AppState` lock across a network call; clone what you need, `spawn_blocking`, then re-lock (the pattern `take_inbox` and `sync_now` already use).

### Web layer

`DiaryPage`, `FoodSearchDialog`, `ExercisePage`, `BodyPage`, `GoalsPage`, `TrendsPage` plus a sidebar entry. Types are mirrored by hand in `api.ts`, as today. Rust returns display-ready strings and numbers (`DayView` with totals, remaining calories, per-slot subtotals, target at that date). The UI does no nutrition math. Charts are drawn from the arrays Rust returns.

## Data Flow

**Log a food (offline path):** query typed -> `foods.rs::search_foods` (no network) -> `foods::search` over bundled + My Foods + cached OFF -> user picks a food and types an amount in any unit -> `foods::portions` converts to grams -> command builds a `DiaryEntry` with frozen nutrition -> `mutate_journal` loads the month if needed, appends, writes that month file atomically -> command returns the refreshed `DayView` computed in Rust -> UI replaces its day state. `library.json` is not touched, no library snapshot is taken.

**Barcode from an image:** drop or pick image -> `foods.rs::scan_barcode` (blocking task) -> `foods::barcode::decode` -> digits -> `foods::off::lookup` checks the cache, then the network on a miss, then stores the result -> returns a product with per-100 g and serving size -> same log dialog as above. If decode fails or OFF has no product: offer the nutrition-label photo path (`labels::from_photo`), which creates a My Food and logs it. Every online step fails soft with a message and a manual fallback.

**Day summary and goals:** `DayView = entries(day) + exercise(day) + target_for(day)`; budget = target kcal + exercise kcal - eaten kcal. All in `tracker`, nothing in TypeScript.

**Trends:** `trends.rs` asks `Journal::range(from, to)` which loads only the months in range, then `tracker::trends` aggregates (daily totals, 7-day averages, weight with smoothed line). Years of history are a few thousand records, so no precomputed cache is needed.

**Backup / restore:** `backup_now` clones `lib` and the loaded journal months into one `BackupFile`. `restore_backup` shows what the file contains, takes pre-restore copies, then replaces only the chosen parts.

**Today's date:** `model::today()` is `now_secs() / 86400`, which is the **UTC** day. For a diary that rolls "today" over at 7 pm Eastern, or 4 pm Pacific. Decision: the shell supplies the local calendar day (`day: i32` argument from the web layer's local date) to every diary, exercise and body command. The crate never decides "today" for tracker data. This also needs no timezone crate and behaves identically on web and mobile. The existing meal-plan `Overview.today` and `grocery.rs` calls have the same UTC bug; fix them the same way when touched.

## Removing the egui app: safe order

Facts verified in source:

- Nothing outside `app/src/ui/` and `main.rs` imports `ui` or `eframe`. `rfd` and `eframe` are only used there. Removal does not need any logic extraction; the earlier port already moved shared helpers into `model`, `ingredients`, `groceries`, `importer`, `nutrition`.
- The `--import` path the Claude/inbox flow uses is **already implemented in the Tauri `run()`** (`desktop/src-tauri/src/lib.rs`), before the Tauri builder starts, so it does not open a window. `--data-dir` and "open with one file" are also already there.
- `instance::is_running()` has 5 callers, all in `desktop/src-tauri/src/`: `lib.rs:235` (`Overview.classic_open`), `lib.rs:333` (`mutate_keeping_undo`), `lib.rs:553` (`load_state`), `settings.rs:128` (`auto_sync`), `importing.rs:278` (`take_inbox`). Front-end users: `classic_open` in `api.ts:5` and the banner in `Sidebar.svelte:132`.
- `inbox::claude_instructions()` writes `std::env::current_exe()` into the instructions text, and the user's synced Claude skill `recipe-box/SKILL.md` hardcodes `...\app\target\debug\recipe_box.exe --import`. The same skill already says to prefer a `.url` file in the inbox folder.
- `shortcut.rs` is used only by `main.rs` (egui icon and `--create-shortcut`). `%APPDATA%\RecipeBox\Recipe Box.lnk` and `recipe-box.ico` were made by it and will point at a binary that no longer exists.
- Two tests live in `app/src/ui/groceries.rs` (`recipe_names_for_filter`, `which_items_go`) and test helpers defined inside `ui/`; they vanish with the folder.

Order (each step leaves both crates building and `cargo test` green; do the first two steps before any deletion):

1. **Safety net.** Copy `%APPDATA%\RecipeBox\` and run Back Up Now; record the green `cargo test` baseline for `app/` and `desktop/src-tauri/`. Check the two `ui/groceries.rs` tests: if the logic they cover is not already covered in `groceries.rs`, move the tests there first.
2. **Fix `Store::load` first** (it touches the same lines as the removal: `load_state` and `mutate_keeping_undo`). Return `Loaded(lib)`, `Missing`, or `Damaged { path, reason }`. On `Damaged`: copy the file to `library.damaged-<timestamp>.json`, never save over it, put `AppState` in a locked state (repurpose the existing `Store.read_only` flag rather than deleting it), and expose a startup message to the UI. A `.bak` fallback is also reported to the user ("last change may be missing"). `mutate` on a locked store returns an error instead of writing. Only `Missing` creates sample data. The same read helper is then reused by the journal.
3. **Harden URLs at the shared functions** (`importer::fetch_direct`, `fetch_bytes`, `fetch_with_system_curl`): one `validate_http_url` that accepts only `http` and `https`, called inside each fetch function, `--proto =http,https` and `--` before the URL in both curl invocations. Independent of everything else; do it in the same phase because it is small.
4. **Retarget the Claude flow before deleting the binary.** Change `claude_instructions()` so the file-drop instructions come first and any `--import` line uses the desktop executable. Update the synced skill to drop the `app\target\debug\recipe_box.exe` line (or point it at the desktop exe). Treat the inbox folder file formats as a frozen external API. Note the stale `app\target\debug\recipe_box.exe` keeps working after source deletion until `cargo clean`, which hides a broken path; test the Claude flow after cleaning.
5. **Remove `is_running()` use in `desktop/src-tauri`.** Delete `CLASSIC_OPEN`, `Overview.classic_open`, the Sidebar banner, the `is_running()` guards in `mutate_keeping_undo`, `load_state`, `auto_sync`, `take_inbox`. In `mutate`, drop the reload-from-disk (single process owns the file; `tauri_plugin_single_instance` enforces it); if wanted, keep a cheap check that reloads only when the file's modified time or length changed. Pick up the inbox and auto-sync unconditionally now.
6. **Delete the code.** `app/src/ui/`, `app/src/main.rs`, `app/src/instance.rs`, `app/src/shortcut.rs`; from `app/Cargo.toml` remove `[[bin]]`, the `egui` feature, `eframe`, `rfd`; in `desktop/src-tauri/Cargo.toml` drop `default-features = false`; in `lib.rs` remove the duplicated-module shortcut comment. The desktop dev profile no longer pays for egui in the shared `app/` build. Drop `app/shots` screenshot plumbing but keep `app/shots/demo-data` (used with `--data-dir`).
7. **Housekeeping.** Remove leftover `instance-<user>.txt` at startup, and tell the user the old desktop shortcut (`Recipe Box.lnk`) is obsolete; the Tauri installer creates its own. `--self-test` as a CLI exit code is gone: `cargo test` already runs `selftest::run_all` (`all_self_tests_pass`) and Settings > About still runs it in the app.
8. **Update the documentation** (`.planning/codebase/ARCHITECTURE.md` and `STRUCTURE.md` describe two shells and the "add the module to both lib.rs and main.rs" rule) so planners stop following the old rule.

Do not run the tracker work before steps 2, 5, 6. Reasons: the new journal store needs the `Damaged` result type from day one; new modules would otherwise have to be declared in two places; and the instance guard would sit in every new `mutate_journal`.

## Patterns to Follow

### Pattern 1: Frozen snapshot, live reference
**What:** A diary entry keeps the nutrition it was logged with plus a reference to its source.
**When:** Always for diary, exercise and body records.
**Example:**
```rust
pub enum FoodRef { Bundled(String), MyFood(String), Off(String), Recipe(String), Custom }
pub struct DiaryEntry {
    pub uid: String, pub day: i32, pub slot: MealType,
    pub modified: u64, pub deleted_at: Option<u64>,
    pub name: String, pub source: FoodRef,
    pub grams: Option<f32>, pub entered: (f32, String),   // 1.5, "cup"
    pub basis: Nutrition, pub per_100g: bool,              // frozen at log time
}
```

### Pattern 2: Load outcome, never `Option`
**What:** Every persistent read returns `Missing`, `Loaded(T)` or `Damaged{..}`; only `Missing` may create defaults.
**When:** `Store::load`, every journal month, `profile.json`.

### Pattern 3: Command shape for new writes
**What:** `mutate_journal(&state, |st| { ...; Ok(day_view) })` saves only the touched month file and returns the fresh view.
**When:** Every tracker write. Library writes keep using `mutate`.

### Pattern 4: Pure functions with data passed in
**What:** `tracker::trends::daily_totals(&[DiaryEntry], range)`, `goals::calorie_target(&Profile, weight_kg)`.
**When:** All tracker maths, so it is unit-testable like `nutrition.rs` and reusable on web and mobile.

## Anti-Patterns to Avoid

### Anti-Pattern 1: Putting the diary in `Library`
**What:** Adding `diary: Vec<...>` and `body: Vec<...>` to `Library` because "it already has backup and snapshots".
**Why bad:** See the six failures above; the main ones are snapshot multiplication, whole-file rewrite per tap, shared fate with recipes, and silent stripping by older builds.
**Instead:** Month-sharded journal files, extending `BackupFile` explicitly.

### Anti-Pattern 2: Storing totals or live references only
**What:** Entry holds only a food id and grams, totals computed from the current DB.
**Why bad:** A database rebuild, an OFF correction, or an edited My Food or recipe changes past days. Cache eviction orphans entries.
**Instead:** Frozen basis plus reference (Pattern 1).

### Anti-Pattern 3: Online search on every keystroke
**What:** Typeahead that hits Open Food Facts.
**Why bad:** 10 searches per minute and the docs say you will be blocked.
**Instead:** Offline typeahead; online only on an explicit action.

### Anti-Pattern 4: Reusing `Store::snapshot` and its 600 s rule for the journal
**What:** Snapshotting the diary as often as the library.
**Why bad:** Dozens of copies per day for no recovery value.
**Instead:** Per-month copy on a slow cadence plus the `.bak` and the one-file backup.

### Anti-Pattern 5: Decision logic in TypeScript, or `recipe_id` in new records
**What:** Calorie budget maths in Svelte; references to recipes by numeric id.
**Why bad:** Web and mobile would reimplement it; ids differ per device.
**Instead:** Rust computes and returns display values; use `uid`.

## Build Order (dependencies between components)

1. **Cleanup and hardening** (blocks everything): steps 1 to 8 above. Contains `Store::load` fix, URL hardening, egui removal, and the reload-on-mutate simplification.
2. **Foundations, no UI:** shared `read_json_with_backup` and `write_atomic` with `fsync`; `tracker/journal.rs` with month files, quarantine, format guard, snapshots; extend `BackupFile`; extract `foods/db.rs` from `nutrition.rs`; `state.rs` split with `mutate_journal`. Test with round-trip, damaged-file and old-backup-restore tests.
3. **Diary core:** `foods::search`, `foods::portions`, `tracker::diary`, Tauri `diary.rs` and `foods.rs`, `DiaryPage` and `FoodSearchDialog`. Log a bundled food, a My Food, a recipe serving. Daily totals and slots.
4. **Goals and profile:** `tracker::goals`, `profile.json`, targets with effective dates, presets, `GoalsPage`. The diary view then shows targets.
5. **Exercise and body:** `exercise` (MET table), `body` (weight, body fat, measurements). Exercise energy feeds the day budget; latest weight feeds goals.
6. **Online and image food input:** `foods/off.rs` with cache and limits, split from `labels.rs`; `foods/barcode.rs`; label photo to custom food (existing OCR path). Depends on the diary logging dialog existing.
7. **Larger bundled database:** decide nutrient columns, rebuild with `build_foods.py`, compress, re-run nutrition tests. It can start earlier (its decision about columns must come before step 3 freezes `Nutrition`), but the shipped data change is independent of the UI.
8. **Trends:** `tracker::trends`, `trends.rs`, `TrendsPage`. Needs real diary, body, and goals data.

Parallel candidates: the food DB rebuild (7) with steps 2 to 3; the barcode decoder (6) is pure and can be built and tested alone.

## Scalability Considerations

| Concern | Now (about 100 recipes, no diary) | 3 years of diary | 10 years, plus web/mobile |
|---------|-----------------------------------|------------------|---------------------------|
| Write cost per tap | `library.json` about 46 KB | One month file, about 50 KB | Same: a month shard stays small |
| Library snapshots | about 30 KB x 50 | Unchanged (diary excluded) | Unchanged |
| Journal in memory | n/a | about 2 MB, lazy months | about 7 MB, still trivial |
| Trends range query | n/a | Load 36 small files, aggregate in memory | Cache aggregated months if measured above about 100 ms, else nothing |
| Sync | Whole-library file merge | Journal not synced this milestone | Per-month file merge by `uid` + `modified` + `deleted_at` |
| Food search | 12.7k foods, scan | About 30k foods, still a scan | Same; branded data stays online |
| OFF cache | none | Up to the 5,000-item cap | Same cap |

## Risks and Phase Research Flags

- **Barcode decoding crate choice** (pure-Rust EAN/UPC from still images, compatible with the crate's `image` version): needs a short spike in the barcode phase. No recommendation is made here beyond "pure function in the crate, no UI dependency".
- **Windows OCR path** (`labels.rs` shells out to PowerShell on Windows only): flaky and Windows-only; keep behind a fallback ("type the numbers") for non-Windows builds.
- **Journal merge semantics** are designed for (uid, modified, `deleted_at`) but not built; the sync milestone needs its own research, and should also fix the `merge_by` resurrection problem for library lists.
- **Not verified live:** nothing here was run. Size numbers are estimates; measure with a synthetic 3-year journal in the foundations phase.

## Sources

- Source read directly (HIGH): `app/src/storage.rs` (`Store::load`, `save`, `snapshot`, `write_atomic`, `merge_libraries`, `BackupFile`), `app/src/model.rs` (`Library`, `Nutrition`, `MealType`, `today`, `new_uid`), `app/src/nutrition.rs` (bundled DB loader, globals), `app/src/labels.rs` (OFF lookup, OCR), `app/src/importer.rs` (curl calls), `app/src/inbox.rs` (`claude_instructions`), `app/src/main.rs`, `app/src/instance.rs`, `desktop/src-tauri/src/lib.rs` (`mutate`, `load_state`, `run`), `settings.rs`, `importing.rs`.
- `.planning/codebase/CONCERNS.md`, `.planning/PROJECT.md`, the user's synced Claude skill `recipe-box/SKILL.md` (HIGH, local).
- Open Food Facts API documentation, https://openfoodfacts.github.io/openfoodfacts-server/api/ (rate limits, User-Agent format, no search-as-you-type; MEDIUM-HIGH: official docs, fetched 2026-11-13).
