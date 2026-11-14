---
phase: 01-cleanup-data-safety-and-security
verified: 2026-11-14T18:00:00Z
status: gaps_found
score: 4/6 must-haves verified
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
  - app/src/importer.rs
  - app/src/labels.rs
  - app/src/storage.rs
  - desktop/src-tauri/src/lib.rs
  - desktop/src-tauri/src/settings.rs
covered_digest: "v4:sha256:2a594294ec01c98032ca0a4d2f6082e3cbc3093fef967d70ec648be70c865eb1"
behavior_unverified: 1
overrides_applied: 0
gaps:
  - truth: "The user's library is never stripped by an older build (goal clause; SAFE-04 intent: a newer library is not re-saved without its newer fields)"
    status: failed
    reason: "Restoring a backup or Version History snapshot written by a newer build is not refused. read_backup and load_snapshot never look at library.format, and restore_backup and rollback assign the parsed Library and save it. Fields this build does not know are dropped, and the saved file keeps format > 1, so the next start opens it as TooNew and read-only. can_replace refuses TooNew, so the app cannot be unlocked from the UI. Confirmed in code and by grep: no ensure_not_newer or format check exists outside the load path and sync_folder. This is review finding CR-01, recorded as open in 01-REVIEW-DISPOSITION.md."
    artifacts:
      - path: "desktop/src-tauri/src/settings.rs"
        issue: "restore_backup (about line 229) and rollback (about line 250) never check the format of what they restore"
      - path: "app/src/storage.rs"
        issue: "read_backup (line 670) and load_snapshot (line 500) return a library whose format may exceed LIBRARY_FORMAT with no guard"
    missing:
      - "storage::ensure_not_newer(&Library) returning a refusal sentence; call it in restore_backup after read_backup and in rollback after load_snapshot, before replace_library touches state. Do not put it inside read_backup, since list_backups uses that."
      - "Test: a format 2 backup (and snapshot) is refused and library.json and .bak are byte-identical afterwards"
  - truth: "A save over a library.json that another program replaced with a newer file leaves the app locked (SAFE-04: opens read-only with an explanation)"
    status: partial
    reason: "Store::save returns Err(READ_ONLY) on that path but never sets problem or read_only, so the banner never shows and later edits keep changing memory and failing at save (review WR-02). The file on disk is not overwritten, so no data is lost, but the user gets no explanation."
    artifacts:
      - path: "app/src/storage.rs"
        issue: "line 408 returns READ_ONLY without calling self.too_new(...) / setting Problem::TooNew"
    missing:
      - "Set Problem::TooNew and read_only = true on that branch so check_unlocked refuses up front and the sidebar banner appears"
behavior_unverified_items:
  - truth: "After cargo clean, a recipe sent by Claude through the inbox folder or --import arrives in the desktop app as a review (SC5)"
    test: "From PowerShell in desktop run npm.cmd run tauri dev. Save a recipe link as a .url file into Documents\\Recipe Box Inbox, and separately run recipe-box-desktop.exe --import <link or recipe json>."
    expected: "Within a few seconds a review for the recipe appears in the window. The inbox README names recipe-box-desktop.exe. The Desktop and Start-menu shortcut targets are recipe-box-desktop.exe if they were recipe_box.exe before."
    why_human: "I confirmed the exe writes link-*.url into an isolated inbox and that inbox parsing tests pass, but nothing automated exercises the running window picking the file up (take_inbox through the Svelte review screen) or the real shortcuts."
human_verification:
  - test: "Damaged and recovery dialogs in the real webview"
    expected: "With library.json truncated in a scratch data folder (--data-dir), the sidebar banner shows, the dialog names the kept copy's location, Restore the Newest Backup and Start an Empty Library work, focus stays in the dialog, and long paths wrap."
    why_human: "Real webview dialogs and keyboard flow; executors could not run them (01-01, 01-07)."
  - test: "Newer-version library banner"
    expected: "Set format to 2 in a scratch library.json, start with --data-dir: the banner explains it, recipes can be viewed, every edit is refused, and library.json is unchanged afterwards."
    why_human: "Visual banner and refusal message in the UI."
  - test: "Real inbox and shortcut migration on first launch of the new exe"
    expected: "Old Recipe Box shortcuts that targeted recipe_box.exe now target recipe-box-desktop.exe; an exe started from target\\debug or target\\release must not repoint them (see WR-05)."
    why_human: "Touches the user's real shortcuts and Desktop folder."
  - test: "Label photo OCR through the UI with a path containing spaces and quotes"
    expected: "The nutrition numbers are read."
    why_human: "The crate tests ocr_reads_a_picture_whose_path_has_spaces_and_quotes and ocr_path_never_enters_the_script pass (I re-ran them), but the end-to-end screen was not exercised."
---

# Phase 1: Cleanup, Data Safety and Security Verification Report

**Phase Goal:** The Tauri desktop app is the only front end. The user's library is never overwritten by sample data or stripped by an older build, and imported URLs cannot reach local files or act as curl options.
**Verified:** 2026-11-14
**Status:** gaps_found
**Re-verification:** No, initial verification

The first and third clauses of the goal hold. One path breaks the second clause: restoring a backup or snapshot from a newer build. It is still open and I confirmed it in the code, not just in the review.

## Goal Achievement

### Observable Truths

The five ROADMAP success criteria are the contract. Truth 6 is derived from the goal sentence, because SC2 as worded covers only opening a newer library and not the restore path.

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | First run starts fresh; missing or damaged `library.json` with a good `.bak` recovers with a notice; a damaged file with no good backup is kept under a dated name, its location shown, and sample data is never saved over it | VERIFIED | `Store::load` (storage.rs:351-391) returns Missing only when neither file exists, restores from `.bak` with `Notice::Recovered`, and otherwise sets `Problem::Damaged` and `read_only`. `quarantine` (206-231) verifies the copy before anything is overwritten. `load_state` (desktop lib.rs:588) writes samples only for `Missing`. Tests pass: `load_missing_is_first_run`, `missing_main_good_bak_recovers_with_notice`, `load_bad_main_good_bak_recovers`, `load_damaged_keeps_the_file_and_locks`, `damaged_main_never_becomes_the_bak`, `uncopyable_damage_stays_locked`, desktop `damaged_library_is_never_replaced_by_samples`, `recovery_unlocks_a_damaged_library`. |
| 2 | A library written by a newer version opens read-only with an explanation and is not re-saved; the data folder stays `%APPDATA%\RecipeBox\` | VERIFIED | `read_library` uses the `Header` probe, so a newer file is detected even when the rest does not parse. `too_new` sets `Problem::TooNew` and `read_only`; the `.bak` is not read or touched. `DATA_FOLDER = "RecipeBox"` (storage.rs:38). Tests pass: `newer_library_opens_read_only_and_is_not_rewritten`, `missing_main_with_newer_bak_stays_read_only`, `newer_sync_file_is_not_merged`, desktop `newer_library_refuses_every_change`. Gaps in the same area are truth 6 and gap 2. |
| 3 | `file:///`, `ftp://`, a leading `-`, or a redirect to `file://` is refused with a message; normal http/https pages and photos import; label photos with spaces or quotes in the path read correctly | VERIFIED | `check_web_url` (importer.rs:115) runs inside `download()`, the single path behind `fetch` and `fetch_bytes`. It refuses leading dash, non-http(s) schemes and userinfo. Every redirect goes through `redirect_target`, which calls `check_web_url` again (MAX 5 hops). `vet_host` refuses local addresses and both backends connect only to the vetted address. `curl_args` puts `-q` first, then `--proto`, `--proto-redir`, `--max-redirs 0`, and ends with `-- <url>`. `ureq` is called directly nowhere else apart from the Open Food Facts lookup in labels.rs, which does not take imported links. OCR script reads `$env:RECIPEBOX_OCR_IMAGE`; `ocr_command` passes the path through `.env()`. Tests pass: `curl_reads_the_link_as_a_link`, `local_and_private_hosts_are_refused`, `redirect_targets_are_checked`, `ocr_path_never_enters_the_script`, `ocr_reads_a_picture_whose_path_has_spaces_and_quotes` (real Windows OCR run, re-run by me with the filter). |
| 4 | The egui app is gone: `app/` builds as a library with no egui, eframe or rfd; the classic banner and lock-out are gone; there is a root `.gitignore` | VERIFIED | `app/src/ui/`, `main.rs` and `instance.rs` do not exist. `app/Cargo.toml` has only `[lib]` and no egui, eframe or rfd. grep for `is_running`, `CLASSIC_OPEN` and `instance::` in `app/src`, `desktop/src` and `desktop/src-tauri/src` finds only a doc comment and the tauri single-instance plugin. Root `.gitignore` covers `target/`, `node_modules/`, `dist/` and personal data. |
| 5 | After `cargo clean`, a recipe sent through the inbox or `--import` still arrives in the desktop app; all crate and desktop tests pass, including the moved grocery tests | PRESENT_BEHAVIOR_UNVERIFIED | I ran `recipe-box-desktop.exe --import https://example.com/soup` with `USERPROFILE` pointed at a scratch folder: exit 0 and `Documents\Recipe Box Inbox\link-*.url` was written. `--self-test`: 43 of 43 passed. `cargo test`: app 75 passed, 2 ignored; desktop 15 passed. `groceries::tests::recipe_names_for_filter` and `which_items_go` run. `take_inbox` is registered and wrapped in api.ts. Not shown: the running window turning the dropped file into a review, which is in `behavior_unverified_items`. |
| 6 | No path in this build re-saves a newer library's data without its newer fields (goal clause "never stripped by an older build") | FAILED | `restore_backup` and `rollback` in desktop/src-tauri/src/settings.rs call `read_backup` / `load_snapshot` and then `replace_library` with no `format` check. `Library.format` is a plain serde field (model.rs:470), so a format-2 backup keeps format 2 after the unknown fields are dropped. The saved file then loads as `TooNew`, and `can_replace` (storage.rs:295) refuses `TooNew`, so the UI cannot recover it. The "before restore" snapshot and the original backup file still exist, so data is not irrecoverable, but the app is stuck read-only on stripped data. No `ensure_not_newer` or equivalent exists. `LIBRARY_FORMAT` is 1 today, so this is not reachable until a build with format 2 exists, but this phase's job is to have the guard in place before that happens. |

**Score:** 4/6 truths verified (1 present, behavior-unverified; 1 failed)

### Deferred Items

None. Phases 2 to 5 do not cover restore-time format checks (Phase 2 extends backup and restore for tracker files, but its criteria do not mention the newer-version guard).

### Required Artifacts

| Artifact | Expected | Status | Details |
|----------|----------|--------|---------|
| `app/src/storage.rs` | Four-state load, quarantine, save gate, TooNew | VERIFIED | Substantive and used by the shell. Restore-path guard missing (gap 1). |
| `app/src/importer.rs` | One validated download path | VERIFIED | Single `download()`, no other fetch route into pages or pictures. |
| `app/src/labels.rs` | OCR path through an environment variable | VERIFIED | `-EncodedCommand` plus `RECIPEBOX_OCR_IMAGE`. |
| `app/src/inbox.rs`, `app/src/shortcut.rs` | Inbox and shortcut work without the classic exe | VERIFIED | Tests pass; real shortcuts not exercised (human). |
| `app/src/groceries.rs` | Moved grocery tests | VERIFIED | Both tests present and passing. |
| `desktop/src-tauri/src/lib.rs`, `settings.rs` | Replace-library path, commands, `--import`, `--self-test` | VERIFIED with gap | Wired. The restore and rollback commands lack the format guard. |
| `.gitignore` | Root ignore file | VERIFIED | Present. |
| `app/src/ui/`, `main.rs`, `instance.rs` | Deleted | VERIFIED | Absent. |

### Key Link Verification

| From | To | Via | Status | Details |
|------|----|-----|--------|---------|
| `load_state` | `Store::load` | LoadOutcome match | WIRED | Samples only on `Missing`. |
| `mutate` / `mutate_keeping_undo` | `check_unlocked` | direct call | WIRED | lib.rs:363 |
| `replace_library` | `can_replace`, `clear_damage`, `save` | direct call | WIRED | No format check on what is passed in. |
| Svelte App | `pending_notice`, `start_empty` | api.ts invoke | WIRED | App.svelte:93, 583 |
| `fetch` / `fetch_bytes` | `check_web_url` | `download()` | WIRED | Plus re-check per redirect. |
| `ocr_command` | PowerShell | `.env("RECIPEBOX_OCR_IMAGE")` | WIRED | Path never in script text. |
| `restore_backup` / `rollback` | newer-format guard | none | NOT_WIRED | Gap 1. |

### Data-Flow Trace (Level 4)

| Artifact | Data Variable | Source | Produces Real Data | Status |
|----------|---------------|--------|--------------------|--------|
| Sidebar locked banner | `ov.locked` | `Problem::banner()` from `Store.problem` | Yes | FLOWING (not shown for the WR-02 branch) |
| Recovery dialog | `Notice` | `Store::take_notice` through `pending_notice` | Yes | FLOWING |

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
|----------|---------|--------|--------|
| App crate tests | `cargo test` in `app/` | 75 passed, 2 ignored. The doctest step fails because the gnu toolchain has no `rustdoc.exe`; the crate has no doctests, so this is environmental. | PASS |
| Desktop tests | `cargo test --lib` in `desktop/src-tauri` | 15 passed | PASS |
| OCR with spaces and quotes | `cargo test --lib ocr` | 2 passed | PASS |
| `--import` into an isolated profile | `USERPROFILE=<scratch> recipe-box-desktop.exe --import https://example.com/soup` | exit 0, `link-*.url` written | PASS |
| `--self-test` | `recipe-box-desktop.exe --self-test` | 43 of 43 passed | PASS |
| Restore of a newer-format backup is refused | grep for `ensure_not_newer` / format check in settings.rs and storage.rs | none found | FAIL |

I did not run `npm run check` myself; the 0 errors result comes from the post-merge gate stated in the request.

### Probe Execution

Step 7c: SKIPPED (no probe scripts are declared by the plans and `scripts/` does not exist).

### Requirements Coverage

All 13 IDs from the request are claimed by plan frontmatter and listed as Complete in REQUIREMENTS.md. No orphaned requirement maps to Phase 1.

| Requirement | Source Plan | Description | Status | Evidence |
|-------------|-------------|-------------|--------|----------|
| CLEAN-01 | 01-05, 01-06 | egui app and its dependencies removed | SATISFIED | `app/` is lib-only; no egui, eframe or rfd anywhere |
| CLEAN-02 | 01-04 | coexistence code removed | SATISFIED | No `is_running`, classic banner or reload-before-write |
| CLEAN-03 | 01-04, 01-06, 01-07 | Claude inbox and `--import` still arrive; skill points at the desktop app | SATISFIED (file arrival) / NEEDS HUMAN (window pickup, skill outside repo) | `--import` run by me; window pickup in `behavior_unverified_items` |
| CLEAN-04 | 01-05, 01-06 | tests moved, not lost, and passing | SATISFIED | 75 + 15 pass; grocery tests present |
| CLEAN-05 | 01-01 | root `.gitignore` | SATISFIED | Present |
| SAFE-01 | 01-01 | missing library: fresh start or restore from `.bak` | SATISFIED | Tests listed under truth 1 |
| SAFE-02 | 01-01 | unreadable library kept under a dated name, never overwritten by samples | SATISFIED | `quarantine`, `damaged_library_is_never_replaced_by_samples` |
| SAFE-03 | 01-01 | damaged main recovers from `.bak`; damaged file never rotated into `.bak` | SATISFIED | `damaged_main_never_becomes_the_bak`, `damage_found_later_never_reaches_the_bak` |
| SAFE-04 | 01-02 | newer library opens read-only, not re-saved without newer fields | PARTIAL | Load path satisfied. Restore and rollback re-save newer data stripped (gap 1); save-time newer-file detection does not lock (gap 2). |
| SAFE-05 | 01-01 | data folder stays `%APPDATA%\RecipeBox\` | SATISFIED | `DATA_FOLDER` |
| SEC-01 | 01-03 | only http/https in the shared download function | SATISFIED | `check_web_url` in `download()` |
| SEC-02 | 01-03 | curl cannot read a URL as an option or follow to `file://` | SATISFIED | `curl_args` ordering and flags, tests |
| SEC-03 | 01-03 | OCR helper does not paste paths into script text | SATISFIED | environment variable, tests |

### Anti-Patterns Found

I grepped the changed files for debt markers (`TBD`, `FIXME`, `XXX`). None blocks beyond the gaps above. The open review findings that matter to the phase goal:

| File | Line | Pattern | Severity | Impact |
|------|------|---------|----------|--------|
| desktop/src-tauri/src/settings.rs | 229-259 | No format guard on restore or rollback (CR-01) | BLOCKER | Gap 1 |
| app/src/storage.rs | 408 | Refusal without lock (WR-02) | WARNING | Gap 2 |
| desktop/src-tauri/src/settings.rs | 264-271 | `start_empty` allowed on a healthy library, no snapshot (WR-01) | WARNING | A direct invoke empties a healthy library; the old copy lives only in `.bak` until the next save |
| app/src/storage.rs | 793-811 | Unreadable sync file treated as absent and overwritten (WR-03) | WARNING | Another device's newer edits in the shared file can be lost |
| desktop/src-tauri/src/lib.rs | 603-613 | Estimator refresh runs even if its snapshot failed (WR-06) | WARNING | Saved nutrition numbers changed without a recoverable copy |
| desktop/src-tauri/src/lib.rs | 687-692 | Shortcut repoint follows dev builds (WR-05) | WARNING | Real shortcuts can end up pointing at `target\debug` |
| desktop/src-tauri/src/lib.rs, main.rs | 651-677 | Release build prints nothing for `--self-test` / `--import` (WR-04) | WARNING | The README promises output; the exit code still works |

`01-REVIEW-DISPOSITION.md` records all 11 review findings as `open`. Nothing has been triaged.

### Human Verification Required

See the `human_verification` list in the frontmatter (4 items) and the `behavior_unverified_items` entry (1 item). They cover the real webview dialogs and keyboard flow, the newer-version banner, the real inbox and shortcut migration on first launch, and label-photo OCR through the UI.

### Gaps Summary

Two gaps, one of which blocks the goal.

1. **Restoring a newer-build backup or snapshot strips it and locks the app (BLOCKER, CR-01).** The goal says the library is never stripped by an older build. The load, save and sync paths enforce that. The restore and rollback paths do not, and `list_backups` includes the sync folder, so a backup from a newer build is offered to the user. The fix is small: one `ensure_not_newer` function in `storage.rs`, called in two places in `settings.rs`, plus one test that checks `library.json` and `.bak` are unchanged. It is not reachable today because the format is still 1, so the risk is forward-looking, but SAFE-04 was meant to close it before a second format exists.
2. **Save-time refusal does not lock (WR-02).** No data is lost. The user sees no banner and loses edits on exit. Fix with the same two-line lock used on load.

The other warnings (WR-01, 03, 05, 06) are real data-safety or shortcut issues but sit outside the three goal clauses. Treat them as follow-ups. WR-01 and WR-03 are cheap enough to fix in the same closure round.

To close: run `/gsd-plan-phase 01 --gaps`. After the fix, re-verify gap 1 and 2 and run the human checks.

---

_Verified: 2026-11-14_
_Verifier: Claude (gsd-verifier)_
