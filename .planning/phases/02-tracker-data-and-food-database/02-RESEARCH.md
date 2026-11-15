# Phase 2: Tracker Data and Food Database - Research

**Researched:** 2026-11-14
**Domain:** Rust crate storage layer (month-sharded JSON journal), bundled food-composition database build (USDA FDC + Health Canada CNF), offline typo-tolerant search, unit/portion conversion, Open Food Facts on-demand search, Tauri + Svelte 5 screens
**Confidence:** HIGH on dataset layouts, nutrient ids, OFF response shape and search speed (all measured this session); MEDIUM on OFF Search-a-licious rate limit (not published) and on ranking quality (needs a golden-query test and tuning)

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

#### Carried forward (already locked in ROADMAP.md / STATE.md; do not re-open)
- Tracker data lives in `journal\YYYY-MM.json` month files plus `journal\profile.json`, not in `library.json`; atomic save, `.bak`, damaged file set aside under a dated name, same format guard as the library.
- Diary days are local `YYYY-MM-DD` strings. Nutrients are `Option` (unknown is never 0), seven fields, serde defaults kept for future columns.
- A custom food is a My Food (one list, stays in `library.json`).
- Food search is one component: a standalone page now, the diary's add-food dialog in Phase 3.
- Open Food Facts only on an explicit "Search online" press, never as-you-type; designed for about 8 searches a minute; offline shows "online results unavailable" and local search still works.
- Restore offers "recipes only" or "everything"; a backup without a journal section never touches the diary; older backups still restore.
- Diary and body data are excluded from folder sync this milestone, and the sync settings say so.

#### Food search page
- **D-01:** A new **Foods** entry in the sidebar (`Section` gains `'foods'`). The page has a search box on top and results below. The My Foods list and editor **move here from Settings** (Settings keeps no copy).
- **D-02:** Each result row shows name, a small source tag (My Food / USDA / Canada / Open Food Facts), and kcal plus P/C/F per 100 g (for My Foods: per serving, labelled).
- **D-03:** All sources are in **one ranked list** with source tags, not sections. My Foods win ties against the database.
- **D-04:** Opening a result shows a detail panel: pick amount + unit, calories and macros update live, unknown nutrients show "–". Online results get a **Save to My Foods** button. No logging yet (Phase 3).

#### Custom food form
- **D-05:** Numbers are typed **per serving as printed on the label**: serving name ("1 scoop") + serving grams (+ optional ml) + nutrients for one serving. This is today's My Foods editor, moved and extended; the app derives per-100 g itself.
- **D-06:** Required: **name, serving grams, calories**. Every other nutrient box is optional; a blank box is saved as unknown and shows "–", never 0.
- **D-07:** The form shows the seven nutrients only: calories, protein, carbs, fat, fiber, sugar, sodium.
- **D-08:** Optional **piece** field: a piece name + grams ("1 slice = 28 g") so the food can be measured in pieces. Stored on `MyFood` with serde defaults so older libraries load unchanged. - **Reversibility:** costly - `MyFood` is in `library.json` and synced; removing the field later needs the serde default to stay forever. Changing `per_serving` from `f32` to `Option` fields must keep reading old files (old 0 values stay as 0, they are not reinterpreted as unknown).

#### Online search (Open Food Facts)
- **D-09:** The User-Agent is `Tiffin/<version> (<contact>)`. The contact is read at build time from an environment variable, `TIFFIN_OFF_CONTACT` (via `option_env!`), which the owner sets on their own machine. Without it, the build sends `Tiffin/<version> (contact not set)`. One constant in the crate builds the header, and the existing `labels::open_food_facts` barcode call uses it too. The contact value is never written into the repo. This clears the Phase 2 blocker in STATE.md once the owner sets the variable.
- **D-10:** Opened online products go to a local cache (`cache\off-products.json`, capped, least recently used dropped; re-fetchable, not backed up) so they show in later offline searches. **Save to My Foods** makes one permanent and editable.
- **D-11:** If "Search online" is pressed faster than the limit allows, the button says when it will be ready ("Online search ready in 12 s") and stays disabled until then; offline results stay visible. No queueing.
- **D-12:** Online lookups send only the search text or barcode (PRIV-02 direction).

#### Units and portions
- **D-13:** The first amount picked is the food's own serving if it has one (My Foods, foods with a serving size), otherwise **100 g**.
- **D-14:** Units the food can't convert correctly are **hidden**, not greyed out: cups and tablespoons appear only with density data, pieces only with a piece weight, servings only with a serving weight.
- **D-15:** I decided: the app has no global units setting (the Metric/US switch lives on the recipe page only). So the Foods page gets the same `Segmented` Metric/US switch, remembered per viewer in `localStorage` like other UI preferences. Metric lists g/ml units first; US lists oz/cups first. Amounts round to 1 decimal, kcal to whole numbers.

### Claude's Discretion
- Ranking details, the typo-tolerance method (roadmap suggests `strsim`), index layout and the 50 ms per keystroke target.
- Wording of the restore choice dialog and the sync-settings privacy note.
- Exact layout of the detail panel and form, within `DESIGN.md`.
- Journal snapshot cadence and retention (research suggests 6 h windows, about 28 per month).

### Deferred Ideas (OUT OF SCOPE)
None. The discussion stayed within the phase scope.
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| TRK-01 | Diary, exercise and body data stored separately (monthly files plus a profile file), atomic, protected like the library | Journal module on the existing `write_atomic` / quarantine / format-guard pattern (Architecture Patterns 1-3); generalize `quarantine` instead of copying it |
| TRK-02 | Diary days are the user's local calendar date | `Day` newtype validated from a shell-supplied `YYYY-MM-DD`; pure `local_day(utc_secs, offset_minutes)` for the 23:30 and DST crate tests (Pattern 4, Pitfall 4) |
| TRK-03 | A nutrient a food does not report shows "–", never 0 | New `Nutrients` (seven `Option<f32>`), TSV blanks for unreported values (today the build writes 0 for 6,281 fiber, 6,547 sugar, 477 sodium rows), `known` bitmask on `DbFood` (Pattern 5, Pitfall 1) |
| TRK-05 | Backups include the tracker; restore chooses recipes only or everything; old backups restore | `BackupFile.journal: Option<..>` with serde default; scope argument on `restore_backup`; pre-restore copy of `journal\` (Pattern 3) |
| FOOD-01 | Search ~18k bundled foods offline, ranked, typo tolerant | Rebuilt TSV (about 18.4k rows), measured prototype: 0.3-4 ms per query on 18,538 names with `strsim` (Standard Stack, Search design) |
| FOOD-02 | On-demand Open Food Facts branded search, works offline | Search-a-licious `GET /search` (verified live), client rate limiter, offline/slow/429 states, LRU cache (Pattern 7) |
| FOOD-04 | Amount in g, oz, cups, tbsp, servings, pieces, only supported units | `foods::portions` from `DbFood.density`/`counts`, `MyFood.serving_g/serving_ml/piece_g`, reuse `ingredients::convert` (Pattern 6) |
| FOOD-05 | Create a custom food by hand | My Foods editor moved to the Foods page and extended; `Nutrients` Option fields; `LIBRARY_FORMAT` bump (Pattern 5) |
| PRIV-01 | Diary and body data stay on this PC; the app says so | `backup_now` currently writes a full backup into the sync folder; must become library-only; sync note copy is in UI-SPEC section 8 (Pitfall 6) |
</phase_requirements>

## Summary

The phase has three independent hazards, and each one is concrete. **First, the data build breaks silently on two of the four sources.** FNDDS stores its nutrient rows under the legacy *nutrient number* (208, 203, 204, 205, 291, 269, 307), not the FDC `id` (1008, 1003, ...), so the existing `want` map in `build_foods.py` would match zero rows and emit zero FNDDS foods without any error. FNDDS portions are free text in `portion_description` ("1 cup", "1 fl oz") with `measure_unit_id` always 9999, so the existing unit-name path never fires. CNF 2026 changed every file name and column (UTF-8 with BOM instead of latin-1; `Food_Code`, `Nutrient_Code`, `Measure_Weight_Conversion`) and its conversion value is now **grams per measure**, not a multiple of 100 g, so the existing `* 100.0` would make every CNF portion 100 times too heavy. Also the Foundation Foods archive dated 2026-10-29 on the FDC server is missing `food.csv`, `food_nutrient.csv` and `food_portion.csv`; use the 2026-04-30 archive.

**Second, "unknown is never 0" is not a UI change; it crosses the file formats.** The TSV, `DbFood.per100`, `MyFood.per_serving` and the OFF parser all flatten unknown to 0 today. The fix is a new `Nutrients` type (seven `Option<f32>`, unknown fields omitted when saved) used by `MyFood`, the food search results and the journal, while the recipe `Nutrition` (plain `f32`) is left alone. Because an older build re-saving `library.json` would turn omitted fields into 0 and drop the new piece fields, `LIBRARY_FORMAT` should go to 2 in the same change; the Phase 1 guard then opens the file read-only in any older build.

**Third, search is not a performance problem.** A prototype built this session (18,538 names, 3,205 distinct tokens after plural folding, `strsim::damerau_levenshtein` over the whole vocabulary on every query token) answers in 0.3-4 ms per query and indexes in 58 ms in a release build, about 10x inside the 50 ms target with no clever index. Typos ("chiken brest", "grek yoghurt", "brocoli", "peanut buter") all resolve to the right token. The open risk is *ranking*: the naive score puts "Chicken breast tenders, breaded" ahead of plain chicken breast. Treat ranking as a tuned scorer with a golden-query test, not a one-line formula.

**Primary recommendation:** Build in this order: (1) `Nutrients` + `MyFood` change + `LIBRARY_FORMAT` 2 + journal module with generalized quarantine and the backup/restore extension (02-01); (2) rebuild `foods.tsv` with per-source mappings below, then `foods::search` and `foods::portions` with a golden-query test (02-02); (3) Foods page, form and OFF command with the limiter in Tauri-managed state (02-03). Run the existing recipe-nutrition tests against the rebuilt TSV and keep FNDDS rows out of the recipe estimator's matching.

## Project Constraints (from CLAUDE.md)

Extracted from `.claude/CLAUDE.md` (same authority as locked decisions):

- Stack: Rust + Tauri 2 + Svelte 5. Logic goes in the `recipe_box` crate; keep it reusable for later web/mobile (no Windows-only APIs in core logic without a fallback).
- Offline-first: core logging and food search work against the bundled DB; Open Food Facts is an enhancement and fails gracefully.
- Data safety: no change may lose or overwrite user data; format changes need migration and go through the snapshot/backup path.
- Security: URLs from imported pages are untrusted, validated at the shared function. (OFF calls use fixed https hosts, not imported URLs.)
- Licensing: food data must be redistributable (USDA FDC public domain; OFF is ODbL; CNF is under the Open Government Licence - Canada).
- Errors: fallible functions return `Result<T, String>` with full-sentence user messages; `?` and `.map_err(|e| e.to_string())`; no `unwrap()` on user input, files or network data; every `#[tauri::command]` returns `Result<T, String>`.
- Writes: atomic file writes go through `write_atomic` (storage.rs); state mutations go through `mutate` / `mutate_keeping_undo` (add `mutate_journal`); never lock `Shared` across a network call.
- Svelte: runes (`$props`, `$state`, `$derived`, `$effect`), `onclick` attribute syntax, `Snippet` children, native `<dialog>` via `Dialog.svelte`, styles through CSS custom properties (no hard-coded colours), icon-only buttons need a visually hidden label, `localStorage` in try/catch, every `await api.*` wrapped in try/catch with `fail`.
- Code style: keep surrounding style (long lines, no wholesale reformat), `//!` module docs, `///` on non-obvious public items, `// shortcut: <limit>, <when to upgrade>` for known shortcuts, tests in a `#[cfg(test)] mod tests` at the bottom.
- New Tauri command: feature module under `desktop/src-tauri/src/`, register in `invoke_handler`, one-line typed wrapper in `desktop/src/lib/api.ts`.
- GSD workflow enforcement: all edits go through a GSD command. Global user instruction: when frontend work finishes, run both UI reviewers (web-design-guidelines and Impeccable audit) on the same files and merge the findings (applies to the end of 02-03).
- Do not use `DESIGN.md`-foreign colours; UI-SPEC adds exactly one token, `--tile-foods: #6A9A1F`.

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| Journal month files, profile, quarantine, format guard | Crate (`recipe_box::tracker`) | Tauri shell (`mutate_journal`, lock) | Rules and disk format live in the crate so web/mobile can reuse them |
| Local day key | Webview supplies `YYYY-MM-DD` from local date parts | Crate validates and files it by month | Only the webview knows the user's time zone without a tz crate; behaves the same on web/mobile |
| Food database, search, ranking, typo tolerance | Crate (`recipe_box::foods`) | Shell command `search_foods` | Single source of truth for rules |
| Portions and unit conversion | Crate (`foods::portions`) | Shell command `food_amount` | Rule duplication in TS is the documented anti-pattern |
| Open Food Facts HTTP, parsing, cache, limiter | Crate (`foods::off`) | Shell holds limiter + cache in Tauri-managed state | Network code must never run under the `Shared` lock |
| Backup/restore scope, sync exclusion | Crate (`storage::BackupFile`) | Shell `settings.rs` commands | Format is the crate's; commands only pick the scope |
| Foods page, detail panel, form, restore dialog | Browser (Svelte 5) | - | Presentation only; numbers come from commands |
| Metric/US preference | Browser (`localStorage` key `foodUnits`) | - | Per-viewer UI preference (D-15) |
| Bundled food data | Build tool (`app/tools/build_foods.py`) -> `include_str!` | - | Offline, redistributable, replaced by app updates |

## Standard Stack

### Core
| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| `strsim` | 0.11.1 (MIT) | `damerau_levenshtein` typo distance over the token vocabulary | Roadmap-suggested; transposition-aware ("brest"/"breast", "chiken"/"chicken" are 1 edit); tiny, no deps. `[VERIFIED: gsd package-legitimacy check = OK; cargo search strsim = "0.11.1"; docs.rs/strsim/0.11.1 MIT, lists damerau_levenshtein]` |
| `ureq` 2 (existing) | already in `app/Cargo.toml` | OFF HTTP, with `native-tls` | Existing dependency and pattern in `labels.rs`; use `.query()` for percent-encoding |
| `serde` / `serde_json` (existing) | 1 | Journal files, backup, OFF parsing | Existing |
| Python stdlib (`csv`, `zipfile`) | Python 3.14.4 here | `build_foods.py` | Existing script; run with `python -I` |

### Supporting
| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| `ingredients::convert` (in-repo) | - | oz, cup, tbsp to g/ml | Reuse for all unit math; its cup is 4.2267528 per litre, i.e. 236.588 ml, matching the density column the build derives from FDC cups |
| `model::days_from_civil` / `civil_from_days` (in-repo) | - | Validate `YYYY-MM-DD` | Round-trip check rejects 2026-02-30; no date crate needed |

### Alternatives Considered
| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| Whole-vocabulary scan | BK-tree / trigram index | Not needed: measured 0.3-4 ms for 3,205 tokens. Revisit only if the vocabulary passes about 50k tokens |
| `strsim` | hand-written Damerau-Levenshtein | 15 lines, but easy to get transposition wrong; the crate is verified clean |
| SQLite + FTS for foods | current `include_str!` TSV | Needs a C dependency and a second backup path; the TSV parses in tens of ms (ARCHITECTURE.md); stay with the TSV |

**Installation:**
```bash
# app/Cargo.toml [dependencies]
strsim = "0.11"
```

**Version verification:** `cargo search strsim` returned `strsim = "0.11.1"`; `gsd-tools query package-legitimacy check --ecosystem crates strsim` returned verdict OK (published 2015-02-10, 22,200,259 weekly downloads, repo github.com/rapidfuzz/strsim-rs, not deprecated). No other new Rust, npm or Python packages are needed.

## Package Legitimacy Audit

| Package | Registry | Age | Downloads | Source Repo | Verdict | Disposition |
|---------|----------|-----|-----------|-------------|---------|-------------|
| strsim | crates.io | 11 yrs (2015-02-10) | 22.2M/wk | github.com/rapidfuzz/strsim-rs | [OK] | Approved |

**Packages removed due to [SLOP] verdict:** none
**Packages flagged as suspicious [SUS]:** none

Note for the planner: a `cargo search strsim` listing also shows a lookalike `supply-chain-trust-example-crate-000036` whose description copies strsim's. Pin the exact name `strsim` and check the lockfile diff after adding it.

## Architecture Patterns

### System Architecture Diagram

```
                      (webview)                                   (Tauri shell, desktop/src-tauri)                (crate recipe_box)
  type "chiken brest" ---invoke search_foods(q)---> clone my_foods under lock, drop lock -----> foods::search(q, my_foods, off_cache)
         |                                                                                         |  tokens -> vocab scan (strsim) -> score -> top 50
         |<------------------- Vec<FoodRow> (kcal, P/C/F or None, basis, source tag) -----------------+
         |
  pick row ---invoke food_detail(key)---> foods::detail(key) -> units = foods::portions(food)  (g, oz always; ml/cup/tbsp iff density;
         |                                                         serving iff serving_g; piece iff piece weight)
  type amount ---invoke food_amount(key, amount, unit)---> grams = amount * unit.g  -> Nutrients scaled, None stays None
         |
  press "Search Online" ---invoke off_search(q)---> OffState{limiter, cache} (Tauri-managed, NOT Shared lock)
                                                      limiter.allow()? --no--> {status:"limited", retry_in}
                                                      yes: spawn_blocking -> foods::off::search -> GET search.openfoodfacts.org/search
                                                      ok -> rows join the ranked list; offline/5xx/429 -> status text, local list stays
  open online row ---off_open(code)---> cache\off-products.json (write_atomic, LRU cap 5000)
  Save to My Foods ---save_my_food---> mutate(...) -> library.json (format 2)

  Tracker storage (no screen writes yet; exercised by tests, backup, restore):
  mutate_journal(|j| ...) -> Journal::month("2026-11") lazy load -> edit -> save_month: snapshot_unless_recent(6 h) -> write_atomic(journal\2026-11.json, keep .bak)
  backup_now -> BackupFile{ library, photos, journal: Some(JournalBundle) }  -> Documents\Recipe Box Backups\   (full)
                                                                             -> sync folder                       (library only, journal: None)
  restore_backup(scope) -> recipes: replace_library (as today) | everything: also copy journal\ -> journal\history\restore-<stamp>\, then write months
```

### Recommended Project Structure
```
app/src/
├── model.rs            # + Nutrients (7 x Option<f32>), MyFood.piece/piece_g, LIBRARY_FORMAT = 2
├── storage.rs          # generalize quarantine(); BackupFile.journal; backup/restore scope; backup_now sync = library only
├── tracker/
│   ├── mod.rs
│   ├── day.rs          # Day newtype, local_day(utc_secs, offset_min), month_key
│   └── journal.rs      # JOURNAL_FORMAT, JournalMonth, Profile, Journal (lazy months), export/import bundle
├── foods/
│   ├── mod.rs          # FoodRow, Source, search(), detail()
│   ├── db.rs           # moved from nutrition.rs: DbFood, parse, vocab index (nutrition.rs keeps estimator)
│   ├── portions.rs     # units, grams per unit
│   └── off.rs          # UA constant, search, product parse, limiter, cache
app/tools/build_foods.py   # sources: foundation, sr, cnf2026, fndds
app/data/foods.tsv
desktop/src-tauri/src/foods.rs    # commands: search_foods, food_detail, food_amount, off_search, off_open
desktop/src/lib/FoodsPage.svelte, FoodDetail.svelte, FoodForm.svelte (moved/extended from SettingsPage)
```
`nutrition.rs` is 1,133 lines and owns the estimator plus the DB loader; extract the loader only as far as needed (a `foods::db` module the estimator calls) and do not rewrite the estimator.

### Pattern 1: One guarded read/quarantine/write path for every user-data JSON
**What:** `storage.rs` has `read_library` (Missing / Ok / Bad / TooNew via a `Header` read first), `quarantine` and `write_atomic(path, bytes, keep_bak)`. The journal needs the same four states per file. Make `quarantine` derive its prefix from the file stem instead of the hard-coded `library-damaged-`.
**Why:** `quarantine` today only matches `name.starts_with("library-damaged-")` when reusing an identical copy, and builds `library-damaged-{stamp}-{ss}[-bak].json`. A stem-derived prefix gives `library-damaged-...` for the library (existing tests unchanged) and `2026-11-damaged-...` for a month file.
**Evidence:** [VERIFIED: app/src/storage.rs:208-233] `fn quarantine(path: &Path) -> Result<PathBuf, String> {` ... `if name.starts_with("library-damaged-") && name.ends_with(".json")` ... `let base = format!("library-damaged-{}-{:02}{}", fmt_stamp(t).replace([':', ' '], "-"), t % 60, if path.extension().is_some_and(|x| x == "bak") { "-bak" } else { "" });`. [VERIFIED: app/src/storage.rs:235] `fn write_atomic(path: &Path, bytes: &[u8], keep_bak: bool) -> Result<(), String> {`. [VERIFIED: app/src/storage.rs:12] `pub const SNAPSHOT_MIN_GAP: u64 = 600;`.
**Rules for the journal (copy the library's, per file):**
- Month file names must match `^\d{4}-(0[1-9]|1[0-2])\.json$`; listing months ignores everything else (`.json.bak`, `-damaged-` copies, `history\`).
- Before a save: if the existing file is good, rotate to `.json.bak`; if it is unreadable, quarantine it first and do not rotate it; if it is newer (`format > JOURNAL_FORMAT`), refuse. Reuse the `written` / `copied` stamp trick from `Store::save`.
- A damaged or too-new month locks **only that month** (blast radius is one file). Provide `Journal::problems() -> Vec<(month, Problem)>` for Phase 3's banner; do not set `Store.problem` (that locks the library).
- Add `format: u32` to `JournalMonth` and `Profile`, read a `Header` first so a newer file is recognised even if the body no longer parses.

### Pattern 2: `mutate_journal` that does not touch the library
**What:** same shape as `mutate_keeping_undo`, but it takes `st.journal`, runs the closure, saves only the touched month(s), and never calls `st.store.save`.
**Evidence:** [VERIFIED: desktop/src-tauri/src/lib.rs:360-367] `pub(crate) fn mutate_keeping_undo<T>(state: &Shared, f: impl FnOnce(&mut AppState) -> Result<T, String>) -> Result<T, String> {` ... `st.store.check_unlocked()?;` ... `st.store.save(&st.lib)?;`. `AppState` today is `lib`, `store`, `undo` [VERIFIED: desktop/src-tauri/src/lib.rs:18-23]; add `journal: tracker::journal::Journal`.
**Note:** nothing in Phase 2 calls `mutate_journal` from a screen. Ship it with a unit test that writes an entry, so Phase 3 starts from tested code.

### Pattern 3: Backup, restore, and the sync exclusion (TRK-05, PRIV-01)
**What exists:** [VERIFIED: app/src/storage.rs:523-533] `pub struct BackupFile { pub kind: String, pub app_version: String, pub created: u64, pub device: String, pub library: Library, #[serde(default)] pub photos: std::collections::BTreeMap<String, String>, }`.
**Add:** `#[serde(default, skip_serializing_if = "Option::is_none")] pub journal: Option<JournalBundle>` where `JournalBundle { months: BTreeMap<String, JournalMonth>, profile: Option<Profile> }`. `None` means "this backup has no diary section" (pre-milestone, or sync-folder copy); `Some` means "restore can offer everything". Emit `Some` only when `journal\` has at least one month or a profile, so an empty install does not later offer to wipe a real diary.
- Older builds reading a new backup ignore `journal` (no `deny_unknown_fields`), so the file still restores recipes there.
- Backup reads month files from disk (not only the lazily loaded ones). A damaged month is skipped and named in the result message; it must not fail the backup.
- **PRIV-01 bug to fix:** [VERIFIED: desktop/src-tauri/src/settings.rs:141-145] `let p = storage::backup_with_photos(&lib, &storage::backups_dir(), Some(&photos)).map_err(|e| format!("Backup failed: {e}"))?;` then `if !lib.settings.sync_folder.is_empty() { let _ = storage::backup_with_photos(&lib, Path::new(&lib.settings.sync_folder), Some(&photos)); }`. The second call must pass no journal. Add a test: with a sync folder set and a journal containing a sentinel string, the file in the sync folder has no `journal` key and does not contain the sentinel.
- Restore signature today is `restore_backup(state, path: Option<String>, text: Option<String>)` and `restore_file(state, file)` [VERIFIED: desktop/src-tauri/src/settings.rs:209-233]. Add `scope: "recipes" | "everything"`. "Everything" with `journal: None` is treated as "recipes" (UI-SPEC shows no choice then). `list_backups` returns `(PathBuf, u64, usize)` [VERIFIED: app/src/storage.rs:694]; add a `has_diary: bool` for the "diary included" label.
- "Everything": (1) copy every file in `journal\` into `journal\history\restore-<stamp>\` and verify sizes; abort if the copy fails; (2) write each backup month and the profile with `write_atomic`; (3) move month files not in the backup into the copy folder, do not delete them. Validate every month key against the month regex before using it as a file name (same reason `restore_photos` rejects `/`, `\\`, `..`).
- Version History rollback and `replace_library` never touch the journal; `Store::snapshot` is unchanged.

### Pattern 4: Local day keys (TRK-02)
**What:** `Day` wraps a `String` that passes `parse_day`: exactly `YYYY-MM-DD`, calendar-valid by round-tripping `days_from_civil` / `civil_from_days`. `month_key(&Day) -> &str` (first 7 chars) picks the file. The webview builds the key from **local date parts**:
```ts
// never toISOString(): that is the UTC date and rolls over at 7 pm Eastern
const pad = (n: number) => String(n).padStart(2, '0');
export const localDay = (d = new Date()) => `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
```
Provide `local_day(utc_secs: i64, utc_offset_minutes: i32) -> Day` in the crate purely so the 23:30 and DST behaviour is testable without a tz crate.
**Required crate tests:** (a) 2026-11-13 23:30 at offset -300 is UTC 2026-11-14 04:30 and must file under day `2026-11-13`, month `2026-11`; (b) 2026-01-31 23:30 at -300 is UTC 2026-02-01 and must land in `2026-01.json`; (c) US spring-forward 2026-03-08 (offset -300 to -240): a 23:30 entry is on 03-08 on both sides; (d) fall-back 2026-11-01: instants 05:30Z and 06:30Z (both local 01:30) share day 2026-11-01; (e) `parse_day` rejects `2026-02-30`, `2026-13-01`, `26-1-1`, `../x`.
**Existing UTC bug:** [VERIFIED: app/src/model.rs:98-100] `pub fn today() -> i32 { (now_secs() / 86400) as i32 }` is the UTC day. Do not use it for tracker data. Leave the existing meal-plan callers alone (out of scope), note it in the plan.

### Pattern 5: `Nutrients` with unknown, and the MyFood format change (TRK-03, FOOD-05, D-06, D-08)
**Evidence (current types):** [VERIFIED: app/src/model.rs:185-193] `pub struct Nutrition { pub calories: f32, pub protein_g: f32, pub fat_g: f32, pub carbs_g: f32, pub fiber_g: f32, pub sugar_g: f32, pub sodium_mg: f32, }` and [VERIFIED: app/src/model.rs:215-229] `pub struct MyFood { pub id: u64, pub name: String, pub aliases: String, pub serving: String, pub serving_g: f32, pub serving_ml: f32, pub per_serving: Nutrition, pub source: String, pub modified: u64, }`.
**Recommendation:** add `Nutrients` (same seven names, each `#[serde(default, skip_serializing_if = "Option::is_none")] Option<f32>`), keep `Nutrition` for recipes, and change **only** `MyFood.per_serving` to `Nutrients`. Blast radius is small: `labels.rs` (two constructors plus tests at 448-517), `inbox.rs:174`, `nutrition.rs:922` (the `f.per_serving` read in `calculate`, where `None` maps to 0 exactly as today), `SettingsPage.svelte` (moving anyway), `api.ts:141`. Changing `Nutrition` itself would touch recipe totals, `health.rs` export JSON and 24 more references for no phase benefit.
- Old files: `0.0` deserializes to `Some(0.0)` (stays 0), a missing field to `None`. [CITED: serde `Option<f32>` with `#[serde(default)]` behaviour is standard; the old-file test below proves it in this repo.]
- Write omitted, not `null`: an older build reading `null` into `f32` fails to parse and would treat the library as damaged. Omission degrades to 0 instead of failing.
- New `MyFood` fields: `#[serde(default)] piece: String, piece_g: f32` (names are a recommendation). `MyFood` is already `#[serde(default)]` [VERIFIED: app/src/model.rs:214] `#[serde(default)]`.
- **`LIBRARY_FORMAT` bump.** [VERIFIED: app/src/model.rs:9] `pub const LIBRARY_FORMAT: u32 = 1;` and its doc says "Bump it only for changes an older build would lose when it re-saves the file." That is exactly this change (unknown to 0, piece fields dropped). Bump to 2 and set `lib.format = LIBRARY_FORMAT` in `Store::after_load` (the library keeps the `format` it was read with; `Library::default()` is the only place that writes the constant, [VERIFIED: app/src/model.rs:497] `format: LIBRARY_FORMAT,`). `after_load` already snapshots "before update from ..." when `app_version` differs. Tests: a format-1 file loads, is snapshotted, saves as 2; a file with `format = LIBRARY_FORMAT + 1` still opens read-only. **Two existing fixtures hard-code the number and must change in the same task, or the newer-file tests silently stop testing "newer":** [VERIFIED: app/src/storage.rs:1167] `r#"{"format": 2, "app_version": "9.0.0", "future_field": {"a": 1}, "categories": ["Soups"],` and [VERIFIED: desktop/src-tauri/src/lib.rs:865] `std::fs::write(&file, r#"{"format": 2, "app_version": "9.0.0", "future": 1, ...`. Change both to `"format": 3` (or build the text from `LIBRARY_FORMAT + 1`). `settings.rs:489` already uses `model::LIBRARY_FORMAT + 1` and needs no change.
- Unknown in compute: `Nutrients::scaled(k)` maps each `Option`; a *sum* over parts returns `None` if any part is `None` (UI-SPEC: "a total built from unknown parts shows – rather than a partial sum"). Derived per-100 g from a label: `per100 = per_serving * 100 / serving_g`, each field independently.
- Svelte: `bind:value` on an empty number input gives `undefined` [CITED: svelte.dev/docs/svelte/bind: "If the input is empty or invalid (in the case of type=\"number\"), the value is undefined"]. `JSON.stringify` drops `undefined` keys, so Rust sees a missing field and `Option` gives `None`. Type the TS side as `number | null | undefined`. Never default blank boxes to 0 (today `blankFood` does, [VERIFIED: desktop/src/lib/SettingsPage.svelte:91] `per_serving: { calories: 0, protein_g: 0, fat_g: 0, carbs_g: 0, fiber_g: 0, sugar_g: 0, sodium_mg: 0 }`).

### Pattern 6: Rebuilding `foods.tsv` (FOOD-01), per-source mappings
Output rows stay `id source category name kcal protein fat carbs fiber sugar sodium portions` [VERIFIED: app/data/foods.tsv:1-2 header `# Food composition per 100 g...` and row `F321358	F	16	Hummus, commercial	229	7.35	17.1	14.9	5.4	0.34	438	ml=1.146`], with two changes: **blank, not 0, for unreported fiber/sugar/sodium** (kcal, protein, fat, carbs stay required), and a new source letter `N` for FNDDS. The Rust parser reads `c[4..11]` in the order kcal, protein, fat, carbs, fiber, sugar, sodium [VERIFIED: app/src/nutrition.rs:92-95] `for (i, v) in c[4..11].iter().enumerate() { per100[i] = v.parse().unwrap_or(0.0); }`. Note the TSV column order (protein, fat, carbs) is also `Nutrition`'s field order (protein, fat, carbs), not the P/C/F order the UI shows.

| Source | Files and ids (all measured in the downloaded archives) |
|--------|--------|
| Foundation Foods | **Use `FoodData_Central_foundation_food_csv_2026-04-30.zip`** (3.8 MB, complete). The `2026-10-29` archive on the server (1.1 MB) contains no `food.csv`, `food_nutrient.csv`, `food_portion.csv`. Energy: `1008` on 95 of 395, `2047` on 322, `2048` on 288; all 322 foods that have protein+fat+carbs also have an energy value, so no 4/9/4 derivation is triggered. Keep the existing order 1008, 2048, 2047. Fat `1004` (341) with `1085` NLEA fallback (adds none today; harmless). Carbs `1005` (322) then `1050`. Fiber `1079` (198) then add `2033` AOAC (adds about 17). Sugars `1063` (149) and `2000` (5): keep `2000` then `1063`. Sodium `1093`. Filter to ids in `foundation_food.csv` (469 rows in `food.csv` are `foundation_food`; the other 87k are sample/sub-sample rows). Result: 322 foods (same as today). |
| SR Legacy | `FoodData_Central_sr_legacy_food_csv_2018-04.zip` (frozen; 7,793 foods, skip categories `3 21 25 26 27` gives today's 7,027). `1008` on all 7,793; `2047/2048/1085/1050/1063/2033` on none. Sugars `2000` on 6,007 (1,786 foods have no sugar value), fiber `1079` on 7,231, sodium on 7,709. These gaps are why TRK-03 needs blanks. |
| FNDDS | `FoodData_Central_survey_food_csv_2024-10-31.zip` (3.3 MB, FNDDS 2021-2023, 5,432 foods, all `survey_fndds_food`). **`food_nutrient.nutrient_id` holds the legacy nutrient number, not the FDC id**: `208` kcal, `203` protein, `204` fat, `205` carbs, `291` fiber, `269` total sugars, `307` sodium (each on 5,431 foods; `957/958/298` absent). Skip `wweia` categories `9002 9004 9006 9007 9008 9010 9012 9202 9204 9402 9404` (baby foods, formula; 151 foods) -> 5,281 foods. `food_category_id` in `food.csv` is the WWEIA category number. Portions: `food_portion.csv` has `amount` blank, `measure_unit_id` always `9999`, `portion_description` free text ("1 cup", "1 fl oz", "1 large", "Quantity not specified", "Guideline amount per cup of hot cereal"), `gram_weight`. Parse `^([\d./]+)\s+(.+)$` out of `portion_description`; drop rows with `gram_weight <= 0`, `Quantity not specified`, `Guideline amount ...`, `cubic inch`, `surface inch`. 4,229 foods then yield a volume (density), 2,247 a piece weight. |
| CNF 2026 | Dataset `1b6139bd-ed7e-4043-bc28-ff00e10f3109` on open.canada.ca, licence `ca-ogl-lgo` (Open Government Licence - Canada), `cnf_fcen_all-files-data_2026.zip` (26.7 MB). Files: `Food_Name.csv`, `Nutrient_Amount.csv`, `Measure_Weight_Conversion.csv`, `Measure_Name.csv`, `Measure_Type.csv`, `CNF_Food_Group.csv`, `Food_Source.csv`. **Encoding UTF-8 with BOM** (open with `utf-8-sig`), not latin-1. Columns: `Food_Code`, `Food_Description_EN`, `CNF_Food_Group_Code`, `USDA_NDB_Code`; `Food_Code`, `Nutrient_Code` (`208` kcal, `203`, `204`, `205`, `291`, `269`, `307`: unchanged), `Nutrient_Amount`; `Food_Code`, `Measure_Type_Code`, `Measure_Code`, `Measure_Weight_Conversion`. **`Measure_Weight_Conversion` is grams per measure**: whole milk, measure "100 ml" -> 103.128, "250 ml" -> 257.819. The 2015 file used a multiple of 100 g, so drop the `* 100.0`. Use only `Measure_Type_Code == 6` (user-defined measures; `3` is refuse, `9` is yield). Measure names are "100 ml", "125 ml", "250 ml", "1 slice", "1 can (284 ml)" and variants like "100 ml chopped"; only a bare "N ml" is a density row. Foods 5,993; skip groups `3` (babyfoods) and `21` (fast foods) -> 5,757. All have energy and the three macros; sugars `269` on 5,029, fiber on 5,774, sodium on 5,950. |
| Total | 322 + 7,027 + 5,757 + 5,281 = **18,387** rows, matching the "about 18k" copy. `USDA_NDB_Code` shows 3,273 of the kept CNF rows are the same food as an SR Legacy row; do not dedupe at build time (UI-SPEC copy says "about 18,000"), resolve ties at ranking time instead. |

- Run: `python -I app/tools/build_foods.py <foundation_dir> <sr_dir> <cnf_dir> <fndds_dir> <out.tsv>`; extract each archive into its own new empty directory (downloaded archives are untrusted data). Record each source's release name and SHA-256 in the TSV header comment and the script docstring. Hashes of the files used in this research: Foundation 2026-04-30 `70457ee9d9342f43bda2010318c85f04210c689fdeb9cd2da4c513b0e8dbc655`; survey 2024-10-31 `5ccc25ec2777a8982fbb61378a42f415316173eb11e48c9a8ba4cb19f5a4f29c`; SR Legacy 2018-04 `b80817294b8850530aaedf2e515c02593b1824f763a0ff356e5c2081643e6fd0`; CNF 2026 `f5faad8977ee6bbdd9d69c8649077cacd87d8658ad200509a4047db1e29edcdd`.
- Build-time checks to add (PITFALLS #19): per-row kcal within about 15% of 4P+4C+9F (list failures, do not silently accept), and about 25 spot-check foods with known label values (egg, banana, rice raw and cooked, olive oil, chicken breast raw, oats, whole milk, cheddar, lentils, tofu, peanut butter) asserted from a Rust test reading the TSV.
- **Estimator regression risk.** The TSV feeds the recipe estimator (`by_token`, `search()`, `ALIASES`). 284 alias names resolve to food names; all but one exist in the current TSV and the same set exists in the combined new names (checked against the existing F/S rows plus new CNF/FNDDS names), and `every_alias_is_in_the_database` already tests it [VERIFIED: app/src/nutrition.rs:1018-1020] `fn every_alias_is_in_the_database() {` ... `assert!(find_db_by_name(name).is_some(), ...)`. But 5,281 new FNDDS mixed-dish names would join `by_token` and can win ingredient matches. Recommendation: keep `N` rows out of the estimator's `by_token`/`search()` (they exist only for `foods::search`), and run the existing recipe-nutrition tests on the rebuilt TSV. If any estimate moves because CNF 2015 values became CNF 2026 values, bump `ESTIMATOR_VERSION` ([VERIFIED: app/src/nutrition.rs:19] `pub const ESTIMATOR_VERSION: u32 = 2;`); `load_state` then re-estimates non-hand-edited recipes once, after a snapshot.
- `DbFood` today is `pub per100: [f32; 7]` [VERIFIED: app/src/nutrition.rs:26]. Least-churn change: keep `per100` and add `known: u8` (bit i set when value i was reported). The estimator keeps reading `per100` (unknown = 0 as today); `foods::search`/`detail` read `known` to build `Nutrients`.

### Pattern 7: Online search (FOOD-02, D-09 to D-12)
**Endpoint (verified live this session, 2 queries, HTTP 200 in 0.5 s):** `GET https://search.openfoodfacts.org/search?q=<text>&page_size=20&fields=code,product_name,brands,serving_size,serving_quantity,nutriments&langs=en`. Response `{hits: [...], page, page_size, page_count, took, count, ...}`. Hit shape seen: `{"code": "0894700010137", "brands": ["Chobani"], "product_name": "Nonfat Greek Yogurt", "nutriments": {"carbohydrates_100g": 3.53, "energy-kcal_100g": 52.9, "fat_100g": 0, "proteins_100g": 9.41, "salt_100g": 0.0956, "sodium_100g": 0.0382, "sugars_100g": 3.53}}`. Differences from the product API the existing parser handles:
- `brands` is a **JSON array**, not a comma string (the existing `off_product` does `p.get("brands").and_then(|x| x.as_str())`, so it would return empty brands on search hits). [VERIFIED: app/src/labels.rs:284]
- `serving_size` / `serving_quantity` were **absent on all 20 hits** of "whey protein" and on the "greek yogurt" sample, even though requested. Treat online search results as per 100 g; "Save to My Foods" stores serving "100 g" (UI-SPEC already specifies this fallback). `[ASSUMED]` for other queries: some hits may carry serving fields; handle both.
- `sodium_100g` is grams (x1000 for mg); kJ comes as `energy-kj_100g` here (the product-API code reads `energy_100g`); accept `energy-kcal_100g`, then `energy-kj_100g / 4.184`, then `energy_100g / 4.184`.
- The same product appears under codes with and without a leading zero (`00043963` and `0043963`; `110100300041` and `0110100300041`): dedupe by the code with leading zeros stripped.
- Bad data exists: one hit reported `energy-kcal_100g` 0.39 with 78.8 g protein. Apply the PITFALLS #13 sanity check (kcal within about 25% of 4P+4C+9F, macros per 100 g not above about 100); a failing product still lists, but "Save to My Foods" opens the prefilled form instead of saving directly.
- Use `ureq` `.query("q", text)` so the text is percent-encoded; cap the body (read at most about 2 MB), timeout about 8 s, host fixed to `search.openfoodfacts.org` and `world.openfoodfacts.org` (not user-supplied).
- **User-Agent (D-09):** `[VERIFIED: experiment]` `option_env!("TIFFIN_OFF_CONTACT")` is tracked by cargo: building with the variable set, then unset, then set again rebuilt each time and printed `owner@example.invalid` / `contact not set` accordingly. Header = `format!("Tiffin/{} ({})", APP_VERSION, contact)`; one `pub const`/fn in `foods::off`; switch `labels::open_food_facts` to it ([VERIFIED: app/src/labels.rs:241] `.set("User-Agent", "RecipeBox/0.1 (desktop recipe manager)")`). OFF documents the format as `AppName/Version (ContactEmail)`. [CITED: openfoodfacts.github.io/openfoodfacts-server/api/]
- **Rate limit.** OFF docs: 15 req/min/IP for product reads, **10 req/min/IP for search (`/api/v*/search`, `/cgi/search.pl`)**, limits apply per user when requests come directly from users, abuse can ban an IP, and "don't use it for a search-as-you-type feature". [CITED: openfoodfacts.github.io/openfoodfacts-server/api/] Search-a-licious (`search.openfoodfacts.org`) publishes **no** limit in its OpenAPI document or docs; it answered with no rate-limit headers. Design for 8 per rolling 60 s as the roadmap says, and treat any 429/503 as a hard stop. `[ASSUMED]` that Search-a-licious is no stricter than 10/min.
- **Limiter semantics (D-11):** sliding window of the last 8 send times; `allow()` returns `Ok` or `Err(wait_secs)` where wait = oldest + 60 - now (ceil). A 429/503 sets `blocked_until` (use `Retry-After` when present, else 60 s). The shell command returns a status enum, not `Err`, for expected states: `ok`, `empty`, `offline`, `slow`, `limited{retry_in}`. The webview counts down locally from `retry_in`; the command re-checks authoritatively (a disabled-looking button is not a guard). Limiter and cache live in Tauri-managed state registered with `.manage(...)` next to the existing `Mutex<AppState>` [VERIFIED: desktop/src-tauri/src/lib.rs:704] `.manage(Mutex::new(load_state(data_dir)))`; never inside `Shared`, never held across the request.
- Error mapping: `ureq::Error::Transport` with `ErrorKind::Dns` or `ConnectionFailed` -> `offline`; timeout, 5xx, bad JSON -> `slow`; 429 -> `limited`. Messages are the UI-SPEC status-line strings verbatim.
- **Cache (D-10):** `cache\off-products.json`, entries `{code, name, brands, per100: Nutrients, serving, serving_g, fetched, last_used}`, cap 5,000 by least recent `last_used`, written with `write_atomic`. Disposable: if it fails to parse, delete and start empty (do **not** quarantine; it is re-fetchable). Not in `BackupFile`, not in the sync folder. Cached rows are searched by the same scorer and tagged `Open Food Facts`. OFF images are never stored.
- Sends only the typed text (D-12). Do not log the query text or response bodies (PRIV-02 direction).

### Pattern 8: `foods::search` design (FOOD-01, 50 ms)
**Measured prototype** (scratch Rust project, release build, `strsim` 0.11, 18,538 names = existing S/F rows + 5,431 FNDDS + 5,757 CNF 2026): index build 58 ms including tokenizing; vocabulary 3,205 tokens (plural folding `s`/`ies`); per query 0.3-0.9 ms single-token, 1-4 ms for two-token typo queries (dominated by candidate map and sort, not by the vocabulary scan). All of these resolved to the intended tokens: "chiken brest", "grek yoghurt", "oatmeel", "banan" (prefix), "peanut buter", "brocoli". Dev builds in this repo set `opt-level = 1` and dependencies to 2, so expect a few times slower in `cargo test`, still well inside 50 ms.
- Index: tokenize with the same folding as `ingredients::match_key` (lowercase, non-alphanumeric split, `singular`) so the estimator and the search agree; `vocab: Vec<(String, Vec<u32>)>` postings; build once in a `OnceLock`, and warm it from a background thread at startup so the first keystroke is not the one that pays (UI-SPEC's "Getting the food list ready…" shows only if a search takes over 300 ms).
- Per query token: exact (1.0); prefix for the **last** token only, length >= 2 (0.85); fuzzy `damerau_levenshtein <= 1` for tokens of 4-7 chars and `<= 2` for 8+ (0.75 - 0.2*d); no fuzzy for tokens up to 3 chars. Add scores per food over query tokens, bonus when every token matched, bonus for tokens in the head (text before the first comma), bonus when the food's first token is a query token, and a precision term (`matched / food token count`).
- **Ranking is the open problem.** With this scorer, "chiken brest" and "chicken breast" both return chicken-breast foods in the first 8, but the first hits are "Chicken breast tenders, breaded, uncooked" and "Chicken breast, roll, oven-roasted" (ties at the same score), not the plain cut. Plan on tuning against a golden test: for each of about 15 queries (egg, banana, chicken breast, "chiken brest", rice, oats, whole milk, "peanut buter", tofu, greek yogurt, olive oil, lentils, cheddar, "brocoli", "oatmeel") assert that a named expected food (by name prefix) appears in the top 5 and that the typo query reaches the same food as the clean query within the top 10. Tie-break levers to try, in this order: prefer fewer comma segments, prefer source order (suggest F, S, C, N; `[ASSUMED]`, owner may prefer C above S as a Canadian user), penalize processed-food words only if the golden test needs it. My Foods get a small constant bonus so they win ties (D-03).
- The My Foods and OFF-cache lists are small: tokenize them on the fly per query, no index. Pass My Foods in as `&[MyFood]` (clone from `Shared` under the lock, drop the lock, then search). Do not read the existing `MY_FOODS` global (`set_my_foods`) for search; the architecture note says no new global state.
- Empty query returns My Foods alphabetical (UI-SPEC); cap results at 50.

### Pattern 9: `foods::portions` (FOOD-04, D-13 to D-15)
Unit ids and grams per unit (`g` per 1 unit): `g` = 1; `oz` = 28.349523125; `ml` = density g/ml (if known); `cup` = `ingredients::convert(1.0, "cup", "milliliter")` x density; `tbsp` likewise; `serving` = `serving_g`; `piece` = the piece weight(s). Sources of density: `DbFood.density` (the `ml=` portion, g per ml) [VERIFIED: app/src/nutrition.rs:27-28] `/// grams per millilitre, from the database's cup/tbsp/ml portions` `pub density: Option<f32>,`; My Foods: `serving_g / serving_ml` when `serving_ml > 0` (the estimator already does exactly this in `grams_mine`). Pieces: `DbFood.counts: Vec<(&str, f32)>` holds named counts; offer each as its own unit labelled "name (weight g)" (UI-SPEC) with `each`/`medium` first.
- The scraped count keys are noisy (`hot=49.0`, `bean=6.2`, `can=262.0` on a drained-beans food, `piece`, `each`). Add a clean-up in the build script (drop keys not in an allow-list of count words plus the food's own head noun) and a test that no unit label contains digits or is shorter than 3 characters.
- Order follows the Metric/US switch exactly as UI-SPEC section 4 lists it; changing unit keeps the weight constant (100 g -> 3.5 oz, 1 decimal); empty or 0 amount returns all-`None` nutrients and no weight line; negative amounts are rejected.
- Rounding for display (1 decimal for amounts and macros, whole kcal, whole mg sodium, trailing `.0` dropped) belongs in one Rust function used by the command, not in Svelte.
- Add one test (PITFALLS #7): for foods with density, recipe nutrition for "1 cup X" and `food_amount` for 1 cup agree.

### Anti-Patterns to Avoid
- **Copying `quarantine` / `read_library` for the journal.** Two copies drift; the library one is the proven one. Generalize.
- **`toISOString().slice(0, 10)` for the day key.** It is the UTC date.
- **Putting unknown-ness in the UI only** (`value || '–'`). A legitimate 0 g fiber would show as "–". The type must carry it.
- **Writing `null` for unknown.** An older build fails to parse it; omit the key.
- **Holding the `Shared` lock across `ureq`.** Clone, `spawn_blocking`, re-lock (the `take_inbox` / `sync_now` pattern).
- **Rate limiting only in the button.** The command must enforce it too.
- **Reusing `labels::off_product` for search hits** (array brands, absent serving fields, different energy key).
- **Adding a second food store for custom foods.** Locked: a custom food is a My Food.
- **Sending any diary data in the sync-folder backup copy.**

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| String edit distance | own Levenshtein | `strsim::damerau_levenshtein` | Transposition handling ("brest") is easy to get wrong |
| Atomic file writes, `.bak` rotation, damaged-file copy | new writers | `write_atomic`, generalized `quarantine`, the `written`/`copied` stamp gate | Already tested against power-cut, locked-file and "damaged never rotated into .bak" cases |
| Unit conversion (oz, cup, tbsp, ml) | a second conversion table | `ingredients::convert` and `measurement_kind` | Keeps recipe and food pages in agreement (cup = 236.588 ml) |
| Date validation | a date crate | `days_from_civil` / `civil_from_days` round trip | Already in `model.rs`; rejects impossible dates |
| URL query encoding | string concatenation | `ureq` `.query()` | Percent-encoding and no injection into the URL |
| Metric/US switch | new toggle | `Segmented.svelte` + `remembered`/`remember` | UI-SPEC and D-15 |
| Modal dialogs, focus trap | custom | `Dialog.svelte` (native `<dialog>`) | Project convention |
| Backup file format | a second backup file for the diary | extend `BackupFile` | "One file restores everything" |

**Key insight:** every hard part of this phase already has a tested sibling in the repo (library quarantine, atomic save, backup, unit conversion, OFF parsing). The risk is not missing a library; it is that the sibling is subtly different (CNF 2015 vs 2026, product API vs search hits, library vs month file), so each reuse needs a test that exercises the difference.

## Common Pitfalls

### Pitfall 1: Unknown flattened to 0 at four places
**What goes wrong:** the build writes `n.get("fib", 0.0)` (and sugar, sodium), the Rust loader does `parse().unwrap_or(0.0)`, `labels::off_product` fills 0.0, and `blankFood` seeds 0. The current TSV has fiber 0 on 6,281 rows, sugar 0 on 6,547, sodium 0 on 477 of 12,771, many of them unreported rather than zero.
**How to avoid:** blank in the TSV, `known` mask in `DbFood`, `Nutrients` in `MyFood`, `Option` in the OFF parser, undefined in the form. Tests: a food with no sugar row shows `None`; a real `0` stays `Some(0.0)`; a format-1 library with `fiber_g: 0.0` loads as `Some(0.0)`.
**Warning signs:** "0 g fiber" on foods like sauces; the UI showing "0" for a blank box after save.

### Pitfall 2: FNDDS silently builds to zero rows
**What goes wrong:** `want = {"1008": ...}` finds nothing in FNDDS (ids are 208/203/...); the script skips every food lacking p/f/c and prints "N foods written" with no error.
**How to avoid:** a per-source mapping table, and an assertion that each source contributed more than a minimum row count (Foundation >= 300, SR >= 7,000, CNF >= 5,500, FNDDS >= 5,000) and that no more than a few rows have zero energy.

### Pitfall 3: CNF 2026 portions 100x heavy
**What goes wrong:** keeping `grams = factor * 100.0` from the 2015 layout.
**How to avoid:** the 2026 column is grams. Test: whole milk "250 ml" yields density about 1.03 g/ml, not 103.

### Pitfall 4: Wrong "day" at night and at a DST boundary
See Pattern 4. **Warning signs:** a late dinner appearing on tomorrow's page; two 01:30 entries on fall-back day landing on different days.

### Pitfall 5: Damaged month file locks or poisons the wrong thing
**What goes wrong:** reusing `Store.problem` (locks the library) or letting the next save rotate the damaged bytes into `.bak`.
**How to avoid:** per-month problem state; quarantine before any write; never rotate an unreadable file; tests mirror `damaged_main_never_becomes_the_bak` and `repeated_starts_keep_one_damaged_copy` for a month file.

### Pitfall 6: Diary leaks into the sync folder
**What goes wrong:** `backup_now` writes a second full backup into `sync_folder` today. Once `BackupFile` carries the journal, that file would put diary and body data in OneDrive/Dropbox, contradicting PRIV-01 and the sentence UI-SPEC puts on screen.
**How to avoid:** the sync-folder call passes no journal; add the sentinel test. `list_backups` also scans the sync folder, so a library-only backup from there must still restore as "recipes only".

### Pitfall 7: Path traversal through month keys
**What goes wrong:** a hostile or corrupted backup with a month key like `../../x` becomes a file name on restore.
**How to avoid:** validate with the month regex before any join; same intent as the check in `restore_photos`.

### Pitfall 8: Old build re-saves a format-2 library
**What goes wrong:** unknown nutrients become 0 and piece fields vanish. **How to avoid:** the `LIBRARY_FORMAT` bump (Pattern 5), and update the two hard-coded `"format": 2` newer-file fixtures to 3 (`storage.rs:1167`, `lib.rs:865`) or the guard tests pass for the wrong reason.

### Pitfall 9: Search-as-you-type reaches the network
**How to avoid:** `off_search` is called only from the button and Ctrl+Enter; the typing path calls `search_foods` only. A test or review checklist item: no `off_*` invoke inside an `$effect` that depends on the query text.

### Pitfall 10: Out-of-order results
A slower older `search_foods` answer replacing a newer one. Use the project's `const mine = ++seq` guard.

### Pitfall 11: Windows temp-file extension collisions
`write_atomic` builds the temp name with `with_extension("tmp")`; `2026-11.json` -> `2026-11.tmp` is fine, but the month list must also ignore stray `.tmp` files left by a crash.

## Code Examples

### Month key and day validation (crate)
```rust
// Source: pattern built on model::days_from_civil / civil_from_days (app/src/model.rs:70, 80)
pub struct Day(String);
impl Day {
    pub fn parse(s: &str) -> Result<Day, String> {
        let ok = s.len() == 10 && s.as_bytes()[4] == b'-' && s.as_bytes()[7] == b'-' && s.bytes().enumerate().all(|(i, b)| i == 4 || i == 7 || b.is_ascii_digit());
        if ok {
            let (y, m, d) = (s[0..4].parse::<i32>().unwrap_or(0), s[5..7].parse::<u32>().unwrap_or(0), s[8..10].parse::<u32>().unwrap_or(0));
            if (1..=12).contains(&m) && (1..=31).contains(&d) && crate::model::civil_from_days(crate::model::days_from_civil(y, m, d)) == (y, m, d) {
                return Ok(Day(s.to_string()));
            }
        }
        Err(format!("\"{s}\" isn't a valid date (use YYYY-MM-DD)."))
    }
    pub fn month(&self) -> &str { &self.0[..7] }
}
/// Local calendar day for an instant, given the UTC offset in force at that instant (tests only need this).
pub fn local_day(utc_secs: i64, utc_offset_minutes: i32) -> Day { /* floor((utc + off*60) / 86400) -> civil_from_days -> format */ }
```

### Typo-tolerant token match (crate)
```rust
// Source: prototype measured this session; strsim 0.11 docs.rs
let max_d = if t.len() <= 3 { 0 } else if t.len() <= 7 { 1 } else { 2 };
let w = if v == t { 1.0 } else if is_last && t.len() >= 2 && v.starts_with(t) { 0.85 }
    else if max_d > 0 && v.len().abs_diff(t.len()) <= max_d && strsim::damerau_levenshtein(v, t) <= max_d { 0.75 - 0.2 * d as f32 } else { continue };
```

### OFF search call (crate)
```rust
// Source: ureq 2 API as used in app/src/labels.rs:231-248; endpoint verified live 2026-11-14
let agent = ureq::AgentBuilder::new().tls_connector(Arc::new(native_tls::TlsConnector::new().map_err(|e| e.to_string())?)).timeout(Duration::from_secs(8)).build();
let resp = agent.get("https://search.openfoodfacts.org/search")
    .set("User-Agent", &user_agent())
    .query("q", text).query("page_size", "20").query("langs", "en")
    .query("fields", "code,product_name,brands,serving_size,serving_quantity,nutriments")
    .call();
// brands: array of strings; nutriments keys: energy-kcal_100g | energy-kj_100g, proteins_100g, fat_100g, carbohydrates_100g, fiber_100g, sugars_100g, sodium_100g (g)
```

### Required crate tests (names are suggestions)
`day_23_30_files_on_the_local_day`, `day_across_dst_forward_and_back`, `parse_day_rejects_bad_dates`, `month_file_round_trip_and_bak`, `damaged_month_is_quarantined_not_rotated`, `newer_month_is_not_rewritten`, `journal_months_ignore_bak_tmp_and_damaged_names`, `old_backup_without_journal_restores_and_leaves_diary`, `restore_everything_copies_journal_first`, `backup_month_key_traversal_is_rejected`, `sync_folder_backup_has_no_journal`, `format1_library_loads_as_format2`, `my_food_zero_stays_zero_blank_stays_unknown`, `nutrients_sum_with_unknown_is_unknown`, `tsv_row_with_blank_sugar_is_unknown`, `search_golden_queries`, `typo_reaches_clean_query_food`, `portions_hide_unsupported_units`, `cnf_milk_250ml_density`, `off_hit_parse_array_brands_and_kj`, `off_dedupes_leading_zero_codes`, `limiter_allows_8_then_reports_wait`, `option_env_user_agent_fallback`.

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| CNF 2015: `FoodID`, `NutrientID`, `ConversionFactorValue` (multiple of 100 g), latin-1 | CNF 2026: `Food_Code`, `Nutrient_Code`, `Measure_Weight_Conversion` (grams), UTF-8 with BOM, 5,993 foods | CNF 2026 (dataset modified 2026-10-04) | Rewrite `cnf()` in the build script; remove `* 100` |
| Foundation energy `1008` | `2047` / `2048` Atwater (1008 on only 95 of 395 foods) | already in the script | keep the fallback chain |
| OFF v2 `/api/v2/search` and `/cgi/search.pl` | Search-a-licious `search.openfoodfacts.org/search` for full-text | OFF docs mark v2 deprecated and say full text is Search-a-licious | use the new endpoint; its limit is unpublished |
| FDC survey (FNDDS) keyed by FDC `id` in food_nutrient | keyed by nutrient *number* in `survey_food_csv_2024-10-31` | this release | per-source id map |

**Deprecated/outdated:**
- `FoodData_Central_foundation_food_csv_2026-10-29.zip`: incomplete on the server (no `food.csv`); use `2026-04-30`.
- The CNF 2015 online dataset is only an interim; the build must read 2026.

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | Search-a-licious is no stricter than OFF's documented 10 searches per minute (no limit is published for `search.openfoodfacts.org`) | Pattern 7 | Owner gets throttled earlier than the 8/min design; mitigated because 429/503 sets a hard stop |
| A2 | Bumping `LIBRARY_FORMAT` to 2 is acceptable: any other device or older exe will open the library read-only and refuse to sync until updated | Pattern 5 | If the owner still runs an older build on another PC against the same sync folder, that device is locked out of editing until updated |
| A3 | FNDDS rows (`N`) should be excluded from the recipe estimator's matching | Pattern 6 | If the owner wants recipes to match FNDDS foods, estimates change; if they are included by default, recipe totals may regress |
| A4 | Tie-break source order F, S, C, N | Pattern 8 | A Canadian owner may prefer Canada rows above SR rows; cheap to flip |
| A5 | Sliding window of 8 per 60 s (burst allowed) satisfies D-11 and "about 8 a minute" | Pattern 7 | If the owner expects an even spacing, switch to a 7.5 s minimum gap |
| A6 | Online hits will mostly lack serving fields (seen on 2 queries, 21 hits) | Pattern 7 | If many carry them, Save to My Foods can offer a real serving; code handles both |
| A7 | Journal snapshots every 6 h window, about 28 kept per month (from ARCHITECTURE.md; Claude's discretion) | Pattern 3 | Disk use only |
| A8 | Emit a backup `journal` section only when journal files exist | Pattern 3 | A backup of an empty diary cannot later offer "Everything" |
| A9 | OFF cache stores only opened products (D-10), not every search hit | Pattern 7 | If the owner wants every hit searchable offline, the cap needs raising |
| A10 | The ranking tie-break levers listed will be enough to put plain foods first; this needs the golden test to prove | Pattern 8 | Extra tuning time in 02-02 |

## Open Questions (RESOLVED)

1. **What is the OFF contact address?** RESOLVED: the owner gave the address (STATE.md, 2026-11-14); it is a crate constant used only for OFF requests (CONTEXT D-09 amended; plan 02-05).
   - What we know: D-09 reads it from `TIFFIN_OFF_CONTACT` at build time; without it the UA is `Tiffin/<version> (contact not set)`. Nothing in the repo may hold it. No address was invented in this research; test requests used `Tiffin-research/0.1 (contact not set)`.
   - What's unclear: the value. It must be set by the owner on their machine, ideally before the first release build. Open Food Facts documents the header as `AppName/Version (ContactEmail)`.
   - Recommendation: planner adds a non-blocking checklist note (a `checkpoint:human-action` at release time, not a code blocker), a test of both branches of the constant, and surfaces the "contact not set" state in the self-test or About text later.
2. **Bump `LIBRARY_FORMAT` to 2 now?** RESOLVED: yes (STATE.md, Phase 02 research decision; plan 02-01). Recommended (A2). Confirm the owner has no older exe against the same sync folder.
3. **Should FNDDS also feed recipe estimation?** RESOLVED: no (STATE.md; plan 02-03). Recommended no (A3).
4. **Piece list for database foods:** one unit per cleaned count key, or only the best one (`each`/`medium`)? UI-SPEC says "the piece as its name" (singular). Recommendation: list up to 4 cleaned keys. RESOLVED: up to 4 cleaned count keys, `each` and `medium` first (plan 02-04).
5. **Dedupe CNF rows that duplicate SR rows?** RESOLVED: no dedupe at build time; ties resolved by source order (plan 02-03). Recommended no at build time.

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| Rust / cargo | crate and shell tests | yes | cargo 1.99.1, rustc 1.99.1 | - |
| Python | `build_foods.py` (`python -I`) | yes | 3.14.4 | - |
| Node / npm | `npm run check`, Vite | yes | node v26.4.0, npm 11.17.0 | - |
| Network (FDC, open.canada.ca, OFF) | rebuilding the TSV, OFF tests | yes (this session) | - | Rebuild is offline-reproducible once archives are downloaded; OFF parsing tests use recorded JSON fixtures, never the live service |
| Source archives | TSV rebuild | downloadable | Foundation 2026-04-30 (3.8 MB), survey 2024-10-31 (3.3 MB), SR Legacy 2018-04 (6.1 MB), CNF 2026 (26.7 MB) | - |
| `TIFFIN_OFF_CONTACT` | UA contact | not set | - | UA falls back to "contact not set" |
| WebView2 | running the desktop app | assumed present (Phase 1 ran) | - | - |

**Missing dependencies with no fallback:** none.
**Missing dependencies with fallback:** `TIFFIN_OFF_CONTACT` (owner action).

## Validation Architecture

Skipped: `workflow.nyquist_validation` is `false` in `.planning/config.json`. The crate test list under Code Examples is the planner's test inventory; the framework is the built-in Rust harness (`cargo test` in `app/` and in `desktop/src-tauri/`), and the web side has only `npm run check` (svelte-check plus tsc).

## Security Domain

`security_enforcement` is on, ASVS level 1, block on high.

### Applicable ASVS Categories

| ASVS Category | Applies | Standard Control |
|---------------|---------|-----------------|
| V2 Authentication | no | single-user local app |
| V3 Session Management | no | - |
| V4 Access Control | no | - |
| V5 Input Validation | yes | `Day::parse`, month-key regex, backup `scope` enum, OFF response size cap and tolerant JSON parsing, numeric form limits (`min`, finite checks, reject NaN/negative/absurd grams) |
| V6 Cryptography | no | TLS comes from `native-tls`; no secrets stored. Diary data at rest is plaintext JSON by design this milestone (PRIV-04 delete-all and the data-stays-here promise are Phase 5/PRIV-01) |
| V12 Files and Resources | yes | month keys from backups validated before joining paths; atomic writes; quarantine copies verified |
| V13 API / outbound | yes | fixed https hosts, percent-encoded query, timeout, body cap, UA without personal data beyond the owner-set contact |

### Known Threat Patterns

| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Path traversal via a month key in a hostile `.recipebox` file | Tampering | strict `^\d{4}-(0[1-9]|1[0-2])$` check before every join; reject, do not sanitize |
| Diary data copied to a cloud-synced folder | Information disclosure | sync-folder backup is library-only; sentinel test (Pitfall 6) |
| Oversized or malformed OFF response | Denial of service | read-limit about 2 MB, `serde_json::Value` with per-field `get`, no `unwrap` |
| OFF request flood / IP ban | Denial of service | limiter enforced in the command, hard stop on 429/503 |
| Health data in logs | Information disclosure | no `println!`/log of query text, entries or responses |
| Damaged or newer journal overwritten | Tampering (self-inflicted) | quarantine-before-write, format guard |
| Untrusted archives in the build | Tampering | extract each archive into its own new empty dir; run `python -I`; record SHA-256 |

## Sources

### Primary (HIGH confidence)
- Downloaded and inspected this session: FDC Foundation 2026-04-30 and 2026-10-29, SR Legacy 2018-04, FNDDS survey 2024-10-31 (`food_nutrient.csv`, `food_portion.csv`, `nutrient.csv`, `wweia_food_category.csv`), CNF 2026 all-files zip (`Food_Name`, `Nutrient_Amount`, `Measure_Weight_Conversion`, `Measure_Name`, `Measure_Type`, `Nutrient_Name`, `CNF_Food_Group`, `Food_Source`); CKAN `package_show` for dataset `1b6139bd-ed7e-4043-bc28-ff00e10f3109` (licence `ca-ogl-lgo`)
- Live OFF Search-a-licious responses (queries "greek yogurt", "whey protein") and its `openapi.json`
- In-repo source read this session: `app/src/storage.rs`, `app/src/model.rs`, `app/src/nutrition.rs` (1-330, 796-935, 985-1010), `app/src/labels.rs` (205-320), `app/tools/build_foods.py`, `app/data/foods.tsv`, `desktop/src-tauri/src/lib.rs` (1-30, 300-420, 586-720), `desktop/src-tauri/src/settings.rs` (130-290, 350-400), `desktop/src/lib/api.ts`, `.planning/research/{ARCHITECTURE,PITFALLS,STACK}.md`
- Measured prototype (scratch Rust project, `strsim` 0.11): index and query timings; `option_env!` rebuild experiment
- https://openfoodfacts.github.io/openfoodfacts-server/api/ (rate limits, User-Agent, no search-as-you-type, ODbL)
- https://docs.rs/strsim/0.11.1/strsim/ (functions, MIT)
- https://svelte.dev/docs/svelte/bind (empty number input is `undefined`)

### Secondary (MEDIUM confidence)
- https://fdc.nal.usda.gov/download-datasets/ (release list; the summarizer's sizes disagreed with the real file sizes, so only file names were used) and a USDA licensing search (FDC data CC0 1.0 / public domain, asks for "FoodData Central" as source)
- https://www.canada.ca/en/health-canada/services/food-nutrition/healthy-eating/nutrient-data/nutrient-code-listing.html (CNF 2026: 5,993 foods, CSV relational files, 2015 online kept as interim)

### Tertiary (LOW confidence)
- Search results about Search-a-licious limits found no published figure; treated as unknown (A1)

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH, one new crate, verified clean.
- Data build mappings: HIGH, measured in the real archives; the new build script itself is not yet run end to end (row counts above are computed from the sources, not from a finished TSV).
- Architecture / storage: HIGH for reuse points (read in repo); MEDIUM for the exact backup/restore sequencing until tests exist.
- Search speed: HIGH. Search ranking quality: MEDIUM, needs the golden test.
- OFF behaviour: HIGH for response shape on the sampled queries; LOW for Search-a-licious limits.
- Pitfalls: HIGH.

**Research date:** 2026-11-14
**Valid until:** 2026-12-14 for dataset file names and OFF behaviour (FDC publishes Foundation twice a year and OFF changes without notice); the in-repo findings are valid until the files change.
