---
phase: 01-cleanup-data-safety-and-security
plan: 04
subsystem: desktop
tags: [rust, tauri, shortcut, powershell, inbox, self-test, nutrition]
status: complete

requires:
  - phase: 01-01
    provides: "four-state Store::load, replace_library, DAMAGED banner"
  - phase: 01-02
    provides: "TooNew / READ_ONLY newer-version guard"
  - phase: 01-03
    provides: "checked downloads (callers of fetch_bytes in the classic UI)"
provides:
  - "recipe-box-desktop.exe --self-test (prints every check, exit 1 on any failure)"
  - "inbox README refreshed on every normal start so it names the desktop exe; --import already worked and is now the documented path"
  - "shortcut::repoint_old_shortcuts: Desktop, Start-menu and spare shortcuts that launch recipe_box.exe are repointed at the desktop exe on a background thread"
  - "powershell(script, env): values reach PowerShell only as environment variables"
  - "no coexistence code in the desktop app: no instance check, no classic banner, no reload before writes, no Store::reload"
  - "nutrition estimates refreshed once after an estimator update, inside load_state"
affects: [01-05, 01-06, 01-07]

actuals:
  tokens: 7000
  tasks: 2
  commits: 2
plan_head_before: 9ad3a5c74bb2aed62dbbb1f1bab70fbf373d204b
plan_head_after: 098188d263bb50bec7299c9d01b6cd3d28568183

tech-stack:
  added: []
  patterns:
    - "Paths cross into PowerShell only through RB_* environment variables, read as $env:NAME; every script starts with the UTF-8 output encoding line"
    - "Start-up jobs of the old window live in load_state / run(), not in a UI"

key-files:
  created: []
  modified:
    - app/src/shortcut.rs
    - app/src/inbox.rs
    - app/src/storage.rs
    - desktop/src-tauri/src/lib.rs
    - desktop/src-tauri/src/settings.rs
    - desktop/src-tauri/src/importing.rs
    - desktop/src/lib/api.ts
    - desktop/src/lib/Sidebar.svelte
    - desktop/src/App.svelte

key-decisions:
  - "Nutrition refresh in load_state sets nutrition directly and leaves `modified` alone (nutrition::refresh_estimates would bump it and make this device win every sync conflict)"
  - "The shortcut repoint runs on a thread whose result is ignored, so a slow PowerShell never delays the window"
  - "A section without its own page renders nothing; the branch stays so a not-yet-loaded page does not fall through to the recipe list"

requirements-completed: [CLEAN-02, CLEAN-03]

coverage:
  - id: D1
    description: "The desktop app has no notion of a second window: no instance check, CLASSIC_OPEN, classic_open, banner, reload before writes or Store::reload"
    requirement: CLEAN-02
    verification:
      - kind: command
        ref: "grep -rn is_running desktop/src-tauri/src (0); grep -rnE 'CLASSIC_OPEN|classic_open' desktop/src desktop/src-tauri/src (0); grep 'fn reload' app/src/storage.rs (0)"
        status: pass
      - kind: command
        ref: "cargo test desktop all-targets (15 passed); npm run check (0 errors)"
        status: pass
    human_judgment: false
  - id: D2
    description: "--import with a link drops a .url file in the inbox; --self-test prints 43 of 43 checks and exits 0"
    requirement: CLEAN-03
    verification:
      - kind: command
        ref: "recipe-box-desktop.exe --import https://example.com/soup with USERPROFILE set to a temp folder; recipe-box-desktop.exe --self-test"
        status: pass
    human_judgment: false
  - id: D3
    description: "Only shortcuts that point at recipe_box.exe are repointed; values with quotes, $ and ; cannot become script"
    requirement: CLEAN-03
    verification:
      - kind: unit
        ref: "app shortcut::tests::classic_exe_is_recognised, powershell_values_never_become_script, only_classic_shortcuts_are_repointed"
        status: pass
    human_judgment: false
  - id: D4
    description: "Nutrition estimates are refreshed once, with a snapshot first and `modified` unchanged"
    verification:
      - kind: unit
        ref: "desktop tests::estimates_are_refreshed_once_on_start"
        status: pass
    human_judgment: false
  - id: D5
    description: "The README refresh and the background shortcut repoint run on a normal start of the real app, and the Sidebar no longer shows the classic banner"
    human_judgment: true
    rationale: "Both depend on the user's real inbox folder and real shortcuts, which the plan forbids touching while testing; confirm by launching the app once"
---

# Phase 1 Plan 04: The desktop exe owns every job outside the old window Summary

**The desktop exe now runs `--self-test` and `--import`, rewrites the inbox README to name itself, repoints old classic shortcuts through environment-variable-only PowerShell, and has no code left that knows about a second window.**

## Performance

- **Duration:** about 25 min (start time was not recorded; estimated from commit times)
- **Completed:** 2026-11-14
- **Tasks:** 2 (Task 1 tracer, Task 2 auto)
- **Files modified:** 9

## Accomplishments

- `--self-test` ported from the classic `main.rs`: prints `[PASS]/[FAIL] group / name detail`, then `43 of 43 checks passed`, exit 1 on any failure. The Settings self-test button is unchanged.
- `inbox.rs` documents `recipe-box-desktop --import`, says a `.url` file is the preferred way to send a page, and the README is rewritten at start when it already exists, so the stale `recipe_box.exe` path in the user's README is fixed on the next launch of the desktop app. The accepted file formats are untouched.
- `shortcut.rs`: `powershell(script, env)` passes values only as `RB_*` environment variables and forces UTF-8 output; `make_shortcut` and `copy_file_to_clipboard` moved to it too, which closes the Unicode-quote injection in CONCERNS.md. New `is_classic_exe`, `repoint_if_classic`, `repoint_old_shortcuts` (no-ops off Windows).
- Coexistence code removed: `CLASSIC_OPEN`, `Overview.classic_open`, both `instance::is_running()` checks in lib.rs, the reload in `mutate_keeping_undo` and `replace_library`, the checks in `auto_sync` and `take_inbox`, `Store::reload`, the TS field, the Sidebar banner, and the "use the classic app" page in App.svelte with its CSS. Delete Forever's fine print now points at Version History in Settings.
- `load_state` re-estimates nutrition once when `nutrition_estimator < ESTIMATOR_VERSION` (only while the library has no problem), snapshots first unless first run, and removes a leftover `instance-USER.txt`.

## Classic start-up and background jobs found in app/src/ui/mod.rs

| Job | Where in classic | What happened |
|-----|------------------|---------------|
| Re-estimate nutrition after an estimator update (snapshot first, `modified` untouched) | `App::new` | Ported to `load_state` (test `estimates_are_refreshed_once_on_start`). The "re-estimated N recipes" toast was not ported; it is a courtesy message only |
| Rewrite the inbox README when it exists | `App::new` | Ported to `run()` |
| `ensure_cuisines` and first-run sample library | `App::new` | Already in desktop `load_state` |
| `set_my_foods` | `App::new` | Already in desktop `load_state` |
| Auto-sync at start and on a timer with back-off (`last_auto_sync`, `sync_failures`) | `App::new`, `update` | Already runs from App.svelte through `auto_sync` (the instance check inside it is gone) |
| Inbox polling every 3 s (`poll_inbox`) | `update` | Already runs from App.svelte through `take_inbox` |
| Label colours for new categories (`assign_label_colors`) | `update` | Desktop assigns them in `load_state`; categories created later in the desktop app are labelled by its own code paths. No change |
| Second launch hands arguments to the window (`handle_second_launch`) | `update` | Replaced earlier by `tauri_plugin_single_instance` |
| Dropped files, fetch polling, timers tick, screenshot mode | `update` | Window-only, replaced by the Svelte UI; nothing to port |

## Task Commits

1. **Task 1: --import, --self-test, inbox README, old shortcuts** - `dfd2a59` (feat)
2. **Task 2: remove coexistence code, port start-up jobs** - `098188d` (feat)

## Decisions Made

See key-decisions in the frontmatter.

## Deviations from Plan

None - plan executed exactly as written. (The `replace_library` reload that the plan did not name explicitly was removed too, since it called `Store::reload`; this is the same change.)

## Issues Encountered

None. One of my own test assertions looked for the snapshot reason in the file name; the reason is stored inside the file, so the test reads it through `Store::snapshots()`.

## Verification

- `cargo test --manifest-path app/Cargo.toml --all-targets`: 75 + 77 passed, 0 failed
- `cargo test --manifest-path desktop/src-tauri/Cargo.toml --all-targets`: 15 passed, 0 failed
- `npm --prefix desktop run check`: 0 errors, 0 warnings
- `--self-test`: 43 of 43 checks passed, exit 0; `--import` with USERPROFILE set to a temp folder wrote `link-*.url`
- Acceptance greps: is_running 0, CLASSIC_OPEN/classic_open 0, `store.reload()` 0, `fn reload` 0, "elsewhere" 0, `nutrition_estimator` 5, `instance-` 2

## Known Stubs

None.

## Next Phase Readiness

Ready for 01-05 (make `app/` a library). The user's real shortcuts and README are repointed the first time the new desktop exe starts; 01-06 checks the Claude flow after a clean build and 01-07 fixes the recipe-box skill.

## Self-Check: PASSED

- FOUND: app/src/shortcut.rs fn repoint_old_shortcuts, desktop/src-tauri/src/lib.rs "--self-test"
- FOUND commits dfd2a59, 098188d
