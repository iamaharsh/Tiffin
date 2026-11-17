---
phase: 02-tracker-data-and-food-database
reviewed: 2026-11-17T00:00:00Z
depth: standard
files_reviewed: 36
files_reviewed_list:
  - app/src/cooking.rs
  - app/src/foods/mod.rs
  - app/src/foods/off.rs
  - app/src/groceries.rs
  - app/src/health.rs
  - app/src/importer.rs
  - app/src/inbox.rs
  - app/src/ingredients.rs
  - app/src/labels.rs
  - app/src/model.rs
  - app/src/nutrition.rs
  - app/src/selftest.rs
  - app/src/shortcut.rs
  - desktop/index.html
  - desktop/src-tauri/src/foods.rs
  - desktop/src-tauri/src/importing.rs
  - desktop/src-tauri/src/settings.rs
  - desktop/src-tauri/tauri.release.conf.json
  - desktop/src/App.svelte
  - desktop/src/lib/FoodForm.svelte
  - desktop/src/lib/FoodSearch.svelte
  - desktop/src/lib/FoodsPage.svelte
  - desktop/src/lib/GroceriesPage.svelte
  - desktop/src/lib/ImportPage.svelte
  - desktop/src/lib/OffEmailDialog.svelte
  - desktop/src/lib/PantryPage.svelte
  - desktop/src/lib/RecipeDetail.svelte
  - desktop/src/lib/Segmented.svelte
  - desktop/src/lib/UpdateBanner.svelte
  - desktop/src/lib/api.ts
  - desktop/src/lib/updates.svelte.ts
  - desktop/tools/build-ico.mjs
  - desktop/tools/check-versions.mjs
  - desktop/tools/data-manifest.mjs
  - desktop/tools/key-canva.mjs
  - desktop/tools/segmented-check.mjs
findings:
  critical: 1
  warning: 3
  info: 7
  total: 11
  necessity: 1
status: issues_found
---

# Phase 2: Code Review Report (incremental, since dd9d1a7)

**Reviewed:** 2026-11-17
**Depth:** standard
**Files Reviewed:** 36
**Status:** issues_found

## Summary

This pass covers the Tiffin rebrand, the contact-email-for-Open-Food-Facts change, the old-app and old-folder clean-up, the updater front end, the Segmented/sort controls, and the dev tools. I read the diffs from dd9d1a7 and the whole of each changed file, plus the callers in `lib.rs`, `storage.rs` and `update.rs` that these files depend on (those three are outside the file list; findings in them are marked).

What held up:

- **Email into a header.** `valid_email` refuses control characters, spaces, brackets, quotes and non-ASCII, and the search path sets `redirects(0)`. `user_agent` returns `None` instead of sending with a bad value. Both `off_search` and `label_lookup` read the email from the library, and the page never decides validity. The test list covers CR/LF and tab.
- **Old-app removal.** `old_install_dir` refuses quotes, control characters, relative paths, other file names, a folder without `recipe-box-desktop.exe`, the running program's folder, and anything inside the data folder. Only `uninstall.exe` and the then-empty folder are deleted, never recursively. Debug builds and `--data-dir` runs skip it.
- **Folder moves.** `move_folder` copies atomically, reads back, never overwrites, and deletes the source only after every file verified.
- **Library compatibility.** `Settings.off_email` is covered by `#[serde(default)]` and a test.
- **No leftovers.** No hard-coded owner email remains in code, and no Paprika or "original app" traces remain in the listed files.

One defect should be fixed before release: the updater's 10 s timeout also applies to the installer download (CR-01). The pill animation in `Segmented` is also cancelled by its own resize observer (WR-01).

## Critical Issues

### CR-01: The 10 s updater timeout also applies to the installer download, so installs fail on ordinary connections

**File:** `desktop/src-tauri/src/update.rs:52` (outside the file list; reached from `desktop/src/lib/updates.svelte.ts:61`)
**Issue:** `updater()` builds the updater with `.timeout(Duration::from_secs(10))`, and `install_update` uses that same updater for `update.download(...)`. In `tauri-plugin-updater` 2.14.1, `UpdaterBuilder::timeout` is documented as "the timeout of the update check and download requests" (`updater.rs:328`). It is stored on `Update` (`updater.rs:467`) and applied as `reqwest::ClientBuilder::timeout` in the download (`updater.rs:849-850`). reqwest's timeout covers the whole request, body included. Any installer that takes more than 10 s to download (an NSIS installer of several MB on a link below roughly 5-8 Mbps) fails. `reason()` then maps it to `NO_ANSWER` ("the update server didn't answer"), which sends the user to the wrong cause. The unit tests call `after_download` with a canned result, so they cannot see this. This is a deterministic logic fault, not a flaky one: the limit is right for the check and wrong for the download.
**Fix:** Keep the short timeout for the check only and build a second updater without one (or a generous one) for the download:
```rust
fn updater(app: &tauri::AppHandle, timeout: Option<Duration>) -> Result<Updater, String> {
    let mut b = app.updater_builder();
    if let Some(t) = timeout { b = b.timeout(t); }
    b.build().map_err(|e| reason(&e))
}
// check_update:   updater(&app, Some(Duration::from_secs(10)))
// install_update: updater(&app, Some(Duration::from_secs(600)))  // download included
```
Add a note in the code that the timeout covers the body, and map a download timeout to its own sentence ("the download took too long") instead of `NO_ANSWER`.

## Warnings

### WR-01: `Segmented`'s resize observer cancels the spring on every selection change

**File:** `desktop/src/lib/Segmented.svelte:33-40`
**Issue:** The `$effect` depends on `value`, so it re-runs on each change. Each run calls `measure(instant(...))` (a spring move), then creates a new `ResizeObserver` and calls `observe(root)`. A `ResizeObserver` always delivers one initial notification for a newly observed element with a non-zero size. That callback runs `measure(true)`, which calls `pill.set(target, { instant: true })` and snaps the pill to its end position. The slide lasts at most one frame, so the "slides to the new choice on a spring" behaviour that the file header promises is lost. Because `options` is often an array literal at the call site (`options={[0, 1, 2]}` in `App.svelte`, `PantryPage.svelte`), parent re-renders re-run the effect the same way. `segmented-check.mjs` renders on the server only, so it cannot catch this. I could not run the page; this follows from the ResizeObserver specification and the code.
**Fix:** Ignore the initial notification, and keep the observer out of the value-dependent effect:
```ts
let first = true;
const watch = new ResizeObserver(() => { if (first) { first = false; return; } measure(true); });
```
Better, move the observer into its own `$effect` that does not read `value`, so a selection change does not rebuild it.

### WR-02: A half-failed inbox move leaves the same files in both folders, and `take_waiting` imports both

**File:** `app/src/inbox.rs:28-35` (with `app/src/storage.rs` `move_folder`, outside the file list, and `desktop/src-tauri/src/lib.rs:716-720`)
**Issue:** `take_waiting` reads the new inbox and then the old one so nothing is stranded. `move_folder` copies every non-conflicting file, records a conflict, and then returns `Err` without deleting anything from the old folder. After such a failure, each recipe file exists in both folders, and `take_waiting` renames and imports both copies, so the user is asked to review each recipe twice. The same failure is permanent. A same-named file with different contents (typically `Imported/<name>`) fails the move on every launch, and `folder_not_moved` tells the user that "it will try again next time", which can never succeed without a manual step. The sentence names no file and gives no next step, and the persistent toast (`stay`) reappears on every launch. The inbox is the only Documents folder where both copies are read at once.
**Fix:** Have `take_waiting` skip an old-folder file that already exists with identical bytes in the new folder (or move that file to `Imported` without importing it). Change the `move_folder` conflict error to name the file and say what to do, for example "Tiffin Inbox already has a different 'x.json'. Rename or remove one of them." Do not promise a retry the code cannot deliver.

### WR-03: The barcode lookup follows redirects while carrying the contact email in the User-Agent

**File:** `app/src/labels.rs:240-247`
**Issue:** The online search sets `.redirects(0)` with the comment "the host is fixed and a search never needs one". `open_food_facts` builds its agent without that, so `ureq` follows up to five redirects and keeps the `User-Agent` header (now carrying the person's email) on each hop, including a hop to another host. The email dialog tells the user "Tiffin sends it only to Open Food Facts" (`OffEmailDialog.svelte:30`). The statement holds only while Open Food Facts never redirects off its own domain, and the two code paths disagree on the rule.
**Fix:**
```rust
let agent = ureq::AgentBuilder::new().tls_connector(Arc::new(tls)).timeout(Duration::from_secs(20)).redirects(0).build();
```
A 3xx will then fall into the `Couldn't reach Open Food Facts` branch. If OFF needs same-site redirects, re-send the header only to `*.openfoodfacts.org`.

## Info

### IN-01: The update gate misses several drafts, and "Try again" does nothing while one is open

**File:** `desktop/src/lib/updates.svelte.ts:21-35, 57-66`, `desktop/src/lib/UpdateBanner.svelte:47`
**Issue:** `holdsUnsaved` is called for the recipe editor, review queue, My Food form, nutrition edit, quick-add boxes, import boxes and the Settings fields. Not covered: the Pantry edit dialog (`PantryPage.svelte:240-243`), the Meals and Menus inputs, the Grocery dialogs, and running cooking timers (`timers.svelte.ts` keeps them in memory, so the restart drops them). Rust re-checks the flag after the download, but it only knows what the page told it. When a draft is open, `installUpdate` returns silently, so after a failed install the banner's "Try again" button does nothing and gives no hint why.
**Fix:** Call `holdsUnsaved` in `PantryPage` for `edit !== null`, and treat a running timer as holding. In `installUpdate`, set `update.reason` and `status = 'failed'` with the same sentence Rust uses ("an edit is still open") instead of returning silently.

### IN-02: `MOVED_FOLDERS` is read by position in three modules

**File:** `app/src/health.rs:13,27`, `app/src/inbox.rs:19,24`, `app/src/storage.rs:74,839`
**Issue:** `MOVED_FOLDERS[1]` means "tracker exports" and `[2]` means "inbox" only by convention. Reordering or inserting a row changes which folder gets written to, with no compile error and no test that fails. This is user-data routing.
**Fix:** Give each row a `pub const` (`BACKUPS`, `TRACKER_EXPORTS`, `INBOX`) or look it up by label, as `move_old_folder` already does.

### IN-03: Dead update settings and constant after the channel and remind-later removal

**File:** `app/src/model.rs:436-478`, `app/src/storage.rs:26`
**Issue:** `Info`, `Change` and the page no longer use `UpdateChannel`, `update_channel` or `update_remind_after`, and `UPDATE_REMIND_DAYS` has no reader (grep finds only its definition). The two `Settings` fields still have to stay readable so old libraries load, but nothing writes them.
**Fix:** Delete `UPDATE_REMIND_DAYS`. Mark the two fields `// kept so old libraries load; unused` and stop exposing `UpdateChannel`, or remove them if a library round trip is checked first.

### IN-04: Redundant `old.exists()` guard in `take_waiting`

**File:** `app/src/inbox.rs:31`
**Category:** necessity
**Issue:** The guarded state (a missing old inbox) already ends safely: `take_items` begins with `let Ok(rd) = fs::read_dir(dir) else { return out };`, which returns an empty list for a missing folder. The `exists()` check is a second, racy stat that adds nothing.
**Fix:** `out.extend(take_items(&old_inbox_dir()));`

### IN-05: The contact email is stored in `library.json`, so it travels with backups and the sync folder

**File:** `app/src/model.rs:461-462`, `desktop/src/lib/OffEmailDialog.svelte:30`
**Issue:** `Settings.off_email` is part of the library document. It is written into every `.recipebox` backup and into the user-chosen OneDrive or Dropbox sync folder, and it appears in a backup the person might share. The doc comment and the dialog say it is "sent only to Open Food Facts", which is true of requests but not of where it is stored.
**Fix:** Say so in the dialog ("kept in your library and backups"), or move it to a per-device setting outside `library.json`, as `device_name` may be.

### IN-06: A per-machine install leaves a persistent toast on every launch

**File:** `app/src/shortcut.rs:145-148`, `desktop/src/App.svelte:262-263`
**Issue:** When only `HKLM` has the old Uninstall key, `remove_old_recipe_box` returns `Err` on every launch (Tiffin does not ask for admin rights), and the page shows a toast that stays until dismissed. The user can follow the instruction once and the key stays, or the user ignores it and sees it forever. Also, `launch.join(' ')` is shown through `fail(..., stay)`, which immediately replaces any inbox note shown just before it in the same poll.
**Fix:** Remember that the notice was shown (a flag file beside the data, or a `Settings` field) and show it once. Show launch notes before inbox notes, or queue them.

### IN-07: Dev-tool edge cases

**File:** `desktop/tools/data-manifest.mjs:30,40`, `desktop/tools/key-canva.mjs:9,17,22,95`
**Issue:**
- `data-manifest.mjs snap` guards "never write inside the folder" with a case-sensitive `startsWith` on `resolve()` output. On Windows, `appdata\recipebox` against `APPDATA\RecipeBox` slips past, so the guard fails on the case that matters. Also `diff` filters `--allow` for changed files only, so a removed file under an allowed path (a pruned snapshot in `history/`) still exits 1, which the usage text does not say.
- `key-canva.mjs` imports `crc32` from `node:zlib`, which needs Node 22.2 or 20.15 or later, and says so nowhere. An unknown PNG filter byte becomes NaN and silently writes 0. An export with no keyed art makes `crop` build a negative-size image and throw a confusing `RangeError`. `over` silently drops pixels when the art is taller than the 1024 tile.
**Fix:** Compare lower-cased paths on `win32` in the guard, and either apply `--allow` to removals or document it. Add a one-line Node version note and a `throw` on a filter byte above 4 and on an empty crop.

---

_Reviewed: 2026-11-17_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_
