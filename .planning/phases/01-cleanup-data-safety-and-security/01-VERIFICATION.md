---
phase: 01-cleanup-data-safety-and-security
verified: 2026-11-14T22:00:00Z
status: human_needed
score: 5/6 must-haves verified
covered_files:
  - .planning/phases/01-cleanup-data-safety-and-security/01-01-PLAN.md
  - .planning/phases/01-cleanup-data-safety-and-security/01-01-SUMMARY.md
  - .planning/phases/01-cleanup-data-safety-and-security/01-02-PLAN.md
  - .planning/phases/01-cleanup-data-safety-and-security/01-02-SUMMARY.md
  - .planning/phases/01-cleanup-data-safety-and-security/01-03-PLAN.md
  - .planning/phases/01-cleanup-data-safety-and-security/01-03-SUMMARY.md
  - .planning/phases/01-cleanup-data-safety-and-security/01-04-PLAN.md
  - .planning/phases/01-cleanup-data-safety-and-security/01-04-SUMMARY.md
  - .planning/phases/01-cleanup-data-safety-and-security/01-05-PLAN.md
  - .planning/phases/01-cleanup-data-safety-and-security/01-05-SUMMARY.md
  - .planning/phases/01-cleanup-data-safety-and-security/01-06-PLAN.md
  - .planning/phases/01-cleanup-data-safety-and-security/01-06-SUMMARY.md
  - .planning/phases/01-cleanup-data-safety-and-security/01-07-PLAN.md
  - .planning/phases/01-cleanup-data-safety-and-security/01-07-SUMMARY.md
  - .planning/phases/01-cleanup-data-safety-and-security/01-08-PLAN.md
  - .planning/phases/01-cleanup-data-safety-and-security/01-08-SUMMARY.md
  - app/src/importer.rs
  - app/src/labels.rs
  - app/src/storage.rs
  - desktop/src-tauri/src/lib.rs
  - desktop/src-tauri/src/settings.rs
covered_digest: "v4:sha256:ffe38aa52992ff8314eca187cd95d84d1a6c573b40431a5db4013c6ef2389116"
behavior_unverified: 1
overrides_applied: 0
re_verification:
  previous_status: gaps_found
  previous_score: 4/6
  gaps_closed:
    - "The user's library is never stripped by an older build: restore and rollback of a newer-format backup or snapshot (CR-01, truth 6)"
    - "A save over a library.json replaced by a newer file locks the store and shows the banner (WR-02, gap 2)"
  gaps_remaining: []
  regressions: []
behavior_unverified_items:
  - truth: "After cargo clean, a recipe sent by Claude through the inbox folder or --import arrives in the desktop app as a review (SC5)"
    test: "From PowerShell in desktop run npm.cmd run tauri dev. Save a recipe link as a .url file into Documents\\Recipe Box Inbox, and separately run recipe-box-desktop.exe --import <link or recipe json>."
    expected: "Within a few seconds a review for the recipe appears in the window. The inbox README names recipe-box-desktop.exe. The Desktop and Start-menu shortcut targets are recipe-box-desktop.exe if they were recipe_box.exe before."
    why_human: "The exe writes link-*.url into an isolated inbox and inbox parsing tests pass, but nothing automated exercises the running window picking the file up (take_inbox through the Svelte review screen) or the real shortcuts."
human_verification:
  - test: "Damaged and recovery dialogs in the real webview"
    expected: "With library.json truncated in a scratch data folder (--data-dir), the sidebar banner shows, the dialog names the kept copy's location, Restore the Newest Backup and Start an Empty Library work, focus stays in the dialog, and long paths wrap."
    why_human: "Real webview dialogs and keyboard flow; executors could not run them (01-01, 01-07)."
  - test: "Newer-version library banner, including the save-time lock added by 01-08"
    expected: "Copy a library into a scratch folder and start with --data-dir. While it is open, edit library.json to set format 2 and app_version 9.0.0. Favourite a recipe, then another. The first shows the read-only message, the second is refused straight away, the sidebar banner names 9.0.0, and library.json is unchanged with no library.json.bak made from it. Separately start on a library.json that already has format 2: recipes can be viewed, every edit is refused."
    why_human: "Visual banner and refusal message in the real window. This is the plan 01-08 task 3 human check, which the executor did not run."
  - test: "Real inbox and shortcut migration on first launch of the new exe"
    expected: "Old Recipe Box shortcuts that targeted recipe_box.exe now target recipe-box-desktop.exe; an exe started from target\\debug or target\\release must not repoint them (see WR-05)."
    why_human: "Touches the user's real shortcuts and Desktop folder."
  - test: "Label photo OCR through the UI with a path containing spaces and quotes"
    expected: "The nutrition numbers are read."
    why_human: "The crate tests ocr_reads_a_picture_whose_path_has_spaces_and_quotes and ocr_path_never_enters_the_script pass, but the end-to-end screen was not exercised."
---

# Phase 1: Cleanup, Data Safety and Security Verification Report

**Phase Goal:** The Tauri desktop app is the only front end. The user's library is never overwritten by sample data or stripped by an older build, and imported URLs cannot reach local files or act as curl options.
**Verified:** 2026-11-14
**Status:** human_needed
**Re-verification:** Yes, after gap closure plan 01-08

Both gaps from the first verification are closed in the code, and the tests that prove it pass. Nothing regressed. What remains is human-only: five items that need the real window, real shortcuts or the real inbox.

## Re-verification of the two gaps

Between the first verification (HEAD 0c43d71) and now, `git diff 0c43d71 HEAD` shows two source files changed: `app/src/storage.rs` and `desktop/src-tauri/src/settings.rs`. Everything else (importer, labels, lib.rs, the deletion of egui) is byte-identical to what the first verification checked, so the earlier evidence for truths 1 to 4 stands. I re-ran both crates' tests anyway.

**Gap 1 (CR-01), restore and rollback of a newer build's library: CLOSED.**
- `storage::ensure_not_newer` (storage.rs:513-518) returns `NEWER_BACKUP` when `lib.format > LIBRARY_FORMAT`.
- `restore_file` (settings.rs:233-246) calls `read_backup`, then `ensure_not_newer`, then `replace_library`. `rollback_to` (settings.rs:255-272) calls `load_snapshot`, then `ensure_not_newer`, then `replace_library`. In both, the refusal comes before `can_replace`, the "before restore" / "before rollback" snapshot, `restore_photos` and `save`.
- `read_backup` and `load_snapshot` are unchanged, so a newer backup is still listed and only refused on restore. The grep for `ensure_not_newer` inside `read_backup` finds nothing.
- Test `settings::tests::newer_backup_or_snapshot_is_refused_and_nothing_changes` (settings.rs:475-514) drives both paths twice. It asserts the exact `NEWER_BACKUP` error, `library.json` and `.bak` byte-identical, snapshot count only +1 (the planted file), no snapshot with reason "before restore" or "before rollback", recipe count unchanged, `problem` is None, and that a current-format backup still returns "Restored ...". It passes.
- The command signatures `restore_backup`, `rollback`, `start_empty` still take `tauri::State<Shared>`, so `api.ts` and the `invoke_handler` list are unaffected.

**Gap 2 (WR-02), save-time newer file does not lock: CLOSED.**
- The `Read::TooNew` arm in `Store::save` (storage.rs:410-415) now sets `self.problem = Some(Problem::TooNew { found, partial })` and `self.read_only = true` before returning `READ_ONLY`. `check_unlocked`, `can_replace` and the banner all read those fields.
- Test `storage::tests::newer_file_appearing_behind_our_back_is_not_overwritten` (storage.rs:1228-1248) asserts the problem value with "9.0.0", `read_only`, `check_unlocked` and `can_replace` both refuse, the banner contains "9.0.0", a second save is a no-op, `library.json` still equals the newer text, and no `.bak` exists. It passes.

**WR-01 (Start Empty on a healthy library): FIXED.** `empty_library` (settings.rs:280-290) refuses unless `Problem::Damaged`, checked inside the `replace_library` closure under the same lock as the swap. Test `start_empty_only_unlocks_a_damaged_library` covers the healthy refusal (bytes and recipe count unchanged) and the damaged success (a fresh `Store::load` returns `Loaded`). It passes.

**WR-03 (unreadable sync file overwritten): FIXED.** `sync_folder` (storage.rs:809-813) treats only `NotFound` as a first sync and returns `Can't read the sync file ...` for any other read error, before the newer-file check, the "before sync" snapshot and any write. Test `unreadable_sync_file_is_not_overwritten` (storage.rs:1251-1267) covers first sync, then invalid-UTF-8 content, checking bytes unchanged, recipe count 2 and no `.bak`. It passes.

## Goal Achievement

### Observable Truths

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | First run starts fresh; missing or damaged `library.json` with a good `.bak` recovers with a notice; a damaged file with no good backup is kept under a dated name, its location shown, and sample data is never saved over it | VERIFIED | Unchanged since the first verification (storage.rs `load`, `quarantine`; desktop `load_state`). Desktop tests `damaged_library_is_never_replaced_by_samples`, `recovery_unlocks_a_damaged_library`, `missing_library_gets_the_samples` and the app `load_*` tests pass in this run. |
| 2 | A library written by a newer version opens read-only with an explanation and is not re-saved; the data folder stays `%APPDATA%\RecipeBox\` | VERIFIED | Load path unchanged and tests pass (`newer_library_refuses_every_change`, `newer_sync_file_is_not_merged`). The save-time branch now locks too (gap 2 closed). |
| 3 | `file:///`, `ftp://`, a leading `-`, or a redirect to `file://` is refused; normal http/https pages and photos import; label photos with spaces or quotes read correctly | VERIFIED | `importer.rs`, `labels.rs` unchanged since the first verification. Full app suite (76 passed) includes the URL, curl-argument, redirect and OCR tests. |
| 4 | The egui app is gone: `app/` is a library with no egui, eframe or rfd; the classic banner and lock-out are gone; there is a root `.gitignore` | VERIFIED | `app/src` holds only logic modules (no `ui/`, `main.rs`, `instance.rs`). grep of `app/Cargo.toml` and `desktop/src-tauri/Cargo.toml` for egui, eframe, rfd finds nothing. |
| 5 | After `cargo clean`, a recipe sent through the inbox or `--import` still arrives in the desktop app; all tests pass, including the moved grocery tests | PRESENT_BEHAVIOR_UNVERIFIED | File arrival and tests verified earlier. The running window turning the dropped file into a review is not exercised by any test. Listed in `behavior_unverified_items`. |
| 6 | No path in this build re-saves a newer library's data without its newer fields (load, save, restore, rollback, sync) | VERIFIED | Restore and rollback guarded and tested (above). Save locks (above). Sync refuses a newer sync file (`newer_sync_file_is_not_merged`) and an unreadable one. Behavior-dependent invariant, so I required a passing behavioral test: the named tests above pass. |

**Score:** 5/6 truths verified (1 present, behavior-unverified, not counted)

### Deferred Items

None.

### Required Artifacts

| Artifact | Expected | Status | Details |
|----------|----------|--------|---------|
| `app/src/storage.rs` | `NEWER_BACKUP`, `ensure_not_newer`, save-time TooNew lock, unreadable-sync refusal | VERIFIED | All present, substantive, used by `settings.rs` and the tests. |
| `desktop/src-tauri/src/settings.rs` | `restore_file`, `rollback_to`, `empty_library` with guards, plus tests | VERIFIED | Wired from the three commands; guard precedes `replace_library`. |
| `app/src/importer.rs`, `labels.rs`, `inbox.rs`, `shortcut.rs`, `groceries.rs`, `.gitignore` | As in the first verification | VERIFIED | Unchanged since then. |
| `app/src/ui/`, `main.rs`, `instance.rs` | Deleted | VERIFIED | Absent. |

### Key Link Verification

| From | To | Via | Status | Details |
|------|----|-----|--------|---------|
| `restore_file` | `storage::ensure_not_newer` | direct call after `read_backup`, before `replace_library` | WIRED | settings.rs:235 |
| `rollback_to` | `storage::ensure_not_newer` | direct call after `load_snapshot`, before `replace_library` | WIRED | settings.rs:261 |
| `Store::save` | `check_unlocked` / banner | sets `problem` and `read_only` | WIRED | storage.rs:412-413 |
| `empty_library` | `Problem::Damaged` | check inside the `replace_library` closure | WIRED | settings.rs:283 |
| `restore_backup`, `rollback`, `start_empty` | the private fns | one-line wrappers, same names and arguments | WIRED | settings.rs:229, 251, 277 |
| `load_state`, `mutate`, `replace_library`, `fetch`, `ocr_command` | as before | unchanged | WIRED | Files unchanged since the first verification. |

### Data-Flow Trace (Level 4)

| Artifact | Data Variable | Source | Produces Real Data | Status |
|----------|---------------|--------|--------------------|--------|
| Sidebar locked banner | `ov.locked` | `Problem::banner()` from `Store.problem`, now also set by `save` | Yes | FLOWING (the save-time branch now feeds it) |
| Recovery dialog | `Notice` | `Store::take_notice` through `pending_notice` | Yes | FLOWING |

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
|----------|---------|--------|--------|
| App crate tests | `cargo test --lib` in `app/` | 76 passed, 0 failed, 2 ignored (ignored before this plan too) | PASS |
| Desktop tests | `cargo test --lib` in `desktop/src-tauri` | 17 passed, 0 failed, including both new `settings::tests` | PASS |
| Newer backup and snapshot refused, nothing changes | `settings::tests::newer_backup_or_snapshot_is_refused_and_nothing_changes` | ok | PASS |
| Save-time lock | `storage::tests::newer_file_appearing_behind_our_back_is_not_overwritten` | ok (in the 76) | PASS |
| `npm run check`, `--self-test`, `--import` | not re-run | Source untouched since the first verification except the two Rust files | SKIPPED |

### Probe Execution

Step 7c: SKIPPED (no probe scripts declared; `scripts/` does not exist).

### Requirements Coverage

All 13 IDs are claimed by plan frontmatter. No orphaned requirement maps to Phase 1.

| Requirement | Source Plan | Status | Evidence |
|-------------|-------------|--------|----------|
| CLEAN-01 | 01-05, 01-06 | SATISFIED | `app/` is library-only; no egui, eframe or rfd |
| CLEAN-02 | 01-04 | SATISFIED | No coexistence code |
| CLEAN-03 | 01-04, 01-06, 01-07 | SATISFIED (file arrival) / NEEDS HUMAN (window pickup; the `recipe-box` skill lives outside the repo) | `behavior_unverified_items` |
| CLEAN-04 | 01-05, 01-06 | SATISFIED | 76 + 17 tests pass; grocery tests present |
| CLEAN-05 | 01-01 | SATISFIED | Root `.gitignore` |
| SAFE-01 | 01-01 | SATISFIED | Load tests |
| SAFE-02 | 01-01, 01-08 | SATISFIED | Quarantine and no-samples-over-damage (01-01); now also a healthy library cannot be emptied and an unreadable sync file is never overwritten (01-08). The executor's Complete mark is CONFIRMED. |
| SAFE-03 | 01-01 | SATISFIED | `damaged_main_never_becomes_the_bak` and related |
| SAFE-04 | 01-02, 01-08 | SATISFIED | Load, save, restore, rollback and sync all refuse a newer library and change nothing. The executor's Complete mark is CONFIRMED, with the caveat that the banner on the save-time path is only proven by unit test, not in the real window (human item 2). |
| SAFE-05 | 01-01 | SATISFIED | `DATA_FOLDER = "RecipeBox"` |
| SEC-01 | 01-03 | SATISFIED | `check_web_url` in `download()` |
| SEC-02 | 01-03 | SATISFIED | `curl_args` ordering and flags |
| SEC-03 | 01-03 | SATISFIED | environment variable, tests |

**Traceability bookkeeping is inconsistent.** REQUIREMENTS.md marks only SAFE-02 and SAFE-04 as `[x]` / Complete. The other 11 are still `[ ]` / "Gaps Found" because 0c43d71 reverted them after the first verification, and nothing set them back. By the code, all 13 are satisfied; CLEAN-03 carries the human pickup check. Mark the other 11 Complete once the human items are signed off (or now, at the orchestrator's discretion).

### Anti-Patterns Found

No `TBD`, `FIXME` or `XXX` in the two files changed by 01-08. Open items from `01-REVIEW-DISPOSITION.md` (WR-04, WR-05, WR-06, IN-01 to IN-07) were not touched and none blocks a goal clause:

| File | Item | Severity | Impact |
|------|------|----------|--------|
| desktop/src-tauri/src/lib.rs | WR-04 release build prints nothing for `--self-test` / `--import` | WARNING | Exit code still works |
| desktop/src-tauri/src/lib.rs, app/src/shortcut.rs | WR-05 shortcut repoint follows dev builds | WARNING | Real shortcuts can point at `target\debug` (human item 3 watches for it) |
| desktop/src-tauri/src/lib.rs | WR-06 estimator refresh runs even if its snapshot failed | WARNING | Saved nutrition numbers can change without a recoverable copy |
| app/src/storage.rs | IN-05 a newer backup that no longer parses into `Library` gets "isn't a backup" | INFO | Still refused and nothing overwritten; message misleading |
| app/src/storage.rs, settings.rs | IN-06 the guard is opt-in at two call sites | INFO | A future restore path must call it |
| desktop/src-tauri/src/lib.rs | IN-07 the edit that triggers the save-time lock stays in memory | INFO | Disk is untouched; the in-memory view shows one rejected edit |

### Human Verification Required

Five items, listed in the frontmatter: the real-webview recovery dialogs, the newer-version banner including the new save-time lock, real inbox and shortcut migration, label-photo OCR through the UI, and the running window picking up an inbox or `--import` recipe. All are visual or touch the user's real machine, so none can be automated here.

### Gaps Summary

No code gaps remain. Gap 1 and gap 2 are closed with passing tests that check the files byte for byte, and I found no regressions. The phase is not yet `passed` only because of the human items above. WR-04, WR-05, WR-06 and IN-01 to IN-07 stay open by the user's choice and do not block the phase goal.

---

_Verified: 2026-11-14_
_Verifier: Claude (gsd-verifier)_
