---
phase: 01-cleanup-data-safety-and-security
plan: 08
subsystem: data-safety
tags: [storage, restore, rollback, sync, read-only, rust, tauri]
status: complete

requires:
  - phase: 01-02
    provides: "Problem::TooNew, Store read_only lock, READ_ONLY refusal, banner"
  - phase: 01-04
    provides: "replace_library recovery path and the damaged-library dialog"
provides:
  - "storage::NEWER_BACKUP and storage::ensure_not_newer: a backup or snapshot from a newer build is refused before any state changes"
  - "Store::save locks the store (Problem::TooNew, read_only) when it finds a newer library.json"
  - "sync_folder refuses a sync file that exists but can't be read; only NotFound is a first sync"
  - "Start an Empty Library refused unless the library is damaged"
affects: []

actuals:
  tokens: 3300
  tasks: 3
  commits: 5
plan_head_before: f2353301cd3d6029f9680f077b47052ac3386225
plan_head_after: 450e15b889b149b2049bed37fe696d6340ef89ce

key-files:
  created: []
  modified:
    - app/src/storage.rs
    - desktop/src-tauri/src/settings.rs

key-decisions:
  - "ensure_not_newer checks the parsed Library.format (D-07) and lives in the two restore paths, not in read_backup, so a newer backup stays in the list and is refused only when restored"
  - "Start Empty is refused on a healthy library instead of snapshotting first; the check runs inside the replace_library closure under the AppState lock"
  - "An unreadable sync file is reported as Err, not inside SyncReport, because the UI drops the message of an Ok sync result"
  - "Each recovery command body moved into a private fn taking &Shared (restore_file, rollback_to, empty_library) as a test seam, since tauri::State can't be built without the tauri test feature; command names and arguments are unchanged"

requirements-completed: [SAFE-04, SAFE-02]

coverage:
  - id: D1
    description: "A backup from a newer build is refused on restore, twice in a row, with library.json, .bak, history and memory unchanged; newer backup stays listable; current backup still restores"
    requirement: SAFE-04
    verification:
      - kind: test
        ref: "desktop/src-tauri settings::tests::newer_backup_or_snapshot_is_refused_and_nothing_changes"
        status: pass
    human_judgment: false
  - id: D2
    description: "A Version History snapshot from a newer build is refused on rollback with nothing changed and no 'before rollback' snapshot"
    requirement: SAFE-04
    verification:
      - kind: test
        ref: "desktop/src-tauri settings::tests::newer_backup_or_snapshot_is_refused_and_nothing_changes"
        status: pass
    human_judgment: false
  - id: D3
    description: "A save that finds a newer library.json locks the store (TooNew, read_only, banner, check_unlocked and can_replace refuse); a later save writes nothing and no .bak is made"
    requirement: SAFE-04
    verification:
      - kind: test
        ref: "app storage::tests::newer_file_appearing_behind_our_back_is_not_overwritten"
        status: pass
    human_judgment: true
    rationale: "The banner appearing in the real window after a refused save is visual; the plan's human-check (edit library.json to format 2 while the app is open) was not run by this executor"
  - id: D4
    description: "Start an Empty Library is refused on a healthy library and still unlocks a damaged one"
    requirement: SAFE-02
    verification:
      - kind: test
        ref: "desktop/src-tauri settings::tests::start_empty_only_unlocks_a_damaged_library"
        status: pass
    human_judgment: false
  - id: D5
    description: "A sync file that exists but can't be read is refused before the before-sync snapshot and every write; a missing one is still a first sync"
    requirement: SAFE-02
    verification:
      - kind: test
        ref: "app storage::tests::unreadable_sync_file_is_not_overwritten"
        status: pass
    human_judgment: false
---

# Phase 1 Plan 08: Newer-build restore, save lock, Start Empty and sync-file guards Summary

Restoring a backup or rolling back to a snapshot written by a newer build is now refused with `NEWER_BACKUP` before anything changes, a save that finds a newer `library.json` locks the store like a load does, Start an Empty Library only works on a damaged library, and an unreadable shared sync file is never overwritten.

## Performance

- **Duration:** about 27 min (21:03 to 21:30 UTC, 2026-11-14), most of it the first cold desktop build and one hung test run
- **Tasks:** 3 of 3
- **Files modified:** 2 (`app/src/storage.rs`, `desktop/src-tauri/src/settings.rs`)

## Accomplishments

- **Gap 1 / CR-01:** `storage::ensure_not_newer(&Library)` and `NEWER_BACKUP` added. `restore_file` calls it after `read_backup`, `rollback_to` after `load_snapshot`, both before `replace_library`, so a refused restore never snapshots, never restores photos and never saves. `read_backup` and `load_snapshot` are unchanged.
- **Gap 2 / WR-02:** the `Read::TooNew` arm in `Store::save` now sets `Problem::TooNew { found, partial }` and `read_only = true` before returning `READ_ONLY`, so `check_unlocked` refuses every later change and the sidebar banner shows.
- **WR-01:** `empty_library` returns an error unless `st.store.problem` is `Damaged`, checked inside the `replace_library` closure under the same lock as the swap.
- **WR-03:** `sync_folder` matches the read: `Ok` is the shared text, `NotFound` is a first sync, any other error returns `Can't read the sync file ...` before the newer-file check, the before-sync snapshot and any write.
- The three commands (`restore_backup`, `rollback`, `start_empty`) keep their signatures; `api.ts` and the `invoke_handler` list are untouched.

## Task Commits

1. Task 1 (tracer): `7e745a1` feat(01-08): refuse restoring a backup from a newer build
2. Task 2 RED: `e4c09af` test(01-08): failing tests for newer-snapshot rollback and Start Empty on a healthy library
3. Task 2 GREEN: `c29fc45` feat(01-08): refuse a newer snapshot on rollback; Start Empty only for a damaged library
4. Task 3 RED: `2d508ae` test(01-08): failing tests for the save-time lock and the unreadable sync file
5. Task 3 GREEN: `450e15b` feat(01-08): lock the store when a save finds a newer file; never overwrite an unreadable sync file

## TDD Gate Compliance

Tasks 2 and 3 followed RED then GREEN with separate commits.

- **RED (Task 2):** the seams `rollback_to` and `empty_library` were extracted with behaviour unchanged, so the tests compiled. `rollback_to` on a newer snapshot returned `Ok("Rolled back")` where `Err(NEWER_BACKUP)` was expected, and `empty_library` on a healthy library returned `Ok`, so `unwrap_err` panicked. Both are the planned assertions failing for the intended reason.
- **RED (Task 3):** `newer_file_appearing_behind_our_back_is_not_overwritten` failed on `st.problem` (`None`, expected `Some(TooNew { found: "9.0.0", partial: true })`); `unreadable_sync_file_is_not_overwritten` failed on `unwrap_err` of an `Ok` sync, after the first-sync assertion had passed.
- **Not run:** `gsd_run check tdd-red-evidence` was not used (Rust `cargo test` output is not one of its supported report formats); the semantic check was done by reading the panic lines. Task 1 is a tracer and was committed as one feat commit with its test.

## Verification

- `cd app && cargo test --lib`: 76 passed, 0 failed, 2 ignored (the ignored ones were already ignored).
- `cd desktop/src-tauri && cargo test --lib`: 17 passed, 0 failed.
- All acceptance-criteria greps pass (ensure_not_newer and NEWER_BACKUP defined once, guard before `replace_library` in `restore_file` and `rollback_to`, `read_backup` has no `ensure_not_newer`, three command signatures unchanged, `ErrorKind::NotFound` count 3, `Can't read the sync file` present).
- Only `app/src/storage.rs` and `desktop/src-tauri/src/settings.rs` changed.
- Not run: the Task 3 human-check (open the app on a copy of the demo library, edit `library.json` to format 2 while it is open, favourite twice, look for the banner). It needs the real window; it is the only remaining manual step.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Test deadlocked on two locks in one statement**
- **Found during:** Task 1
- **Issue:** my first version of the test took `shared.lock()` twice inside one tuple expression; the first guard lives to the end of the statement, so the second lock blocked forever and the test hung for 14 minutes before I killed it.
- **Fix:** take one guard in a block and read both values from it.
- **Files modified:** `desktop/src-tauri/src/settings.rs` (test only)
- **Commit:** `7e745a1`

**Total deviations:** 1 auto-fixed (a test-only bug). **Impact:** none on shipped code.

## Issues Encountered

- The first cold `cargo test` for the desktop crate took about 1.5 minutes to build, and the hung test above cost the rest of the delay.
- The linker prints `corrupt .drectve at end of def file` on the gnu toolchain; it is a warning that was there before this plan.

## Known Stubs

None.

## Threat Flags

None. T-01-29 to T-01-32 are mitigated as planned (guards and tests above); T-01-33 is accepted as in the plan: the damaged dialog may offer a newer backup, which is now refused with a message and changes nothing.

## Next Phase Readiness

Gap closure for SAFE-04 and SAFE-02 is in. WR-04, WR-05, WR-06 and IN-01 to IN-04 stay open by the user's choice. `01-REVIEW-DISPOSITION.md` can now mark CR-01, WR-01, WR-02 and WR-03 as fixed.
