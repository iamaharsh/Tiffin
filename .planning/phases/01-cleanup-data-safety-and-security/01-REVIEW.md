---
phase: 01-cleanup-data-safety-and-security
reviewed: 2026-11-14T00:00:00Z
depth: standard
files_reviewed: 18
files_reviewed_list:
  - app/src/storage.rs
  - app/src/importer.rs
  - app/src/labels.rs
  - app/src/inbox.rs
  - app/src/shortcut.rs
  - app/src/groceries.rs
  - app/src/model.rs
  - app/src/lib.rs
  - app/Cargo.toml
  - app/Cargo.lock
  - desktop/src-tauri/Cargo.toml
  - desktop/src-tauri/src/lib.rs
  - desktop/src-tauri/src/importing.rs
  - desktop/src-tauri/src/settings.rs
  - desktop/src/App.svelte
  - desktop/src/lib/Sidebar.svelte
  - desktop/src/lib/api.ts
  - desktop/README.md
findings:
  critical: 1
  warning: 6
  info: 4
  total: 11
  necessity: 0
status: issues_found
---

# Phase 1: Code Review Report

**Reviewed:** 2026-11-14
**Depth:** standard
**Files Reviewed:** 18
**Status:** issues_found

## Summary

Reviewed the diff 36f867b..HEAD for each listed file. `cargo test --lib` in `app/` passes (75 passed, 2 ignored). I did not run the desktop crate tests or the Svelte checks.

The load, quarantine and save-gate design in `storage.rs` is sound. A damaged or too-new library file is never rotated into `.bak`, a copy is made and verified before any overwrite, and the tests cover the main paths.

The import hardening holds up on the points I traced:
- Validation happens in the shared `download()`.
- Every redirect hop is re-checked.
- The vetted address is pinned for both ureq (a resolver closure) and curl (`--resolve`).
- The curl argv ends with `--`, and `-q` comes first.
- The OCR path and the shortcut paths travel in environment variables.

**Known gap: confirmed.** `restore_backup` and `rollback` do not check the `format` of a backup or snapshot written by a newer build. Restoring one strips the newer fields and then locks the library read-only on the next start (CR-01).

The remaining findings are one unguarded destructive command, a too-new save refusal that never sets the lock, a sync-file read error that overwrites the shared file, a release build that loses `--self-test` and `--import` output, and a shortcut repoint that follows dev builds.

## Critical Issues

### CR-01: Restoring a backup or snapshot from a newer build strips its newer data, then locks the library read-only on the next start

**File:** `desktop/src-tauri/src/settings.rs:229-239` and `:250-259`, `app/src/storage.rs:500-504` and `:670-677`

**Issue:** `read_backup` and `load_snapshot` never look at `library.format`. A newer library's JSON usually still deserializes into `Library`, because serde ignores unknown fields. `Library.format` is a stored field (`model.rs:470`) and keeps the value from the file, for example 2. The restore then runs `st.lib = b.library.clone()`, and `replace_library` saves that. Two things go wrong.

1. Every field this build does not know is silently dropped. `app_version` is rewritten, so the result looks like a normal restore.
2. The saved file carries `format: 2` but holds the stripped data. On the next start `read_library` returns `TooNew { partial: false }`. The library opens read-only with the banner "saved by a newer version", and `can_replace` refuses `TooNew`, so there is no way out in the UI. The user's live library is now a stripped copy that cannot be edited.

This is easy to reach. `list_backups` includes the sync folder, so a second device on a newer build writes the backup. Version History snapshots from before a downgrade have the same problem. It is also the one flow where the "Restore the Newest Backup" button in the damaged dialog is offered automatically.

`sync_folder` already refuses a newer shared file by checking `too_new`, so the guard exists and only needs to reach these two paths.

**Fix:** Refuse before touching state. Check the parsed library's `format`, not the raw text, so the check also covers the backup wrapper:
```rust
// storage.rs
pub const NEWER_BACKUP: &str = "This was saved by a newer version of Recipe Box. Update the app to restore it; nothing was changed.";
pub fn ensure_not_newer(lib: &Library) -> Result<(), String> {
    if lib.format > LIBRARY_FORMAT { Err(NEWER_BACKUP.into()) } else { Ok(()) }
}
// settings.rs restore_backup: after read_backup
storage::ensure_not_newer(&b.library)?;
// settings.rs rollback: after load_snapshot
storage::ensure_not_newer(&old)?;
```
Do not put the check inside `read_backup`. `list_backups` uses it, and the newer backups should still be listed, just refused on restore. Also add a test with a `format: 2` backup that asserts the library file and `.bak` are unchanged.

## Warnings

### WR-01: `start_empty` can wipe a healthy library with no snapshot

**File:** `desktop/src-tauri/src/settings.rs:264-271`

**Issue:** `start_empty` calls `replace_library`, and `can_replace` returns `Ok` when there is no problem. Any invocation on a healthy library therefore sets `Library::default()` and saves it. No "before ..." snapshot is taken. Normally `snapshot` is skipped here because the store is read-only in the damaged state, but on a healthy library it is not skipped, and the command does not call it. The old library goes to `.bak` only. The next save rotates the empty library over `.bak`, so the data is gone. The UI only offers this button in the damaged dialog, but the Tauri command is registered globally. Nothing in the backend enforces the doc comment "after the damaged file has been kept".

**Fix:**
```rust
pub(crate) fn start_empty(state: tauri::State<Shared>) -> Result<String, String> {
    replace_library(&state, |st| {
        if !matches!(st.store.problem, Some(storage::Problem::Damaged { .. })) {
            return Err("Start Empty is only for a library that couldn't be read.".into());
        }
        st.lib = Library::default();
        settle(st);
        Ok("Started an empty library".into())
    })
}
```

### WR-02: A refused save over a newer file never sets the lock, so the app keeps accepting edits that cannot be saved

**File:** `app/src/storage.rs:408`

**Issue:** When `save` finds that another program replaced `library.json` with a newer-format file, it returns `Err(READ_ONLY)` but leaves `self.problem` as `None` and `read_only` as `false`. `mutate` runs the closure first, so the in-memory library changes. `save` then fails. Later changes go through the same cycle, each failing at save. The sidebar banner (`overview.locked`) never appears. Nothing flags that the open library is diverging from the disk, and the edits are lost on exit. `can_replace` also returns `Ok` here, so `restore_backup` can reach `save`, which refuses again.

**Fix:** On this branch call `self.too_new(lib_from_file_or_default, found, partial)` or at least set `self.problem = Some(Problem::TooNew { found, partial: false }); self.read_only = true;`, so every later change is refused up front by `check_unlocked` and the banner shows.

### WR-03: An unreadable shared sync file is treated as absent and overwritten

**File:** `app/src/storage.rs:793-811`

**Issue:** `fs::read_to_string(&path)` returns `Err` for more than `NotFound`. A locked file (OneDrive mid-write), a permission error, or invalid UTF-8 all fall into the `else` branch (`rep.pushed = lib.recipes.len()`). The code then runs `write_atomic(&path, ..., true)` and overwrites the shared file with this device's library. Other devices' newer edits that are only in that file are lost. The copy goes to `.bak` once, and the next sync overwrites that `.bak` with the replacement. Only `ErrorKind::NotFound` should mean "first sync".

**Fix:**
```rust
let shared_text = match fs::read_to_string(&path) {
    Ok(t) => Some(t),
    Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
    Err(e) => return Err(format!("Can't read the sync file ({e}); your library was not changed.")),
};
```

### WR-04: Release builds print nothing for `--self-test` or `--import`, which the README promises

**File:** `desktop/src-tauri/src/lib.rs:651-677`, `desktop/src-tauri/src/main.rs:2`, `desktop/README.md`

**Issue:** `main.rs` sets `windows_subsystem = "windows"` for release builds. The `--self-test` results, the `--import` confirmation, and the "Couldn't send" and usage errors all go to `println!` and `eprintln!`. A GUI-subsystem process has no console, so those writes are dropped silently. The README says the flags "print each one" and that a release check can use the exit code. The exit code still works, but the only visible output (which check failed) is lost. A user who runs `--import` from a terminal sees nothing, success or failure.

**Fix:** At the top of `run()`, when either flag is present, attach to the parent console on Windows (`AttachConsole(ATTACH_PARENT_PROCESS)` through `windows-sys` or `libc`). Alternatively write the results to a file under the data folder and print its path in the README. The README line must match whichever is chosen.

### WR-05: The shortcut repoint follows whatever exe is running, including dev builds, and runs on every start

**File:** `desktop/src-tauri/src/lib.rs:687-692`, `app/src/shortcut.rs:60-90`

**Issue:** `repoint_old_shortcuts(&current_exe())` runs on every launch. If a developer runs `tauri dev` or `cargo run` while an old shortcut still points at `recipe_box.exe`, the user's real Desktop and Start-menu shortcuts are repointed to `target\debug\recipe-box-desktop.exe`. That binary needs the Vite dev server and breaks when the build is cleaned. Each start also spawns up to four PowerShell processes (one for `desktop_dir`, one more for each existing shortcut). After the first successful repoint all of them do nothing.

**Fix:** Skip the repoint when `cfg!(debug_assertions)` is true or the exe path contains `target\debug` or `target\release`. Optionally record "done" in the settings so it runs once.

### WR-06: The estimator refresh overwrites saved nutrition even when its safety snapshot failed

**File:** `desktop/src-tauri/src/lib.rs:603-613`

**Issue:** `let _ = store.snapshot(&lib, "before updating nutrition estimates")` ignores failure (disk full, folder locked). The loop that replaces every non-edited `r.nutrition` runs anyway and the result is saved. The comment says the snapshot lets "the old numbers be brought back", but that guarantee does not hold when the snapshot fails. The old numbers then survive only in `.bak`, which the next save overwrites. When `after_load` has already taken a "before update from X" snapshot in the same second, the second call writes the same file name (`snapshot-{t}.json`) and replaces it.

**Fix:** Only recalculate when the snapshot succeeded, or when `first_run` is true:
```rust
let safe = first_run || store.snapshot(&lib, "before updating nutrition estimates").is_ok();
if safe { /* recalc and set estimates = true */ }
```
Make the snapshot file name unique, for example append a counter when the file exists.

## Info

### IN-01: A data folder with history but no `library.json` or `.bak` loads the sample library

**File:** `app/src/storage.rs:384`, `desktop/src-tauri/src/lib.rs:589-592`

**Issue:** `Missing` means "first run", and the shell writes `sample_library` to `library.json`. If a user deleted or lost both files but `history/` still holds snapshots, the app presents samples and saves them. The snapshots are not touched, but the user sees a fresh library with no hint that they exist.

**Fix:** Treat `Missing` plus a non-empty `history/` as a notice with a "Restore the newest version" choice, or reuse the `Damaged` path.

### IN-02: Restore from a picked file uses a fixed temp file name and never deletes it

**File:** `desktop/src-tauri/src/settings.rs:222-226`

**Issue:** The picked file's text is written to `%TEMP%\recipe-box-restore.recipebox`, a predictable name, and left behind. It can contain the whole library plus photos. It is also an unneeded round trip, because `read_backup` could parse the text directly.

**Fix:** Add `storage::parse_backup(&str)` and have `read_backup` call it. Pass the text straight in and drop the temp file.

### IN-03: `is_local` does not cover address forms that embed IPv4

**File:** `app/src/importer.rs:152-163`

**Issue:** `to_ipv4()` handles IPv4-mapped and IPv4-compatible addresses. It does not cover the NAT64 prefix `64:ff9b::/96` or 6to4 `2002::/16`, which can wrap `127.0.0.1` or `10.x`. It also does not cover the IPv4 ranges `192.0.0.0/24`, `198.18.0.0/15` and `224.0.0.0/4`. Exploiting this needs a network that translates those addresses, so the risk is low.

**Fix:** Extract the embedded IPv4 from those prefixes and test it with `is_local`, and treat multicast and `240/4` as local.

### IN-04: Leftovers

**File:** `app/Cargo.toml:15`, `app/src/importer.rs:321`

**Issue:** The `image` feature `"ico"` was needed only by the removed `write_icon`. Nothing else uses it (grep finds no `ico` users). `importer.rs` also has a double blank line after `fetch_bytes`. The restore in the damaged state resets `device_name` to the placeholder default, because `st.lib.settings.device_name` is the default there. The comment says "this device keeps its name".

**Fix:** Drop `"ico"` from the feature list and delete the extra blank line. In the damaged case keep the backup's `device_name`.

---

_Reviewed: 2026-11-14_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_
