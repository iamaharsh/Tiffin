---
phase: 01-cleanup-data-safety-and-security
plan: 02
subsystem: storage
tags: [rust, tauri, data-safety, library-load, read-only]

requires:
  - phase: 01-01
    provides: "Problem, Store.problem, check_unlocked, can_replace, the save gate, Overview.locked banner"
provides:
  - "storage::LoadOutcome::TooNew, Problem::TooNew, READ_ONLY: a library with a higher format opens read-only and is never re-saved"
  - "Salvage of the recipes and categories this build can read from a newer file (unreadable items hidden, banner says so)"
  - "A newer .bak behind a missing or damaged main opens the same way; a newer sync file is never merged"
  - "take_inbox, auto_sync and take_snapshot respect the lock"
affects: [01-04, 01-05, 01-06, phase-02]

actuals:
  tokens: 2717
  tasks: 2
  commits: 2
plan_head_before: 472133ff8330bf8f14eb1ea586c363d2a83b87b4
plan_head_after: bc7fdbec1c4f58dbdd43d009f10b8fff1271f294

tech-stack:
  added: []
  patterns:
    - "Newer-ness is decided by the existing `format` field only, read from a small Header struct before the full parse (D-07, no new field)"
    - "Every writer in front of library.json, its .bak, history/ and the sync file stays behind Store::read_only / check_unlocked; the shell only calls them"

key-files:
  created: []
  modified:
    - app/src/model.rs
    - app/src/storage.rs
    - desktop/src-tauri/src/lib.rs
    - desktop/src-tauri/src/importing.rs
    - desktop/src-tauri/src/settings.rs

key-decisions:
  - "The save gate returns READ_ONLY when library.json turns out to be a newer file at save time (another program wrote it while the app was open), instead of rotating it into .bak and overwriting it"
  - "Salvage keeps recipes and categories only (as planned); everything else in a newer file that fails to parse is shown as empty, never invented"

requirements-completed: [SAFE-04]

coverage:
  - id: D1
    description: "A newer-format library.json opens read-only: recipes this build can read are shown, every edit, backup, restore, rollback and start-empty is refused with READ_ONLY, and nothing on disk changes"
    requirement: SAFE-04
    verification:
      - kind: unit
        ref: "app storage::tests::newer_library_opens_read_only_and_is_not_rewritten; desktop tests::newer_library_refuses_every_change"
        status: pass
    human_judgment: false
  - id: D2
    description: "A newer .bak behind a missing main is opened read-only, never re-saved or rotated; a newer file that appears while the app is open is never overwritten"
    requirement: SAFE-04
    verification:
      - kind: unit
        ref: "app storage::tests::missing_main_with_newer_bak_stays_read_only, newer_file_appearing_behind_our_back_is_not_overwritten"
        status: pass
    human_judgment: false
  - id: D3
    description: "A sync file written by a newer version is not merged; library, sync file and history stay unchanged"
    requirement: SAFE-04
    verification:
      - kind: unit
        ref: "app storage::tests::newer_sync_file_is_not_merged"
        status: pass
    human_judgment: false
  - id: D4
    description: "A supported-format library with an older app_version still gets the before-update snapshot"
    requirement: SAFE-04
    verification:
      - kind: unit
        ref: "app storage::tests::older_library_still_gets_the_update_snapshot"
        status: pass
    human_judgment: false
  - id: D5
    description: "While locked, take_inbox leaves inbox files alone, auto_sync stays quiet and Take a Snapshot refuses with the reason"
    requirement: SAFE-04
    verification:
      - kind: other
        ref: "grep acceptance checks only (problem.is_some() in importing.rs; check_unlocked in settings.rs); no automated test drives the Tauri commands"
        status: pass
    human_judgment: true
    rationale: "The commands need a running Tauri app (inbox folder is the real one); the plan's human-check covers them and was not run by the executor"
  - id: D6
    description: "The read-only banner is readable and stays in the sidebar on every page; the toast wording reads right in the real window"
    verification: []
    human_judgment: true
    rationale: "Banner layout and toast wording in the real webview can't be checked by cargo tests or svelte-check; the plan's human-check was not run (the executor can't drive the GUI)"

duration: 12min
completed: 2026-11-14
status: complete
---

# Phase 1 Plan 02: Newer-Library Read-Only Summary

**A library.json, .bak or sync file with a `format` above this build's opens read-only (salvaging the recipes this build can read), is never re-saved, and keeps the inbox, auto-sync and snapshots shut.**

## Performance

- **Duration:** 12 min (2026-11-14T15:44Z to 15:56Z)
- **Tasks:** 2 (Task 1 tracer, Task 2 auto)
- **Files modified:** 5 source files

## Accomplishments

- `LIBRARY_FORMAT` is documented as the number that decides "too new" (D-07). No new field; the check reads `format` from a private `Header` before the full parse, so a newer file is recognised even when the rest doesn't deserialize.
- `read_library` returns `Read::TooNew { lib, found, partial }`. When the full parse fails, `salvage` keeps every recipe that deserializes and every category name; the rest is hidden with no placeholders, and the banner adds "Some items can't be shown in this version." (D-17).
- `Problem::TooNew` gives `READ_ONLY` as the refusal and the banner "This library was saved by a newer version of Recipe Box (9.0.0). You can look but not change anything here. Update the app to edit." `can_replace` refuses it, so restore, rollback and start-empty can't re-save over the newer file. `take_notice` gives no dialog for it (the sidebar banner already shows).
- `Store::load`: a newer main returns `LoadOutcome::TooNew` at once (no snapshot, no app_version bump, `.bak` never read). A newer `.bak` behind a missing or damaged main opens the same way, with no repair save and no rotation.
- `sync_folder` reads the sync file's header first and refuses a newer one before any snapshot or write.
- Shell: `load_state` keeps the salvaged library in memory; `take_inbox` returns early while `store.problem` is set (also covers Damaged); `auto_sync` is quiet while locked; `take_snapshot` returns the `check_unlocked` refusal.

## Test counts

| Suite | Before (01-01) | After |
|-------|----------------|-------|
| app lib | 61 passed, 2 ignored | 66 passed, 2 ignored |
| app bin | 63 passed, 2 ignored | 68 passed, 2 ignored |
| desktop lib | 13 passed | 14 passed |
| `npm --prefix desktop run check` | 0 errors | 0 errors, 0 warnings |

New tests: `newer_library_opens_read_only_and_is_not_rewritten`, `older_library_still_gets_the_update_snapshot`, `missing_main_with_newer_bak_stays_read_only`, `newer_sync_file_is_not_merged`, `newer_file_appearing_behind_our_back_is_not_overwritten` (storage); `newer_library_refuses_every_change` (desktop). All tests use temp folders; `%APPDATA%\RecipeBox` was not touched.

## Task Commits

1. **Task 1 (tracer): a newer library opens read-only end to end** - `f9b282f`
2. **Task 2: the side doors stay shut** - `bc7fdbe`

**Tracer gate:** Task 1's `<verify>` is automated-only and `human_verify_mode` is `end-of-phase`, so it was re-run end to end after the commit (all green) before Task 2 started.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 2 - Missing critical] The save gate refuses a newer file that appears while the app is open**
- **Found during:** Task 1, adding the `Read::TooNew` arm to the gate's `match`
- **Issue:** if another program (a newer build) writes library.json while this build is open, the gate would have read it as a good file, rotated it into `.bak` and overwritten it, which is exactly the loss SAFE-04 exists to prevent.
- **Fix:** the gate returns `Err(READ_ONLY)` and writes nothing; test `newer_file_appearing_behind_our_back_is_not_overwritten`.
- **Files modified:** app/src/storage.rs
- **Commit:** f9b282f

**2. [Rule 3 - Blocking] The newer-`.bak` arm of `Store::load` is in the Task 1 commit**
- **Issue:** the `match read_library(&bak)` must handle `Read::TooNew` for Task 1 to compile, so that arm (and not its test) landed with Task 1. Task 2 then added the sync guard and the two tests.
- **Commit:** f9b282f

**3. [Rule 3 - Blocking] `settings::backup_parts` made `pub(crate)`**
- **Issue:** the plan's desktop test calls it from `lib.rs`; it was private.
- **Commit:** f9b282f

**4. [Plan clarification] The sync guard runs before the "before sync" snapshot**
- The plan says "before merging"; reading the header first also keeps history/ untouched when the sync file is newer.

**Total deviations:** 3 auto-fixed (1 Rule 2, 2 Rule 3), 1 clarification. **Impact:** none on scope.

### Not done

- The plan's `<human-check>` (start the real app on a format-2 temp folder, check banner, cook mode, timer and the refusal toasts) was **not run**: the executor can't drive the webview. Recorded as `human_judgment: true` (D5, D6) for end-of-phase UAT. Command, from `desktop\`: `npm.cmd run tauri -- dev -- -- --data-dir "<temp folder>"`.

## Issues Encountered

- `cargo test` doctests need rustdoc, which this toolchain lacks; every run used `--all-targets` or `--lib`.
- Known limits, not fixed here (outside this plan's files): `restore_backup` reads a `.recipebox` backup file made by a newer build without checking its `format`, and `rollback` does the same for a snapshot; both would re-save a library with the newer fields dropped. They only run when the current library is unlocked and the user picks the file. Worth a guard in a later plan (01-03 or the phase's security pass).
- The classic egui window treats `TooNew` like `Damaged` (`_ => None`, so it shows samples), but the store is read-only, so nothing is saved. It is deleted in 01-04 to 01-06.

## Known Stubs

None.

## Threat Flags

None. No new network endpoint, path input or file access beyond the files already read by `Store::load` and `sync_folder`.

## Next Phase Readiness

Ready for 01-03 (shares the build folder, different files) and the egui removal (01-04 onward): the guard against re-saving a newer library now exists in the crate and the shell.

## Self-Check: PASSED

- Modified files found on disk: app/src/model.rs, app/src/storage.rs, desktop/src-tauri/src/lib.rs, importing.rs, settings.rs.
- Commits `f9b282f`, `bc7fdbe` are ancestors of HEAD.
- Acceptance greps: `TooNew` in storage.rs >= 3; `> LIBRARY_FORMAT` 1; `schema_version` 0 in model.rs and storage.rs; `pub const READ_ONLY` 1; `too new` in model.rs 1; `LoadOutcome::TooNew` in lib.rs 1; `problem.is_some()` in importing.rs 1; `check_unlocked` in settings.rs 4; `written by a newer version` in storage.rs 2.
- Both `cargo test --all-targets` runs and `npm --prefix desktop run check` are green.
