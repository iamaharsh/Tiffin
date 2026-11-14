# Codebase Concerns

**Analysis Date:** 2026-11-13

Scope: the classic egui app in `app/` (crate `recipe_box`), the Tauri + Svelte port in `desktop/` (`desktop/src-tauri/` and `desktop/src/`). The Tauri crate links the egui crate with `default-features = false` (`desktop/src-tauri/Cargo.toml`), so the storage, sync, import and nutrition code is shared by both apps. Concerns are ordered by severity within each section.

## Tech Debt

**Two front-ends write the same library file with no cross-app lock (highest risk):**
- Issue: The classic app registers itself as the running instance (`app/src/instance.rs` `listen()`, called from `app/src/main.rs:98`). The Tauri app only checks for it (`desktop/src-tauri/src/lib.rs:333`, `:553`, `settings.rs:128`, `importing.rs:278`) and never registers itself, because `instance::listen()` is not called anywhere under `desktop/`. A classic window open while the Tauri app is open is therefore not detected from the Tauri side, and the classic window is never told about the Tauri app.
- Files: `app/src/instance.rs`, `app/src/ui/mod.rs` (dirty save at `:1376`), `desktop/src-tauri/src/lib.rs` (`mutate_keeping_undo` at `:332`)
- Impact: The classic app holds the whole library in memory and rewrites `library.json` whenever `dirty` is set. Edits made through the Tauri app in the meantime are overwritten on the next classic save. The Tauri side reloads from disk before every change, which narrows the window but does not close it.
- Fix approach: Have the Tauri app call `instance::listen()` (or use a separate lock file) so both sides see each other, and make the classic app reload-and-merge (or refuse to save) when the file changed on disk since its last load. Compare `modified` stamps or a file hash before `store.save`.

**Corrupt library is silently replaced by sample data:**
- Issue: `Store::load()` (`app/src/storage.rs:79-92`) returns `None` when both `library.json` and `library.json.bak` fail to parse. The caller treats `None` as first run: it builds `model::sample_library` and marks the app dirty (`app/src/ui/mod.rs:286`, `:313`; `desktop/src-tauri/src/lib.rs:546-556`, which saves immediately). No warning is shown.
- Files: `app/src/storage.rs` (`load`, `write_atomic` at `:55-64`), `app/src/ui/mod.rs:283-313`, `desktop/src-tauri/src/lib.rs:545-557`
- Impact: The corrupt original survives only as `library.json.bak` after the first save. The second save copies the sample library into `.bak` (`write_atomic` copies `path` to `.bak` before each rename), and the corrupt data is gone.
- Fix approach: Distinguish "file missing" from "file unreadable". On unreadable, keep the damaged file under a timestamped name, show a blocking message, and do not save over it. Only treat a missing file as first run.

**Failed saves clear the dirty flag:**
- Issue: In the classic app, `update()` calls `store.save` when `dirty` is set, shows a toast on error, then sets `dirty = false` regardless (`app/src/ui/mod.rs:1373-1377`). The unsaved change is not retried until the next edit.
- Files: `app/src/ui/mod.rs:1372-1377`, `app/src/ui/mod.rs:780` (`sync_now` clears `dirty` too)
- Impact: A transient failure (file locked by OneDrive or Dropbox, disk full) leaves the in-memory library ahead of disk. If the app exits, the change is lost.
- Fix approach: Only clear `dirty` on success. Keep a retry flag and a visible "not saved" state in the status line.

**Sync merge resurrects deleted items and breaks cross-references:**
- Issue: Only recipes use tombstones (`app/src/storage.rs:410-435`). `merge_by` (`storage.rs:389-407`) for pantry, grocery lists, meals, menus and My Foods only adds or updates, so an item deleted on one device comes back from the other device's sync file. Separately, recipes pulled from the sync file are given fresh local ids (`r.id = next`), but `Meal.recipe_id` and `MenuEntry.recipe_id` (`app/src/model.rs:381`, `:391`) are local numeric ids, so meals and menus from the other device can point at a different recipe after a merge.
- Files: `app/src/storage.rs:389-407`, `app/src/storage.rs:410-460`, `app/src/model.rs:377-395`
- Impact: Deleted pantry, grocery, meal and menu entries reappear. Meal-plan and menu entries silently link to the wrong recipe.
- Fix approach: Key cross-references by recipe `uid` instead of `id`, or remap `recipe_id` through the uid when pulling. Add tombstones for every synced list, reusing the existing `tombstones` mechanism.

**Tombstones grow without bound:**
- Issue: Every deleted recipe adds `(uid, time)` to `Library.tombstones` (`app/src/model.rs:478`; written by `delete_forever` in `desktop/src-tauri/src/lib.rs:444-456` and by `app/src/importer.rs:910`). Nothing prunes the list; it is only read and merged.
- Files: `app/src/model.rs:478`, `app/src/storage.rs:410-420`, `desktop/src-tauri/src/lib.rs:444-456`
- Impact: The sync file and every backup and snapshot grow with each deletion ever made.
- Fix approach: Drop tombstones older than the longest interval a device can be offline (for example 180 days), and keep any tombstone newer than the oldest synced device.

**Sync conflicts depend on device clocks:**
- Issue: Recipe, pantry and list conflicts are resolved by comparing `modified` timestamps written from the local clock (`model::now_secs()`). The sync file is a single whole-library JSON file replaced by `write_atomic` (`storage.rs:463-495`), with no lock.
- Files: `app/src/storage.rs:389-495`, `desktop/src-tauri/src/settings.rs:116-134`
- Impact: A device with a fast clock wins every conflict. Two devices writing the sync file at about the same time race, and the later write drops the other device's changes.
- Fix approach: Record a per-device logical counter (or hybrid logical clock) alongside `modified`. Use a lock file in the sync folder before read-merge-write.

**Save durability: no fsync, and a silent fallback to an older copy:**
- Issue: `write_atomic` (`app/src/storage.rs:55-64`) writes to a temp file and renames it without `sync_all`, so a power loss after the rename can leave an empty or truncated file. `load()` falls back to `library.json.bak` without telling the user, which is the copy made before the previous save, so the last change is silently dropped.
- Files: `app/src/storage.rs:55-64`, `app/src/storage.rs:79-92`
- Impact: Data loss on crash, and quiet rollback to a stale copy when the main file is damaged.
- Fix approach: Call `File::sync_all` on the temp file before rename, and when the `.bak` copy is used, show a notice that the last change was not recovered.

**Blocking I/O on the UI thread in the classic app:**
- Issue: `sync_now` (`app/src/ui/mod.rs:777-785`) calls `storage::sync_folder` synchronously, which reads and writes the sync file and copies photos (`storage.rs:463-495`). The per-frame autosave (`ui/mod.rs:1372-1377`) also serializes the full library and copies it to `.bak` on the UI thread. Each `save` also takes a snapshot when more than `SNAPSHOT_MIN_GAP` has passed.
- Files: `app/src/ui/mod.rs:777-785`, `app/src/ui/mod.rs:1372-1377`, `app/src/storage.rs:95-105`
- Impact: The window freezes during sync over a slow or placeholder-backed cloud folder, and saves repeat on every dirty frame with no debounce.
- Fix approach: Run sync and backup on a worker thread (the Tauri side already does this with `spawn_blocking`) and debounce autosave, for example to one write per 500 ms of quiet.

**Every Tauri mutation reloads and reparses the whole library:**
- Issue: `mutate_keeping_undo` calls `st.store.load()` before every change (`desktop/src-tauri/src/lib.rs:336-339`), which reads and parses `library.json` (and takes a snapshot first if the stored version differs). The save then serializes it again.
- Files: `desktop/src-tauri/src/lib.rs:322-345`
- Impact: Cost grows with library size on every click, such as ticking an item off a grocery list. This is also the mechanism that narrows the cross-app race above.
- Fix approach: Keep the reload, but compare the file's mtime and length first and skip the parse when unchanged.

**Duplicated business logic across the two front-ends:**
- Issue: Grocery and pantry rules are implemented twice: `app/src/groceries.rs` and `desktop/src-tauri/src/grocery.rs`, and `app/src/ui/pantry.rs` with `desktop/src-tauri/src/pantry.rs`. Meal-plan logic is split the same way (`app/src/ui/meals.rs` with `desktop/src-tauri/src/meals.rs`, and `desktop/src-tauri/src/menus.rs` for menus). The `http(s)` checks are repeated in `app/src/inbox.rs:94`, `app/src/labels.rs:222`, `app/src/cooking.rs:105`, and `desktop/src-tauri/src/lib.rs:536`.
- Files: as listed
- Impact: Fixes must be applied twice, and behaviour can drift. The desktop copies are thin wrappers, so most divergence risk sits in the UI-layer code in `app/src/ui/`.
- Fix approach: Move shared rules into `app/src/` modules that do not depend on egui (the `default-features = false` build already excludes egui), and have both front-ends call them. Use the one `web_address` helper everywhere.

**Large files that mix concerns:**
- Issue: `app/src/ui/recipes.rs` (1726 lines), `app/src/ui/mod.rs` (1477), `app/src/ingredients.rs` (1439), `app/src/importer.rs` (1266), `app/src/nutrition.rs` (1133), `desktop/src-tauri/src/lib.rs` (753). `app/src/importer.rs` includes HTML parsing, fetching, cuisine guessing and test fixtures in one file.
- Files: as listed
- Impact: Hard to review changes. The importer's fetch path (see Security) is mixed in with parsing, so the risky code is hard to isolate.
- Fix approach: Split `importer.rs` into `fetch.rs` (network and curl fallback) and `parse.rs` (page to recipe). Split `ui/mod.rs` by dialog or panel.

**Global mutable state in the nutrition and ingredient modules:**
- Issue: `app/src/nutrition.rs:74-75` holds the food database in a `OnceLock` and the user's foods in a process-wide `RwLock<Vec<MyFood>>`, populated by `set_my_foods` from `storage::merge_libraries` and the app's load path. `app/src/ingredients.rs:205` caches the decimal separator in another `OnceLock`.
- Files: `app/src/nutrition.rs:74-75`, `app/src/storage.rs:437`, `app/src/ingredients.rs:205`
- Impact: Calculation depends on hidden state that the last `set_my_foods` call set. Tests that run in parallel can see each other's foods.
- Fix approach: Pass the My Foods list in as an argument to `nutrition::calculate`, or wrap it in a context value owned by the library.

## Known Bugs

**Restore photo name guard is weaker than the photo-serving guard:**
- Symptoms: `restore_photos` (`app/src/storage.rs:287-300`) rejects `/`, `\` and `..` only. On Windows a name such as `C:evil.jpg` makes `Path::join` replace the base directory, so the file is written outside the photos folder.
- Files: `app/src/storage.rs:287-300`. The stricter check is `safe_photo_name` in `desktop/src-tauri/src/lib.rs:541-543`.
- Trigger: Restore a backup file whose photo map has a drive-prefixed key. Backups are user-chosen files, so this needs a crafted backup.
- Workaround: None needed for normal use.

**Fixed temp file names for restores and OCR:**
- Symptoms: `desktop/src-tauri/src/settings.rs:215` writes `recipe-box-restore.recipebox` into the shared temp directory, and `app/src/labels.rs:395` writes `recipebox-ocr.ps1` there too. Two concurrent calls overwrite each other.
- Files: `desktop/src-tauri/src/settings.rs:204-230`, `app/src/labels.rs:395-405`
- Trigger: Two restores or two photo label scans at once.
- Workaround: None; rare in practice.

## Security Considerations

**Recipe-page image URLs go to `curl` unvalidated:**
- Risk: `importer::fetch_bytes` (`app/src/importer.rs:88-111`) passes the URL unchanged as an argument to `curl` after the in-process download fails. The caller is `app/src/ui/review.rs:478-484` (the classic app) and `desktop/src-tauri/src/importing.rs:232-237` (desktop). The URL is `og:image` or JSON-LD `image` from an imported web page, so it is attacker-controlled. Two problems follow:
  1. A value beginning with `-` is parsed by `curl` as an option (for example `-o` to write a file, or `-K` to read a config), because the command has no `--` separator.
  2. Only the desktop path checks the address with `web_address` (`importing.rs:232`); the classic path does not. `curl` also supports `file://`, which the in-process `ureq` download refuses, so a `file:///` image URL falls through to `curl` and reads local files.
- Files: `app/src/importer.rs:88-111`, `app/src/ui/review.rs:478-484`, `desktop/src-tauri/src/importing.rs:230-240`
- Current mitigation: The in-process download runs first. The desktop path requires `http(s)`.
- Recommendations: Require `http://` or `https://` in `fetch_bytes` itself, not in the callers. Put `--` before the URL, and add `--proto =http,https` and `--proto-redir =http,https` to every `curl` call (also in `fetch_with_system_curl`, `importer.rs:124`). Refuse hosts that resolve to private or loopback addresses if SSRF to the local network matters for your setup.

**Fallback `curl` for page downloads:**
- Risk: `fetch_with_system_curl` (`app/src/importer.rs:123-135`) runs any system `curl` on whatever URL the user pastes, after the in-process fetch fails. Its scheme is forced to `https://` when missing, which limits the risk, but there is no `--proto` restriction.
- Files: `app/src/importer.rs:114-135`
- Current mitigation: URL is prefixed with `https://` when it does not start with `http`.
- Recommendations: Add `--proto =http,https` and `--proto-redir =http,https`.

**PowerShell string quoting misses Unicode quotes:**
- Risk: `app/src/shortcut.rs:133` escapes only ASCII `'` by doubling it, then interpolates the path into a PowerShell script (`CreateShortcut('{}')`, `TargetPath='{}'`). PowerShell also accepts U+2018, U+2019, U+201A and U+201B as string delimiters. A Windows profile path that contains one of these (a user name, for example) can end the string and inject script. `app/src/shortcut.rs:189` (`Set-Clipboard -LiteralPath`) has the same weakness.
- Files: `app/src/shortcut.rs:76-90` (`powershell`), `:133-142`, `:189`
- Current mitigation: `-NoProfile -NonInteractive -Command` only; no elevation.
- Recommendations: Pass values as parameters (`-Command` with `$args`, or write a `.ps1` with `param()` as `labels.rs` does), or escape all four Unicode single-quote characters as well.

**OCR script runs with execution policy bypass from a fixed temp path:**
- Risk: `app/src/labels.rs:395-410` writes `recipebox-ocr.ps1` into the shared temp directory and runs it with `-ExecutionPolicy Bypass`. Another local process running as the same user could plant or replace the file in the gap between write and run.
- Files: `app/src/labels.rs:395-405`
- Current mitigation: The file is written and run in the same call.
- Recommendations: Use a per-run unique name (the `std::process::id()` pattern already used for the image file), or embed the script with `-EncodedCommand`.

**Single-instance token is not cryptographic:**
- Risk: `new_token()` (`app/src/instance.rs:20-25`) derives the token from a hashed `RandomState`, the clock and the process id. The token guards the localhost socket that accepts a second launch's arguments. Any process running as the same user can read the info file, so it is only a weak barrier.
- Files: `app/src/instance.rs:20-25`, `:59-70`
- Current mitigation: The socket binds to `127.0.0.1` only, and the info file lives in the user's data folder.
- Recommendations: Generate the token from `getrandom` or `rand::rngs::OsRng` if the socket ever carries more than file paths and URLs. Treat the info file as non-secret.

**Tauri capability and CSP are tight (positive note):**
- Risk: Low. `desktop/src-tauri/capabilities/default.json` grants only `core:default` (no fs, shell or http plugins), and the CSP in `desktop/src-tauri/tauri.conf.json` restricts `default-src` to `'self'`. `open_link` (`desktop/src-tauri/src/lib.rs:528-534`) validates `http(s)`, `open_folder` only takes a fixed set of names, and `rollback` / `restore_backup` only accept paths already in the known list.
- Files: `desktop/src-tauri/capabilities/default.json`, `desktop/src-tauri/tauri.conf.json`, `desktop/src-tauri/src/lib.rs:528-534`, `desktop/src-tauri/src/settings.rs:204-245`
- Recommendations: Keep this pattern. Route any new path-taking command through a known-list check, as `rollback` already does.

**`open_external` passes arbitrary strings to the OS opener in the classic app:**
- Risk: `app/src/cooking.rs:140-148` hands its argument to `explorer`, `open` or `xdg-open`. The callers in `app/src/ui/recipes.rs:633`, `:738`, `:1264`, `:1485` pass recipe source URLs, which are free text. Only `desktop/src-tauri/src/lib.rs:528` validates the scheme first. A `.exe` or file path stored as a source would be launched by `explorer`.
- Files: `app/src/cooking.rs:140-148`, `app/src/ui/recipes.rs` (listed lines), `app/src/shortcut.rs:175`
- Current mitigation: Only the desktop command checks `web_address`.
- Recommendations: Move the `http(s)` check into `open_external` so every caller is covered.

## Performance Bottlenecks

**Full-library rewrite on every change:**
- Problem: Each save serializes the whole library (`serde_json::to_string_pretty`, `app/src/storage.rs:95-105`), writes it, copies the previous file to `.bak`, and possibly writes a snapshot of the whole library to `history/`.
- Files: `app/src/storage.rs:55-105`, `app/src/storage.rs:107-130`
- Cause: One JSON file holds all recipes, nutrition and history.
- Improvement path: Debounce saves in the classic app; keep snapshots rate-limited (already done via `snapshot_unless_recent`), and consider a per-recipe layout if libraries grow into the thousands.

**Nutrition estimator reruns across all recipes on version change:**
- Problem: On startup after an estimator bump, every non-manual recipe is recalculated synchronously (`app/src/ui/mod.rs:296-306`).
- Files: `app/src/ui/mod.rs:296-306`, `app/src/nutrition.rs`
- Cause: `calculate` scans the food table for each ingredient.
- Improvement path: Run the recalculation on a worker and show progress, or compute lazily when a recipe is opened.

**Food database parsed on first use:**
- Problem: `app/src/nutrition.rs:83-100` parses the 1.3 MB `app/data/foods.tsv` into a token index the first time any nutrition value is needed.
- Files: `app/src/nutrition.rs:83-100`, `app/data/foods.tsv`
- Cause: `include_str!` embeds the data and `OnceLock` builds the index lazily on the first UI thread that asks.
- Improvement path: Warm it on a background thread at start-up. Acceptable as is for a desktop app.

## Fragile Areas

**Sync merge logic (`merge_libraries`):**
- Files: `app/src/storage.rs:410-460`
- Why fragile: Mixes tombstones (recipes only), name keys (pantry, grocery lists, menus, My Foods), tuple keys (meals) and numeric ids. Fixes in one part can break another.
- Safe modification: Add a unit test for each list type before changing it. Existing tests in `storage.rs` (`favorites_survive_sync_and_newest_wins`) cover recipes only.
- Test coverage: No test exercises deletion of pantry, meal or menu items across two libraries, or recipe-id remapping.

**Data path in `storage.rs` and both front-ends:**
- Files: `app/src/storage.rs:55-105`, `desktop/src-tauri/src/lib.rs:322-345`, `app/src/ui/mod.rs:283-313`
- Why fragile: The rules for "first run", "damaged file" and "save failed" are duplicated across the classic app and the Tauri app, and they disagree (the classic app saves sample data on first run; the Tauri app does the same, but only when `!instance::is_running()`).
- Safe modification: Change load and save behaviour in one shared function in `storage.rs`, and make both front-ends call it.
- Test coverage: No test covers a damaged `library.json` with a damaged `.bak`.

**Instance and sync files in the user's data and cloud folders:**
- Files: `app/src/instance.rs`, `app/src/storage.rs:463-495`
- Why fragile: Any change to the file names (`instance-<user>.txt`, `recipe-box-sync.json`, `library.json`) breaks the running-instance check or the sync of older devices.
- Safe modification: Keep the file names and the JSON shape stable, and version the sync file format before changing it.

**Cuisine guessing and import rules:**
- Files: `app/src/importer.rs:60-95`, `app/src/rules.rs`, `app/src/model.rs` (`guess_cuisine`)
- Why fragile: Import behaviour depends on hand-written rules and a cuisine list. Changes shift the categories of imported recipes silently.
- Safe modification: Extend the rule tests in `app/src/rules.rs` before editing rules.

## Scaling Limits

**Single JSON library file:**
- Current capacity: Not measured. Test data is small (`app/shots/demo-data/library.json`).
- Limit: Every save and every Tauri mutation reads and writes the full file. Rewrites grow with recipe count, photo-free text, nutrition, history and tombstones.
- Scaling path: Split history and tombstones into their own files, and move to a per-recipe store.

**Shared photo folder sync copies whole files:**
- Current capacity: Photos are stored as 1200 px JPEGs (`app/src/storage.rs:200-215`, `PHOTO_MAX_SIDE`).
- Limit: `sync_photos` (`app/src/storage.rs:305-318`) copies missing files only and never deletes, so the shared folder grows without bound.
- Scaling path: Delete photos that no recipe references, after a tombstone period.

**Backups embed photos as base64 in one JSON file:**
- Current capacity: `collect_photos` (`app/src/storage.rs:272-285`) base64-encodes every photo into the backup.
- Limit: Backup size is about 1.33 times the photo total, and the whole file is held in memory on read (`read_to_string`, `storage.rs:351-357`).
- Scaling path: Store photos as a zip inside the backup.

## Dependencies at Risk

**Native TLS and `ureq` 2:**
- Risk: The HTTP client stack is `ureq` 2 with `native-tls` (`app/Cargo.toml:29-30`). `ureq` 3 changed its API, and `native-tls` uses the platform TLS library.
- Impact: Upgrades will touch every fetch path (`importer.rs`, `labels.rs`).
- Migration plan: Keep `ureq` 2 until a security fix requires otherwise. Lock files exist (`app/Cargo.lock`, `desktop/src-tauri/Cargo.lock`, `desktop/package-lock.json`), so builds are reproducible.

**Caret-ranged frontend toolchain:**
- Risk: `desktop/package.json` pins `typescript ~6.0.3`, `vite ^8.3.6` and `svelte ^5.57.3`. Caret ranges (`^`) let minor updates in automatically; `typescript` is pinned with `~`.
- Impact: The `check` script and the Vite build could break on an automatic minor bump within the caret range.
- Migration plan: Rely on `package-lock.json` for installs; review the lock diff on each update.

## Missing Critical Features

**No recovery prompt for damaged libraries:**
- Problem: A damaged library is replaced with sample data (see Tech Debt).
- Blocks: Users cannot tell that their recipes are gone, or recover them from the damaged file.

**No conflict UI for sync:**
- Problem: Sync resolves conflicts silently by timestamp and reports only counts (`SyncReport`, `app/src/storage.rs:463-495`).
- Blocks: A user cannot see which edit was kept or undo a sync merge (`sync_folder` takes a snapshot before merging, but there is no UI that makes it obvious which snapshot to restore).

## Test Coverage Gaps

**Tauri frontend (`desktop/src/`):**
- What's not tested: All Svelte components and `desktop/src/lib/api.ts`. `desktop/package.json` has no test runner and no test script; only `check` (svelte-check and tsc) exists.
- Files: `desktop/src/lib/*.svelte`, `desktop/src/lib/timers.svelte.ts`, `desktop/src/lib/api.ts`
- Risk: Any change to a command signature in `desktop/src-tauri/src/*.rs` can break the page without a failing check.
- Priority: High

**Tauri commands:**
- What's not tested: Most commands in `desktop/src-tauri/src/` have no unit tests. Tests exist for `importing.rs` (1), `lib.rs` (5), `meals.rs` (1), `pantry.rs` (1). `grocery.rs`, `menus.rs` and `settings.rs` have none, and `restore_backup`, `rollback`, `sync_now` and `save_recipe` are untested.
- Files: `desktop/src-tauri/src/grocery.rs`, `desktop/src-tauri/src/menus.rs`, `desktop/src-tauri/src/settings.rs`, `desktop/src-tauri/src/lib.rs`
- Risk: Restore, rollback and sync are the paths that protect user data, and they run without a test.
- Priority: High

**Sync and merge edge cases:**
- What's not tested: Deletion of pantry, grocery, meal or menu items across two libraries; recipe-id remapping for meals and menus; a damaged `library.json` with a damaged `.bak`; a second device writing the sync file during a merge.
- Files: `app/src/storage.rs` (test module at `:495+`)
- Risk: The defects described under Tech Debt would go unnoticed.
- Priority: High

**Classic UI:**
- What's not tested: Most of `app/src/ui/` (except `ui/groceries.rs`, 2 tests). `app/src/cooking.rs`, `app/src/health.rs`, `app/src/shortcut.rs` (1 test), `app/src/main.rs` and the `pantry` and `meals` modules have no tests.
- Files: `app/src/ui/*.rs`, `app/src/cooking.rs`, `app/src/health.rs`, `app/src/shortcut.rs`
- Risk: UI regressions are caught only by `app/src/selftest.rs` checks and manual screenshots.
- Priority: Medium

**Security-sensitive paths:**
- What's not tested: `fetch_bytes` and `fetch_with_system_curl` with `file://`, `-`-prefixed and private-network URLs; `open_external` with non-web targets; `restore_photos` with drive-prefixed names.
- Files: `app/src/importer.rs`, `app/src/cooking.rs`, `app/src/storage.rs:287-300`
- Risk: The defects under Security Considerations would go unnoticed.
- Priority: High

## Repository Hygiene

**No root `.gitignore`:**
- Problem: The repository root has no `.gitignore` (only `desktop/.gitignore` and `desktop/src-tauri/.gitignore` exist). Tool output and large files sit next to source: `build-activity.log` (about 260 KB), `feed.json`, `craft.json`, `usage.json` (token and cost metadata), `pinned/play.log`, `investigation.cany/`, and `Tiffin logo*.png` (about 3 MB). Local dependencies (`desktop/node_modules`) and build output (`desktop/dist`, `app/target`) also live in the tree.
- Files: repository root
- Impact: The next commit can include these files, and `usage.json` and `build-activity.log` expose local usage data.
- Fix approach: Add a root `.gitignore` for `target/`, `node_modules/`, `dist/`, `*.log` and the tool-output JSON files, and move design assets into `reference/` or `logo-concepts/`.

**Generated schemas are committed:**
- Problem: `desktop/src-tauri/gen/schemas/` (`acl-manifests.json`, `capabilities.json`, `desktop-schema.json`, `windows-schema.json`) is generated by the Tauri build and checked in.
- Files: `desktop/src-tauri/gen/schemas/`
- Impact: Merges of these files create noise and can conflict.
- Fix approach: Ignore `gen/` in `desktop/src-tauri/.gitignore` unless the schemas are needed for editor support.

---

*Concerns audit: 2026-11-13*
