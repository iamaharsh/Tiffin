---
phase: 01-cleanup-data-safety-and-security
reviewed: 2026-11-14T00:00:00Z
depth: standard
files_reviewed: 2
files_reviewed_list:
  - app/src/storage.rs
  - desktop/src-tauri/src/settings.rs
findings:
  critical: 0
  warning: 3
  info: 7
  total: 10
  necessity: 0
status: issues_found
---

# Phase 1: Code Review Report

**Reviewed:** 2026-11-14
**Depth:** standard
**Files Reviewed:** 2
**Status:** issues_found

## Summary

Reviewed `git diff a0ab802 HEAD` for `app/src/storage.rs` and `desktop/src-tauri/src/settings.rs`, plus the surrounding code those changes call (`replace_library`, `mutate`, `can_replace`, `read_library`, `too_new`). `cargo test --lib --no-default-features storage` in `app/` passes (22 passed, 1 ignored). I did not run the desktop crate tests.

**Resolved by this change (verified in code):**
- **CR-01 resolved.** `restore_file` (`settings.rs:234-235`) and `rollback_to` (`settings.rs:260-261`) call `storage::ensure_not_newer` before `replace_library`, so nothing is snapshotted, swapped or saved. `Library` is `#[serde(default)]` at struct level, so an old backup with no `format` reads as the current format and still restores. The new test checks the main file, `.bak`, snapshot list, in-memory library and `problem` are unchanged. `read_backup` still lists newer backups, as the prior review asked.
- **WR-01 resolved.** `empty_library` checks for `Problem::Damaged` inside the `replace_library` closure, under the same lock as the swap. A refusal returns before `clear_damage`/`save`, so nothing changes.
- **WR-02 resolved.** `Store::save` (`storage.rs:410-415`) now sets `problem` and `read_only` when it finds a newer file behind its back. Later changes are refused by `check_unlocked`, `can_replace` refuses, and the banner text is available.
- **WR-03 resolved.** `sync_folder` (`storage.rs:809-813`) treats only `NotFound` as a first sync. Any other read error returns before the snapshot, the merge and the write. The new test uses invalid UTF-8 and confirms the shared file is byte-identical and no `.bak` appears.

No new Critical findings. The three open warnings and four of the infos are carried over from the prior review and are in files outside this change's scope. I re-checked by grep that they still apply: none of those files changed since the diff base. The remaining three infos are new and small.

## Warnings

### WR-04: Release builds print nothing for `--self-test` or `--import`, which the README promises (still open)

**File:** `desktop/src-tauri/src/lib.rs:656-673`, `desktop/src-tauri/src/main.rs:2`, `desktop/README.md`
**Issue:** `main.rs` sets `windows_subsystem = "windows"` for release builds. The `--self-test` results, the `--import` confirmation, and the "Couldn't send" and usage errors all go to `println!`/`eprintln!`. A GUI-subsystem process has no console, so those writes are dropped. The exit code still works, but the only visible output (which check failed) is lost.
**Fix:** At the top of `run()`, when either flag is present, attach to the parent console on Windows (`AttachConsole(ATTACH_PARENT_PROCESS)`). Alternatively write the results to a file under the data folder and have the README say so.

### WR-05: The shortcut repoint follows whatever exe is running, including dev builds, and runs on every start (still open)

**File:** `desktop/src-tauri/src/lib.rs:689`, `app/src/shortcut.rs:60-90`
**Issue:** `repoint_old_shortcuts(&current_exe())` runs on every launch. A `tauri dev` or `cargo run` while an old shortcut still points at `recipe_box.exe` repoints the user's real Desktop and Start-menu shortcuts to `target\debug\recipe-box-desktop.exe`, which breaks when the build is cleaned. Each start also spawns several PowerShell processes that do nothing after the first successful repoint.
**Fix:** Skip the repoint when `cfg!(debug_assertions)` is true or the exe path is under a `target` folder. Optionally record "done" in settings so it runs once.

### WR-06: The estimator refresh overwrites saved nutrition even when its safety snapshot failed (still open)

**File:** `desktop/src-tauri/src/lib.rs:605`
**Issue:** `let _ = store.snapshot(&lib, "before updating nutrition estimates")` ignores failure (disk full, folder locked). The loop that replaces every non-edited `r.nutrition` runs anyway and the result is saved. The old numbers then survive only in `.bak`, which the next save overwrites. `snapshot` names its file `snapshot-{t}.json`, so a second snapshot in the same second (for example after `after_load`'s "before update from X") replaces the first.
**Fix:** Recalculate only when the snapshot succeeded or `first_run` is true:
```rust
let safe = first_run || store.snapshot(&lib, "before updating nutrition estimates").is_ok();
```
Make the snapshot file name unique, for example append a counter when the file exists.

## Info

### IN-01: A data folder with history but no `library.json` or `.bak` loads the sample library (still open)

**File:** `app/src/storage.rs:382`, `desktop/src-tauri/src/lib.rs:589-592`
**Issue:** `Missing` means "first run", and the shell writes `sample_library` to `library.json`. If both files are gone but `history/` still holds snapshots, the app presents samples and saves them. The snapshots are not touched, but the user gets no hint they exist.
**Fix:** Treat `Missing` plus a non-empty `history/` as a notice offering "Restore the newest version", or reuse the `Damaged` path.

### IN-02: Restore from a picked file uses a fixed temp file name and never deletes it (still open)

**File:** `desktop/src-tauri/src/settings.rs:222-226`
**Issue:** The picked file's text goes to `%TEMP%\recipe-box-restore.recipebox`, a predictable name, and stays there after both success and refusal (the newer-backup refusal added here leaves it too). It can hold the whole library plus photos. It is also an unneeded round trip.
**Fix:** Add `storage::parse_backup(&str)` that `read_backup` calls, and pass the text straight in.

### IN-03: `is_local` does not cover address forms that embed IPv4 (still open)

**File:** `app/src/importer.rs:150-163`
**Issue:** `to_ipv4()` handles IPv4-mapped and compatible addresses. It misses NAT64 `64:ff9b::/96` and 6to4 `2002::/16`, and the IPv4 ranges `192.0.0.0/24`, `198.18.0.0/15`, `224.0.0.0/4`. Exploiting this needs a network that translates those addresses, so the risk is low.
**Fix:** Extract the embedded IPv4 from those prefixes and test it with `is_local`. Treat multicast and `240/4` as local.

### IN-04: Leftovers (still open)

**File:** `app/Cargo.toml:14`, `app/src/importer.rs`, `desktop/src-tauri/src/settings.rs:238-241`
**Issue:** The `image` feature `"ico"` was needed only by the removed `write_icon`. When `restore_file` runs in the damaged state, `st.lib.settings.device_name` is the placeholder default, so the restore resets the device name even though the comment says "this device keeps its name". `rollback_to` already handles this case (it keeps the snapshot's own settings); `restore_file` does not.
**Fix:** Drop `"ico"` from the feature list. In `restore_file`, keep the backup's `device_name` when the problem is `Damaged`, as `rollback_to` does.

### IN-05: A newer backup that no longer parses into `Library` gets a misleading refusal

**File:** `app/src/storage.rs:507-519` and `:685-692`
**Issue:** `ensure_not_newer` only sees backups that already deserialized. `read_library` reads a small `Header` first so a newer file is recognised even when the rest does not parse. `read_backup` and `load_snapshot` have no such step. If a future build changes a field's type, `read_backup` says "This file isn't a Recipe Box backup." and `load_snapshot` returns a raw serde message (for example "invalid type: ..."). Nothing is overwritten, but the user is told the file is not a backup instead of "update the app". The snapshot is also dropped from `snapshots()`, so rollback says it "isn't in Version History any more".
**Fix:** In `read_backup`, on a parse failure, probe `serde_json::from_str::<{ library: Header }>` and return `NEWER_BACKUP` when the header's `format` is above `LIBRARY_FORMAT`. Wrap the `load_snapshot` error in a sentence the same way.

### IN-06: The newer-version guard is opt-in at two call sites

**File:** `app/src/storage.rs:513-519`, `desktop/src-tauri/src/settings.rs:235` and `:261`
**Issue:** `read_backup` and `load_snapshot` still return a stripped-fields `Library` that anything can restore. Today there are exactly two restore paths and both call `ensure_not_newer`, so it works. The next restore path (for example a web build, per the project constraints) must remember to add the call. The test covers only these two.
**Fix:** Add `storage::read_restorable_backup` and `storage::load_restorable_snapshot` that include the check, and use those in the restore paths. Keep the plain readers for listing.

### IN-07: The edit that triggers the save-time lock stays in memory

**File:** `app/src/storage.rs:410-415`, `desktop/src-tauri/src/lib.rs:360-367`
**Issue:** `mutate_keeping_undo` runs the change closure and then calls `save`. When `save` finds a newer file and locks the store, the closure's change is already applied to `st.lib` and is not reverted. After the lock, the in-memory library is the old library plus that one rejected edit, and the banner says "you can look" at a library that is not the newer file on disk. Nothing is lost on disk, and the user got `READ_ONLY` for that call. The next refresh will still show the rejected edit as if it had been kept. Any save error does this, so it is not new, but the lock makes the first failing edit the only one that sticks.
**Fix:** Snapshot the library before the closure and restore it on a `save` error in `mutate_keeping_undo`, or reload from disk when the store reports a lock after a save.

---

_Reviewed: 2026-11-14_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_
