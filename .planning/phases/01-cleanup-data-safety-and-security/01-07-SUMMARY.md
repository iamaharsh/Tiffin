---
phase: 01-cleanup-data-safety-and-security
plan: 07
subsystem: docs-and-ui-review
tags: [docs, skill, svelte, accessibility, review]
status: complete

requires:
  - phase: 01-04
    provides: "inbox README naming the desktop exe, --import and --self-test in the desktop exe"
  - phase: 01-06
    provides: "classic window deleted, logic-only crate"
provides:
  - "recipe-box skill that runs recipe-box-desktop.exe --import and points to the inbox README"
  - "six codebase docs and desktop/README.md that describe one front end"
  - "merged finishing UI review of the phase's Svelte changes, with the accessibility fixes applied"
affects: []

actuals:
  tokens: 9000
  tasks: 3
  commits: 2
plan_head_before: 3ec0d3be97f4b5bd4fd1a364d9b1528a238d2695
plan_head_after: 673e48f8d10b60004ee15297fb90feaaffd27bab

key-files:
  created: []
  modified:
    - .planning/codebase/ARCHITECTURE.md
    - .planning/codebase/STRUCTURE.md
    - .planning/codebase/CONVENTIONS.md
    - .planning/codebase/TESTING.md
    - .planning/codebase/STACK.md
    - .planning/codebase/INTEGRATIONS.md
    - desktop/README.md
    - desktop/src/App.svelte
    - "$HOME/.claude/skills/synced/1ee28446-.../recipe-box/SKILL.md (outside the repo, not committed)"

key-decisions:
  - "The skill names the release exe built from this phase's code (desktop/src-tauri/target/release/recipe-box-desktop.exe); no installed app exists yet"
  - "Recovery buttons use aria-disabled plus a guard instead of disabled, so keyboard focus is not dropped while a recovery runs"

requirements-completed: [CLEAN-03]

coverage:
  - id: D1
    description: "The recipe-box skill sends web pages through the desktop exe and the .url file stays preferred"
    requirement: CLEAN-03
    verification:
      - kind: command
        ref: "tauri build --no-bundle; recipe-box-desktop.exe --import https://example.com/soup with USERPROFILE set to a temp folder wrote link-*.url into its Recipe Box Inbox; grep -c recipe_box.exe SKILL.md = 0"
        status: pass
    human_judgment: false
  - id: D2
    description: "Codebase docs and desktop README describe one front end"
    verification:
      - kind: command
        ref: "grep -cE 'eframe|rfd|cfg\\(feature|instance::is_running|app/src/main\\.rs|app/src/ui/' over the six docs = 0; grep -ciE 'classic window is open|Still classic-only|without its egui window' desktop/README.md = 0"
        status: pass
    human_judgment: false
  - id: D3
    description: "UI review fixes keep D-01, D-03, D-04 and D-05 intact"
    verification:
      - kind: command
        ref: "npm run check (0 errors); cargo test --all-targets in desktop/src-tauri (15 passed)"
        status: pass
    human_judgment: true
    rationale: "Keyboard flow, focus and contrast in the running webview (the 01-01 Task 2 folder checks) were not run by this executor; see Pending human check"
---

# Phase 1 Plan 07: Skill, docs and finishing UI review Summary

The recipe-box skill now sends web links through the desktop exe, the codebase docs and desktop README describe a single Tauri front end, and the phase's Svelte changes have had both finishing reviewers with the accessibility findings fixed.

## What was done

**Task 1 - skill (no repo commit; file is outside the repo).** Rebuilt the release exe with `npm --prefix desktop run tauri -- build --no-bundle` (finished in 2m 21s, newer than `lib.rs` and `storage.rs`). In the skill's web-page section only, the command that ran `app\target\debug\recipe_box.exe` now runs the desktop exe, and one sentence says the app keeps the exact command in the README in the inbox folder (rewritten on every start). "Prefer the `.url` file" is kept.

- Exe named: `C:\Users\Harsh\Documents\RecipeStorageApp\desktop\src-tauri\target\release\recipe-box-desktop.exe` (the release build from this phase; no installed app exists, so it is not the installed one).
- Before (line 55): `"C:\Users\Harsh\Documents\RecipeStorageApp\app\target\debug\recipe_box.exe" --import "https://the-recipe-page"`
- After (lines 55-56): `"C:\Users\Harsh\Documents\RecipeStorageApp\desktop\src-tauri\target\release\recipe-box-desktop.exe" --import "https://the-recipe-page"` followed by `(the app also keeps the exact command in the README in the inbox folder, and rewrites it on every start, so check there if the path above does not exist)`.
- Verified: running that exact path with `USERPROFILE` set to a temp folder dropped `Documents/Recipe Box Inbox/link-<n>.url`.

**Task 2 - docs (commit 5dad0bd).** ARCHITECTURE, STRUCTURE, CONVENTIONS, TESTING, STACK, INTEGRATIONS and desktop/README.md rewritten in place: one shell, modules declared once in `app/src/lib.rs`, no egui feature, `mutate` refuses only while damaged or newer (`Store::check_unlocked`, `Problem`, `DAMAGED`, `READ_ONLY`), `--import` and `--self-test` belong to recipe-box-desktop, tests run with `cargo test --all-targets`. ARCHITECTURE keeps one line that the classic egui app was removed in Phase 1. The README's classic-only and two-apps paragraphs are gone and it documents `--import`, `--self-test` and `--data-dir`. CONCERNS.md and `.claude/CLAUDE.md` untouched (verified against the baseline commit).

**Task 3 - review (commit 673e48f).** Head before Task 3: `5dad0bd`.

## UI review

Reviewers: web-design-guidelines (rules fetched from the Vercel source) and Impeccable `audit` (source scan plus detector). Impeccable `critique` ran DEGRADED, single-context: no sub-agent or browser tool was available, so it is a source-level UX read of the recovery dialogs only and no snapshot was saved.

| # | Finding | File:line | Severity | Reviewer | Outcome |
|---|---------|-----------|----------|----------|---------|
| 1 | Choice buttons use `disabled` while a recovery runs, so a focused button drops keyboard focus; and there is no in-progress feedback | App.svelte:575-583 | High (a11y) | both | Fixed: `aria-disabled` + `if (recovering) return` guard + `role="status"` line "Restoring your library…" |
| 2 | File paths (`kept`, `file`) in the three notices have no break points and can overflow the dialog | App.svelte:548-570 | High (content handling) | web-design-guidelines | Fixed: `.msg` class with `overflow-wrap: anywhere` (also replaces repeated inline styles) |
| 3 | `chooseBackupFile` has no try/catch around `f.text()` (project convention: every await handled) | App.svelte:~133 | Medium | Impeccable | Fixed: errors go to `fail()` |
| 4 | Restore buttons in sentence case, others in Title Case | App.svelte:575,579 | Low | web-design-guidelines | Fixed |
| 5 | Damaged notice offers four choices at equal visual weight; the destructive "Start an Empty Library" is not demoted and nothing marks the safest option | App.svelte:572-584 | Medium (UX) | Impeccable critique (degraded) | Listed; the four choices are locked by D-18, a hierarchy change is a design decision for the user |
| 6 | Esc and backdrop silently do nothing on the damaged notice, with no hint why | App.svelte:566 | Low | Impeccable critique (degraded) | Rejected for D-01 (must stay blocking); the body text already says nothing is saved until a choice |
| 7 | Emptied fallback branch renders a blank main area while a page's data loads, no loading state | App.svelte:455 | Low | Impeccable critique (degraded) | Listed; outside the changed behaviour (D-05 style: not a lock issue) |
| 8 | Locked banner uses `role="status"` on an element inserted with its content, so it may not be announced when the lock appears mid-session | Sidebar.svelte:132 | Low | Impeccable | Listed; banner must stay while locked (D-04), role is harmless |
| 9 | Spring easing keyframe on a sidebar element (detector advisory) | Sidebar.svelte:205 | Low | Impeccable detector | Listed; not in lines this phase changed |
| 10 | Touch targets are 34px high (below 44px) | App.svelte:605 | Low | Impeccable | Listed; desktop only this milestone, above WCAG 2.2 AA minimum of 24px |
| 11 | Empty `role="status"` paragraph adds one 12px flex gap in the dialog at rest | App.svelte:585 | Low | self-review of fix 1 | Listed |

No disagreements between reviewers. Contrast of the locked banner (`--warn` on `--warn-wash`, about 4.6:1 in light mode, dark pair is lighter) passes by token values; not measured in the running app. No hard-coded colours added (`grep -c "#[0-9a-fA-F]\{6\}" Sidebar.svelte` = 0). Sidebar.svelte needed no change.

D-01, D-03, D-04 and D-05 are intact: the damaged notice's `onclose` is still a no-op, the recovered and replaced notices still close with OK, the banner is unchanged, and the lock is still enforced in Rust.

## Deviations from Plan

**1. [Rule 3 - Blocking] Verify command pattern did not work in this shell**
- **Found during:** Task 1
- **Issue:** the plan's `grep -oE 'C:\\[^"]*recipe-box-desktop\.exe'` printed nothing here (empty EXE), though the skill contains the path.
- **Fix:** extracted the same path with `grep -o 'C:.*recipe-box-desktop.exe'` and ran the same import check with `USERPROFILE` as a Windows path.
- **Files modified:** none.

**2. [Rule 1 - Bug] Extra fixes beyond the findings list**
- The backup-file read error handling (finding 3) was a missing try/catch in code this phase added.

**Total deviations:** 2 (1 blocking, 1 bug). **Impact:** none on scope.

## Pending human check

Not done by this executor (it cannot drive the running webview): repeat the two 01-01 Task 2 folder checks (a `library.json` holding only `{"recipes": [`, then a damaged `library.json` with a good `library.json.bak`) with `npm.cmd run tauri -- dev -- -- --data-dir "<folder>"`, and use Tab, Enter and Space only. Expect: every dialog button reachable, focus starts inside the dialog, the damaged notice does not close on Esc, the recovered notice closes and does not return on the next start, and the sidebar banner is readable in light and dark mode. Also check that while a recovery runs, focus stays on the button you pressed and the status line reads "Restoring your library…".

## Notes for the user

- `.claude/CLAUDE.md` still describes the classic egui app and should be regenerated (this plan was told not to edit it).
- The edited recipe-box skill lives in the synced skills folder and is not saved to your Claude account. If the skill is managed there, upload the edited version, or a later sync can bring the old text back.

## Known Stubs

None.

## Threat Flags

None.

## Self-Check: PASSED

- FOUND: commits 5dad0bd and 673e48f (ancestors of HEAD)
- FOUND: the six docs, desktop/README.md and desktop/src/App.svelte modified; SKILL.md contains `recipe-box-desktop.exe` (1) and "Prefer the" (1), `recipe_box.exe` (0)
- Docs grep = 0, README grep = 0, `npm run check` 0 errors, `cargo test --all-targets` 15 passed
