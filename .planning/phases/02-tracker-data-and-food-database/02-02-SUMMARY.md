---
phase: 02-tracker-data-and-food-database
plan: 02
subsystem: storage
tags: [backup, restore, privacy, journal, settings]
requires: [02-01]
provides:
  - tracker::journal::{JournalBundle, bundle_from_disk, check_bundle, restore_bundle}
  - BackupFile.journal (optional, omitted when None) and storage::parse_backup
  - backup_into (full backup plus library-only sync copy), restore scope, picked-file answer
affects: [02-03, phase-04]
tech-stack:
  added: []
  patterns:
    - the sync copy of a backup is written with journal None (PRIV-01), proven by a sentinel test
    - a hostile month key is rejected before it can become a path (check_bundle, never sanitised)
key-files:
  created: []
  modified:
    - app/src/tracker/journal.rs
    - app/src/storage.rs
    - desktop/src-tauri/src/settings.rs
    - desktop/src/lib/api.ts
    - desktop/src/lib/SettingsPage.svelte
decisions:
  - "Unique backup names (' (2)', ' (3)') went into Task 1 rather than Task 2, because the Task 1 test writes two backups into one folder in one minute."
  - "restore_bundle removes the .bak of a month or profile it removes, so a removed month cannot come back through the .bak recovery path; the originals are in the restore-<stamp> copy folder."
  - "The has-diary answer for a picked file comes from the existing backups command (picked argument); no command was registered in lib.rs."
metrics:
  duration: about 1h 10m
  completed: 2026-11-15
status: complete
actuals:
  tokens: 14000
  tasks: 3
  commits: 3
plan_head_before: 324cf466b406285e66ae9e6dca2099c8ea92f8b5
plan_head_after: 1d0583b22119d6bb2fdfde9869490ae942c950bc
---

# Phase 2 Plan 02: Backups carry the diary, restore chooses the scope, the sync folder stays diary-free Summary

Back Up Now now puts every readable diary month and the profile into the backup file, the copy placed in the sync folder is library-only, and restore offers "recipes only" or "everything" with a verified copy of the current diary taken first.

## What was built

- **Task 1 (tracer), 39f507a.** `JournalBundle`, `bundle_from_disk` (reads every month on disk plus profile.json; a damaged or newer file is left out and named; None when nothing was read), `BackupFile.journal`, unique backup names, `parse_backup`, and `list_backups` returning a has-diary flag. `backup_into` writes the full backup into the backups folder and the sync copy with `journal: None`. Test `sync_folder_backup_has_no_journal` plants `SENTINEL-DIARY-7731`, finds it in the backups-folder file, finds neither it nor the word "journal" in the sync file, and checks the damaged-month and no-journal cases.
- **Task 2, 9a7e780.** `check_bundle` and `restore_bundle` (copy every journal file into `journal\history\restore-<stamp>\`, compare sizes, then write, then remove what the backup lacks). `restore_file(state, file, everything, backups)` checks the diary before anything changes, writes a full backup of the current state into the backups folder, then swaps inside `replace_library` and reopens `st.journal`. `restore_backup` takes `scope` ("recipes" default, "everything", anything else is "Unknown restore choice."). `backups` takes `picked` and answers for one chosen file; `backups` and `snapshots` now return `Result`. `rollback_to` is unchanged and a test shows it leaves the diary alone.
- **Task 3, 1d0583b.** The restore dialog shows the two radios (Recipes only preselected) only when the backup has a diary, a single confirm with the "made before the food diary existed" line otherwise, and the primary label follows the choice. Backup rows show "diary included". Backup lead, Version History line and the Sync tab "Stays on this PC" note use the UI-SPEC section 7 and 8 copy. `chooseBackup` asks `api.pickedBackup(text)`; the page parses no backup JSON.

## Verification

- `cargo test --manifest-path app/Cargo.toml --all-targets`: 92 passed, 2 ignored (pre-existing).
- `cargo test --manifest-path desktop/src-tauri/Cargo.toml --all-targets`: 26 passed.
- `npm --prefix desktop run check`: 0 errors, 0 warnings.
- New tests, all `ok`: desktop `settings::tests::{sync_folder_backup_has_no_journal, old_backup_without_journal_restores_and_leaves_diary, restore_recipes_only_leaves_the_diary, restore_everything_copies_journal_first, bad_diary_in_backup_changes_nothing, rollback_never_touches_the_diary, picked_backup_reports_its_diary}`; the existing newer-backup refusal test passes with the new signature; app `storage::tests::two_backups_in_one_minute_both_survive`.
- Acceptance greps met: `check_bundle` appears before `replace_library` in `restore_file`; no `restore_bundle` or `journal_dir` in `rollback_to`; neither `backups` nor `snapshots` returns a bare `Vec<Saved>`; no `JSON.parse` or `hasDiary` in the page.

## Deviations from Plan

None that change behavior. Small, in-scope choices:

- Unique backup names and their test were done in Task 1 (the Task 1 test needs two backups in one folder in one minute). `restore_bundle` and `check_bundle` were written in the same pass as Task 1's journal.rs edit and committed with it; Task 2 added their callers and tests.
- `restore_bundle` also removes `<key>.json.bak` for a month (or the profile) it removes, so the `.bak` recovery path cannot bring a removed month back. The copy folder has the originals.
- "diary included" sits under the recipe count in the same cell (the cell is a column), not on the same line.

## Known limits

- TRK-05 is partly covered, as planned: the diary month files and profile.json are the only tracker data that exist now. Phase 4 extends `bundle_from_disk`, `check_bundle`, `restore_bundle` and these tests to exercise and body records.
- While the library is damaged, "Everything" skips the pre-restore backup (`backup_parts` refuses) and relies on the verified file copy in `restore_bundle`.
- The restore dialog layout, radio focus order and copy placement are not yet seen in the running app (the plan's human check was not run here; no `tauri dev` on this low-RAM machine). Check it at the end of the phase with `--data-dir` on a copy.

## Threat Flags

None. No new endpoint or trust boundary beyond those in the plan's threat model (T-02-05 to T-02-09 are mitigated and tested).

## Self-Check: PASSED

- Files exist: `app/src/tracker/journal.rs`, `app/src/storage.rs`, `desktop/src-tauri/src/settings.rs`, `desktop/src/lib/api.ts`, `desktop/src/lib/SettingsPage.svelte`.
- Commits reachable from HEAD: 39f507a, 9a7e780, 1d0583b.
