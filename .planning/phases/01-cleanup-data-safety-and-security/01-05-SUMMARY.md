---
phase: 01-cleanup-data-safety-and-security
plan: 05
subsystem: build
tags: [rust, cargo, egui-removal, shortcut, grocery-tests]
status: complete

requires:
  - phase: 01-04
    provides: "desktop exe owns --import, --self-test, inbox README and shortcut repoint; no instance-check callers left"
provides:
  - "app/ is a logic-only library: no [[bin]], no egui feature, no eframe, no rfd"
  - "app/src/main.rs and app/src/instance.rs deleted (git history keeps them)"
  - "recipe_names_for_filter and which_items_go run from app/src/groceries.rs"
  - "shortcut.rs only finds and repoints old shortcuts"
  - "desktop depends on recipe_box with a plain path dependency"
affects: [01-06, 01-07]

actuals:
  tokens: 5000
  tasks: 2
  commits: 2
plan_head_before: 821cd20388e848d45db2130d1c322f97b939bc1b
plan_head_after: cc8c18d78b297e53e05cf04ef9b3727bda6d0233

tech-stack:
  added: []
  patterns:
    - "Logic crate has one module list (lib.rs); no second declaration in a binary"

key-files:
  created: []
  modified:
    - app/src/groceries.rs
    - app/src/lib.rs
    - app/Cargo.toml
    - app/Cargo.lock
    - desktop/src-tauri/Cargo.toml
    - app/src/shortcut.rs
  deleted:
    - app/src/main.rs
    - app/src/instance.rs

key-decisions:
  - "The two grocery tests were moved (copied) before main.rs was deleted; the copies in app/src/ui/groceries.rs stay until 01-06 deletes that folder"

requirements-completed: [CLEAN-01, CLEAN-04]

coverage:
  - id: D1
    description: "app/ has no binary target and no eframe, rfd or egui; desktop builds on it and passes --self-test"
    requirement: CLEAN-01
    verification:
      - kind: command
        ref: "grep -cE 'eframe|rfd|egui|\\[\\[bin\\]\\]' app/Cargo.toml (0); grep -c 'name = \"eframe\"' app/Cargo.lock (0); recipe-box-desktop.exe --self-test: 43 of 43 checks passed"
        status: pass
    human_judgment: false
  - id: D2
    description: "The grocery checks from the classic window run from the library"
    requirement: CLEAN-04
    verification:
      - kind: unit
        ref: "app groceries::tests::recipe_names_for_filter, groceries::tests::which_items_go"
        status: pass
    human_judgment: false
  - id: D3
    description: "shortcut.rs keeps only the find-and-repoint code; its three tests pass"
    requirement: CLEAN-01
    verification:
      - kind: unit
        ref: "app shortcut::tests::classic_exe_is_recognised, powershell_values_never_become_script, only_classic_shortcuts_are_repointed"
        status: pass
    human_judgment: false
---

# Phase 1 Plan 05: app/ is a logic-only library Summary

**The classic egui window can no longer be built: `app/` has no binary, no egui feature, eframe or rfd, the grocery tests live in the library, and `shortcut.rs` only finds and repoints old shortcuts.**

## Performance

- **Duration:** about 20 min (mostly two cold desktop builds)
- **Completed:** 2026-11-14
- **Tasks:** 2 (Task 1 tracer, Task 2 auto)
- **Files:** 6 edited, 2 deleted

## Accomplishments

- `recipe_names_for_filter` and `which_items_go` added to `app/src/groceries.rs` and run (2 ok) before anything was deleted.
- `app/src/main.rs` (with `--screenshot`, `--view`, `--create-shortcut`) and `app/src/instance.rs` (with its handshake test) removed through `git rm`.
- `app/Cargo.toml`: `[features]`, `[[bin]]`, `eframe` and `rfd` gone; `app/Cargo.lock` lost its eframe entries on the next build. `lib.rs` lost `pub mod instance;` and the "drop that copy" comment.
- `desktop/src-tauri/Cargo.toml`: `recipe_box = { path = "../../app" }` with an updated comment.
- `shortcut.rs`: removed `icon_rgba`, `write_icon`, `write_icon_png`, `make_shortcut`, `create_desktop_shortcut`, `show_in_folder`, `copy_file_to_clipboard` and `icon_draws_and_saves` (160 lines); module doc is one line. `SHORTCUT_NAME`, `powershell`, `desktop_dir`, `start_menu_dir`, `shortcut_places`, `is_classic_exe`, `repoint_if_classic`, `repoint_old_shortcuts` and their tests are untouched.

## Task Commits

1. **Task 1: library-only crate, grocery tests moved** - `0cd951f` (feat)
2. **Task 2: drop classic icon and shortcut code** - `cc8c18d` (refactor)

## Deviations from Plan

None - plan executed exactly as written.

## Issues Encountered

None. The desktop build prints a linker warning ("corrupt .drectve at end of def file") from the gnu toolchain; it is environmental and not caused by this plan.

## Verification

- `cargo test --manifest-path app/Cargo.toml --all-targets`: 75 passed, 0 failed, 2 ignored (76 passed after Task 1 while the instance test was already gone and the two grocery tests were added; Task 2 removed `icon_draws_and_saves`)
- `cargo test --manifest-path desktop/src-tauri/Cargo.toml --all-targets`: 15 passed, 0 failed
- `npm --prefix desktop run check`: 0 errors, 0 warnings
- `recipe-box-desktop.exe --self-test`: 43 of 43 checks passed
- Acceptance greps: eframe/rfd/egui/[[bin]] in app/Cargo.toml 0; eframe in app/Cargo.lock 0; default-features in desktop Cargo.toml 0; "drop that copy" 0; `pub mod instance` 0; `is_running` anywhere in app/src and desktop/src-tauri/src 0; classic-only shortcut functions 0; `repoint_old_shortcuts` present

## Known Stubs

None.

## Next Phase Readiness

Ready for 01-06: delete `app/src/ui/` (no longer compiled), run `cargo clean` and confirm the old `app\target\debug\recipe_box.exe` is gone.

## Self-Check: PASSED

- FOUND: app/src/groceries.rs `fn which_items_go`, app/src/shortcut.rs `fn repoint_old_shortcuts`
- MISSING (as intended): app/src/main.rs, app/src/instance.rs
- FOUND commits 0cd951f, cc8c18d
