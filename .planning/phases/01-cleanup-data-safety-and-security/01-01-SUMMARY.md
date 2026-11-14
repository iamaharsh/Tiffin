---
phase: 01-cleanup-data-safety-and-security
plan: 01
subsystem: storage
tags: [rust, tauri, svelte, data-safety, library-load, backup]

requires: []
provides:
  - "storage::LoadOutcome (Missing / Loaded / Damaged), Problem, Notice, DAMAGED and NO_SAFETY_COPY"
  - "Store::check_unlocked / can_replace / clear_damage / take_notice and one save gate in front of library.json"
  - "verified library-damaged-*.json copies that are reused when the same bytes are found again"
  - "desktop replace_library, pending_notice, start_empty; locked banner and three dialogs"
  - "root .gitignore and a baseline commit of the source"
affects: [01-02, 01-04, 01-05, 01-06, 01-07, phase-02]

actuals:
  tokens: 12766
  tasks: 2
  commits: 3
plan_head_before: f09046d7cc384d2296d6f92c13e2923cbe498ed7
plan_head_after: 78ec1a9fbd4486e6f7a7ab2f029a6c3ca4f00720

tech-stack:
  added: []
  patterns:
    - "One save gate decides .bak rotation from the file on disk (length + modified time stamps), not from a remembered flag"
    - "Lock state and its sentences live in the recipe_box crate; the Tauri shell only calls check_unlocked and shows banner()"
    - "replace_library is the one recorded exception to 'writes go through mutate'"

key-files:
  created:
    - .gitignore
  modified:
    - app/src/storage.rs
    - app/src/ui/mod.rs
    - desktop/src-tauri/src/lib.rs
    - desktop/src-tauri/src/settings.rs
    - desktop/src/lib/api.ts
    - desktop/src/lib/Sidebar.svelte
    - desktop/src/App.svelte

key-decisions:
  - "A file whose state can't be inspected (locked, no permission) is never treated as absent by the save gate; it is read, found unreadable, and refused with NO_SAFETY_COPY"
  - "Store::library_path made pub so the shell can name library.json in notices without repeating the file name"
  - ".planning/state.json is ignored as GSD tool state"

requirements-completed: [SAFE-01, SAFE-02, SAFE-03, SAFE-05, CLEAN-05]

coverage:
  - id: D1
    description: "A true first run (no library.json, no .bak) starts with the sample library; a missing main with a readable .bak restores the backup with a one-time notice"
    requirement: SAFE-01
    verification:
      - kind: unit
        ref: "app storage::tests::load_missing_is_first_run, missing_main_good_bak_recovers_with_notice; desktop tests::missing_library_gets_the_samples"
        status: pass
    human_judgment: false
  - id: D2
    description: "An unreadable library.json is copied (verified) to library-damaged-*.json, left byte-for-byte unchanged, never replaced by samples, and the store stays locked when the copy can't be made"
    requirement: SAFE-02
    verification:
      - kind: unit
        ref: "app storage::tests::load_damaged_keeps_the_file_and_locks, uncopyable_damage_stays_locked, repeated_starts_keep_one_damaged_copy; desktop tests::damaged_library_is_never_replaced_by_samples"
        status: pass
    human_judgment: false
  - id: D3
    description: "A damaged main with a readable .bak is recovered with a one-time notice, and damage found at load or while open never reaches .bak"
    requirement: SAFE-03
    verification:
      - kind: unit
        ref: "app storage::tests::load_bad_main_good_bak_recovers, damaged_main_never_becomes_the_bak, damage_found_later_never_reaches_the_bak; desktop tests::mutate_after_outside_damage_keeps_the_bak"
        status: pass
    human_judgment: false
  - id: D4
    description: "Nothing is written from the empty placeholder of a damaged library (backups, sync, photos, tracker export), and recovery unlocks the app without touching the kept copy"
    requirement: SAFE-02
    verification:
      - kind: unit
        ref: "app storage::tests::read_only_store_never_syncs, damaged_store_refuses_until_cleared; desktop settings::tests::damaged_library_is_never_backed_up, tests::recovery_unlocks_a_damaged_library"
        status: pass
    human_judgment: false
  - id: D5
    description: "The data folder is still %APPDATA%\\RecipeBox"
    requirement: SAFE-05
    verification:
      - kind: unit
        ref: "app storage::tests::data_folder_name_is_stable"
        status: pass
    human_judgment: false
  - id: D6
    description: "Root .gitignore and a baseline commit; git tracks no build output, packages, logs or personal files"
    requirement: CLEAN-05
    verification:
      - kind: other
        ref: "git ls-files | grep -cE '(^|/)(target|node_modules|dist)/|...' prints 0; git status --porcelain --untracked-files=all shows no ?? line"
        status: pass
    human_judgment: false
  - id: D7
    description: "The damaged-library dialog (four choices, Esc does not close it), the recovered and replaced dialogs, and the sidebar banner read as full sentences and work from the keyboard in the real webview"
    verification: []
    human_judgment: true
    rationale: "Dialog behaviour, keyboard handling and wording in the real webview can't be checked by svelte-check or cargo tests; the plan's human-check was not run by the executor (no way to drive the GUI)"

duration: 13min
completed: 2026-11-14
status: complete
---

# Phase 1 Plan 01: Damaged Library Safety Summary

**A damaged library.json is copied aside (byte-verified), never overwritten or rotated into .bak, and locks the app behind one Store gate, with a banner, three dialogs and four recovery choices in the Svelte UI.**

## Performance

- **Duration:** 13 min (2026-11-14T15:31:27Z to 15:44:20Z)
- **Tasks:** 2 (Task 1 tracer, Task 2 auto)
- **Files modified:** 7 source files, plus the new `.gitignore`

## Accomplishments

- Safety copy of `%APPDATA%\RecipeBox` taken before any edit: `C:\Users\Harsh\Documents\RecipeBox-safety-copy-20261114-0831`. Checked straight away with `diff -rq "$APPDATA/RecipeBox" "<copy>"`, exit code 0, no output. The same diff after the whole plan also exits 0, so nothing in this plan wrote into the live data folder (all tests use temp folders).
- Root `.gitignore` plus a baseline commit (`36f867b`, additions only, 159 files from `app/`, `desktop/`, `.planning/codebase/` and three root docs) before any source edit.
- `Store::load` returns `Missing` / `Loaded` / `Damaged`; only `Missing` seeds samples (desktop `load_state`). A damaged main with a good `.bak` (or a missing main with a good `.bak`) is repaired and announced once.
- `Store::save` is the single gate: it compares the file on disk with the stamps of "what I wrote" and "what I copied", rotates `.bak` only for a good file, and keeps a verified copy first for anything unreadable (`Notice::Replaced`). When the copy can't be made it returns `NO_SAFETY_COPY` and writes nothing.
- `write_atomic` now flushes the temp file (`sync_all`) before the rename and takes a `keep_bak` flag; `sync_folder` refuses a read-only store.
- Desktop glue: `mutate_keeping_undo` calls `check_unlocked`; `replace_library` (recorded exception to "writes go through mutate") is the only way out of Damaged; `rollback`, `restore_backup` and the new `start_empty` use it; `backup_now` (through `backup_parts`), `add_photo` and `send_all_to_tracker` refuse while locked.
- Svelte: `Overview.locked` banner in the sidebar note slot; blocking "Your library file couldn't be read" dialog with the four D-18 choices; one-time "Recovered from the backup copy" and "Your library file was changed outside Recipe Box" dialogs.

## Baseline and final test counts

| Suite | Baseline (before edits) | After this plan |
|-------|-------------------------|-----------------|
| app lib (`--all-targets`) | 50 passed, 2 ignored | 61 passed, 2 ignored |
| app bin | 52 passed, 2 ignored | 63 passed, 2 ignored |
| desktop lib | 8 passed | 13 passed |
| `npm --prefix desktop run check` | 0 errors, 0 warnings | 0 errors, 0 warnings |

All sixteen named tests from the plan pass: eleven in `storage::tests`, three plus `recovery_unlocks_a_damaged_library` in desktop `tests`, and `settings::tests::damaged_library_is_never_backed_up`.

## Task Commits

1. **Baseline** - `36f867b` chore: baseline of the source before phase 1, with a root .gitignore
2. **Task 1: tracer, crate load states, save gate, desktop lock** - `32015c5` feat(01-01)
3. **Task 2: notices, recovery choices, banner, refusals** - `78ec1a9` feat(01-01)

**Tracer gate:** Task 1's `<verify>` is automated-only and `human_verify_mode` is `end-of-phase`, so it was re-run end to end after the commit (all green), then Task 2 started.

## .gitignore decisions (CLEAN-05)

Ignored as the plan lists: `target/`, `node_modules/`, `dist/`, `dist-ssr/`, `*.log`, `craft.json`, `feed.json`, `usage.json`, `/referenceImages/`, `/reference/`, `/checks/`, `/investigation.cany/`, `/pinned/`, `/capture/`, `/logo-concepts/`, `/inbox/`, `/.impeccable/`, `/Tiffin*.png`, `/app/shots/*.png`, `.claude/settings.local.json`.

Left out of the plan's list and ignored on my own call ("when unsure, ignore it and list it in the SUMMARY"): `/.planning/state.json` (GSD tool state, regenerated on every run). Tracked on purpose: `app/` (including `app/shots/demo-data/`, `MECHANICS.md`, `mechanics.json`), `desktop/` (including `src-tauri/icons/*.png`), `.planning/codebase/`, `PRODUCT.md`, `DESIGN.md`, `Tiffin-Name-and-Logo-Guideline.md`. After the baseline commit no `??` line remains.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 2 - Missing critical] A file that can't be inspected is never treated as absent**
- **Found during:** Task 1, designing the save gate
- **Issue:** a plain `stamp() -> Option` would return None for a locked file and the gate would read that as "absent" and overwrite it without a copy, defeating `uncopyable_damage_stays_locked`.
- **Fix:** private `Disk { Absent, Stamp, Unknown }`; only a NotFound is Absent, anything else goes through `read_library`, is found unreadable and is refused with `NO_SAFETY_COPY`.
- **Files modified:** app/src/storage.rs
- **Commit:** 32015c5

**2. [Rule 3 - Blocking] `Store::library_path` made `pub`**
- **Found during:** Task 2
- **Issue:** `pending_notice` needs the library file's path for the recovered and replaced notices; keeping the private function would have meant repeating the `"library.json"` literal in the shell.
- **Fix:** `pub fn library_path` in storage.rs with a doc line.
- **Commit:** 78ec1a9

**3. [Rule 3 - Blocking] Desktop tests avoid `serde_json`**
- **Found during:** Task 1 tests
- **Issue:** the `recipe-box-desktop` crate doesn't depend on `serde_json`, and the plan forbids adding packages here.
- **Fix:** the tests build their good library through `load_state` (first run) and check "parses again" through `Store::load`.
- **Commit:** 32015c5

**4. [Rule 3 - Blocking] `write_atomic` removes its temp file on failure**
- **Issue:** quarantine retries (a locked file, a full disk) would otherwise leave stray `.tmp` files beside the library.
- **Commit:** 32015c5

**5. [Plan clarification] `.planning/state.json` added to `.gitignore`** (see above).

**Total deviations:** 4 auto-fixed (1 Rule 2, 3 Rule 3), 1 clarification. **Impact:** none on scope.

### Not done

- The plan's `<human-check>` for Task 2 (start the real app on a damaged temp folder, check the dialogs and Esc handling) was **not run**: the executor can't drive the webview. It is recorded as `human_judgment: true` in the coverage block (D7) for the end-of-phase UAT and for the UI review in 01-07 Task 3. Command to start it, from `desktop\`: `npm.cmd run tauri -- dev -- -- --data-dir "<temp folder>"`.

## Issues Encountered

- `cargo test` doctests need rustdoc, which this toolchain lacks; every run used `--all-targets` (as the plan says).
- Known limit, not a bug: if the repair write inside `Store::load` fails (a full disk), the app still opens the backup's contents and shows the "Recovered" notice; the next save retries through the gate.
- `auto_sync` still polls while the library is locked; its refusal is reported once per session by the page. Its own check is planned for 01-02.

## Known Stubs

None.

## Threat Flags

None. The new recovery commands (`pending_notice`, `start_empty`) take no path input; `rollback` and `restore_backup` keep their known-list path checks.

## Next Phase Readiness

Ready for 01-02 (the TooNew state): `Problem`, `Notice`, `LoadOutcome`, `Read` and the save gate are the extension points the plan names. `Store::reload` is marked as a shortcut for 01-04 to delete with the classic window.

## Self-Check: PASSED

- `.gitignore`, `app/src/storage.rs`, `desktop/src-tauri/src/settings.rs`, `desktop/src/App.svelte`: found on disk.
- Commits `36f867b`, `32015c5`, `78ec1a9`: ancestors of HEAD.
- Plan-level checks: `grep -c "const DAMAGED\|const NO_SAFETY_COPY" desktop/src-tauri/src/lib.rs` is 0; `git ls-files` guard count is 0; untracked (`??`) count is 0; both `cargo test --all-targets` runs and `npm --prefix desktop run check` are green.
