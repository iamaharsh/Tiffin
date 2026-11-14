---
phase: 01-cleanup-data-safety-and-security
plan: 06
subsystem: build
tags: [rust, cargo, egui-removal, clean-build]
status: complete

requires:
  - phase: 01-05
    provides: "app/ is a logic-only library; app/src/ui/ no longer compiled; grocery tests live in groceries.rs"
provides:
  - "app/src/ui/ (10 files) deleted through git rm; no classic window source left in the repository"
  - "Recorded clean-build run: app and desktop test suites, --import and --self-test all pass after cargo clean"
affects: [01-07]

actuals:
  tokens: 88000
  tasks: 2
  commits: 1
plan_head_before: 61798ac92fff7b15e430be4ce860c203243309f9
plan_head_after: 835a6f88489289da79571c92c8350c6018ece0b6

tech-stack:
  added: []
  patterns: []

key-files:
  created: []
  modified: []
  deleted:
    - app/src/ui/mod.rs
    - app/src/ui/recipes.rs
    - app/src/ui/review.rs
    - app/src/ui/groceries.rs
    - app/src/ui/pantry.rs
    - app/src/ui/meals.rs
    - app/src/ui/myfoods.rs
    - app/src/ui/settings.rs
    - app/src/ui/photos.rs
    - app/src/ui/widgets.rs

key-decisions:
  - "Task 2 changes no source files, so it has no commit of its own; its results are recorded here"

requirements-completed: [CLEAN-01, CLEAN-03, CLEAN-04]

coverage:
  - id: D1
    description: "app/src/ui/ is gone and nothing in app/src, desktop/src-tauri/src or either Cargo.toml names eframe, rfd or the egui feature"
    requirement: CLEAN-01
    verification:
      - kind: command
        ref: "test ! -e app/src/ui (gone); grep -rlE 'eframe|rfd::|feature = \"egui\"' app/src app/Cargo.toml desktop/src-tauri/src desktop/src-tauri/Cargo.toml | wc -l (0); grep -rn 'mod ui' app/src (0)"
        status: pass
    human_judgment: false
  - id: D2
    description: "After cargo clean of app/, no recipe_box.exe exists and both test suites and npm run check pass"
    requirement: CLEAN-04
    verification:
      - kind: command
        ref: "cargo clean --manifest-path app/Cargo.toml; cargo test --all-targets app: 75 passed, 2 ignored; desktop: 15 passed; npm run check: 0 errors, 0 warnings; app/target/debug has no .exe"
        status: pass
    human_judgment: false
  - id: D3
    description: "After cargo clean, recipe-box-desktop.exe --import drops a .url file into the inbox and --self-test passes"
    requirement: CLEAN-03
    verification:
      - kind: command
        ref: "USERPROFILE=<temp> recipe-box-desktop.exe --import https://example.com/soup wrote Recipe Box Inbox/link-1794674986.url; --self-test: 43 of 43 checks passed"
        status: pass
    human_judgment: false
  - id: D4
    description: "Desktop app starts on the real library with no classic banner, a dropped .url file turns into a review, old shortcuts target the desktop exe, README names it"
    requirement: CLEAN-03
    verification: []
    human_judgment: true
    rationale: "Uses the real inbox, real shortcuts and the running window, which the automated checks deliberately avoid. Not run by the executor; left for the end-of-phase human verification."
---

# Phase 1 Plan 06: Classic window sources deleted, clean-build checks green Summary

**`app/src/ui/` (10 files) is removed with `git rm`, and after `cargo clean` of `app/` both Rust test suites, `npm run check`, `--import` into a temp inbox and `--self-test` all pass with no classic exe left.**

## Performance

- **Duration:** about 20 min (a 6.2 GiB `cargo clean` and a cold rebuild of the app crate dominate)
- **Completed:** 2026-11-14
- **Tasks:** 2 (Task 1 tracer, Task 2 auto)
- **Files:** 10 deleted, none edited

## Accomplishments

- Preconditions checked before deleting: `grep -rn "mod ui" app/src` printed nothing outside the folder, and `groceries.rs` holds both `recipe_names_for_filter` and `which_items_go`.
- `git rm -r app/src/ui` removed `mod.rs`, `recipes.rs`, `review.rs`, `groceries.rs`, `pantry.rs`, `meals.rs`, `myfoods.rs`, `settings.rs`, `photos.rs`, `widgets.rs` (history keeps them). Nothing else was deleted; `app/data`, `app/shots`, `app/tools` and `%APPDATA%\RecipeBox` are untouched.
- Zero files under `app/src`, `desktop/src-tauri/src` or either `Cargo.toml` mention `eframe`, `rfd::` or `feature = "egui"` (the plan's HEAD value was 12).
- Clean-build check: `cargo clean --manifest-path app/Cargo.toml` removed 11775 files; the rebuilt app crate has no `recipe_box.exe` (no `.exe` at all in `app/target/debug`).

## Task Commits

1. **Task 1: delete app/src/ui** - `835a6f8` (refactor)
2. **Task 2: clean-build checks** - no commit (no source change)

## Clean-build test counts

| Suite | 01-01 baseline (before edits) | 01-01 after | After cargo clean (this plan) |
|-------|-------------------------------|-------------|-------------------------------|
| app lib (`--all-targets`) | 50 passed, 2 ignored | 61 passed, 2 ignored | 75 passed, 2 ignored |
| app bin | 52 passed, 2 ignored | 63 passed, 2 ignored | none: the binary no longer exists |
| desktop lib | 8 passed | 13 passed | 15 passed |
| `npm --prefix desktop run check` | 0 errors, 0 warnings | 0 errors, 0 warnings | 0 errors, 0 warnings (118 files) |

The app's binary test suite is gone because `main.rs` was deleted in 01-05. Its tests duplicated the library's, apart from the two grocery tests (moved into `groceries.rs` in 01-05) and the instance handshake test (removed with `instance.rs`). The library count rose from 61 to 75 across the phase because earlier plans added tests and the two grocery tests joined it.

CLI checks on the freshly built `desktop/src-tauri/target/debug/recipe-box-desktop.exe`:

- `USERPROFILE=<temp dir> --import "https://example.com/soup"` printed "Sent to the Recipe Box inbox" and created `Documents\Recipe Box Inbox\link-1794674986.url` in the temp profile (the real inbox was not touched).
- `--self-test`: 43 of 43 checks passed, no `[FAIL]` lines.

## Deviations from Plan

None - plan executed exactly as written.

## Issues Encountered

None. The gnu toolchain still prints its known "corrupt .drectve" linker warning on the desktop build; it is environmental.

## Pending human check

Task 2's `<human-check>` was not run by the executor because it needs the real library, real inbox and real shortcuts. To do it: from PowerShell in `desktop`, run `npm.cmd run tauri dev`; save a recipe link as a `.url` file into `Documents\Recipe Box Inbox`; check the Desktop and Start-menu "Recipe Box" shortcut targets and the inbox README. Expected: no classic banner, the link becomes a review within a few seconds, any old classic shortcut now targets `recipe-box-desktop.exe`, and the README names `recipe-box-desktop.exe`.

## Known Stubs

None.

## Next Phase Readiness

Ready for 01-07. The classic window is fully removed (CLEAN-01, CLEAN-03 automated part, CLEAN-04). The human check above is the one open item for this plan.

## Self-Check: PASSED

- MISSING (as intended): app/src/ui, app/target/debug/recipe_box.exe
- FOUND: app/src/groceries.rs `fn which_items_go`
- FOUND commit 835a6f8
