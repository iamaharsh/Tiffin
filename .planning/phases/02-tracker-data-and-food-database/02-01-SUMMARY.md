---
phase: 02-tracker-data-and-food-database
plan: 01
subsystem: storage
tags: [tracker, journal, nutrients, library-format, data-safety]
requires: []
provides:
  - recipe_box::tracker (Day, local_day, is_month_key, Journal, DiaryEntry, JournalMonth, Profile, JOURNAL_FORMAT)
  - model::Nutrients (seven Option<f32>, omitted when unknown) and MyFood.per_serving / piece / piece_g
  - LIBRARY_FORMAT 2 with an upgrade that waits for its snapshot
  - AppState.journal and mutate_journal in the Tauri shell
affects: [02-02, 02-03, 02-04, 02-06, 02-07, phase-03]
tech-stack:
  added: []
  patterns:
    - per-file save gate for journal files (re-read, copy damaged aside, never rotate damaged bytes into .bak)
    - unknown nutrient = missing key, never null or 0
key-files:
  created:
    - app/src/tracker/mod.rs
    - app/src/tracker/day.rs
    - app/src/tracker/journal.rs
  modified:
    - app/src/model.rs
    - app/src/storage.rs
    - app/src/lib.rs
    - app/src/labels.rs
    - app/src/inbox.rs
    - app/src/nutrition.rs
    - desktop/src-tauri/src/lib.rs
    - desktop/src-tauri/src/settings.rs
    - desktop/src/lib/api.ts
    - desktop/src/lib/SettingsPage.svelte
decisions:
  - "Journal files reuse storage::Problem and its refusal sentences, so a locked diary file shows the library's wording until Phase 3 adds diary-specific text."
  - "Journal history snapshots are best effort: a history folder that cannot be written never blocks logging food (the library's snapshot error does propagate)."
  - "DiaryEntry.grams and deleted_at are omitted when None, so month files contain no null at all."
  - "Newer .bak behind a damaged or missing main file locks the file as TooNew (mirrors the library)."
metrics:
  duration: about 1h 30m
  completed: 2026-11-14
status: complete
actuals:
  tokens: 16000
  tasks: 3
  commits: 3
plan_head_before: 40e5b3663a49cdb418b213cfd7b3b59d267a6f59
plan_head_after: c29bfb7c66856187cd8db61c1e274289fb45ff95
---

# Phase 2 Plan 01: Tracker storage, Nutrients and library format 2 Summary

Tracker data now has its own safe storage (`journal\YYYY-MM.json` plus `journal\profile.json`, atomic, `.bak`, dated damaged copy, newer-format guard), local-day keys that hold at 23:30 and across DST, and My Foods can hold "unknown" and a piece weight in library format 2.

## What was built

- **Task 1 (tracer), f8b3644.** `Nutrients` in `model.rs`; `tracker::day` (`Day::parse`, `local_day`, `is_month_key`); `tracker::journal` with the frozen `DiaryEntry` shape, lazy months and plain save; `storage::write_atomic` made `pub(crate)`; `AppState.journal` and `mutate_journal`. The desktop test shows an entry logged at 23:30 on 31 January (UTC-5) lands in `2026-01.json`, `2026-02.json` is never created, `library.json` is byte-identical, no library snapshot is taken, and a fresh `Journal` reads the entry back with sugar still unknown.
- **Task 2, 4f5de37.** `storage::quarantine` now names the copy from the file stem (`library-`, `2026-11-`, `profile-`) and `storage::newer_than` is shared. `Journal` got the guarded read (good, newer, damaged with `.bak` recovery, locked), the save gate (re-read, copy damaged aside first, refuse on a failed copy, never write a newer file), history snapshots (6 h window, 28 kept) and `months_on_disk`. A damaged or newer file locks only itself.
- **Task 3, c29bfb7.** `MyFood.per_serving` is `Nutrients`; `piece` and `piece_g` added; `LIBRARY_FORMAT = 2`. `Store::after_load` upgrades `format` and `app_version` only after its snapshot succeeded. `replace_library` saves in the current format. Labels and the inbox leave unfound values blank; the recipe estimator reads a My Food through `to_nutrition()` so recipe estimates are unchanged. Both newer-file fixtures are built from `LIBRARY_FORMAT + 1`. The Settings My Food editor starts every nutrient box empty and shows a dash for unknown calories.

## Verification

- `cargo test --manifest-path app/Cargo.toml --all-targets`: 91 passed, 2 ignored (pre-existing), no warnings.
- `cargo test --manifest-path desktop/src-tauri/Cargo.toml --all-targets`: 19 passed.
- `npm --prefix desktop run check`: 0 errors, 0 warnings (ran `npm ci` in the worktree first; `node_modules` is git-ignored).
- New tests, all `ok`: `model::tests::nutrients_unknown_is_omitted_and_sums_stay_unknown`; `tracker::day::tests::{day_23_30_files_on_the_local_day, day_across_dst_forward_and_back, parse_day_rejects_bad_dates}`; `tracker::journal::tests::{month_file_round_trip_and_bak, damaged_month_is_quarantined_not_rotated, damaged_month_with_good_bak_recovers, damage_found_at_save_is_copied_first, newer_month_is_not_rewritten, journal_months_ignore_bak_tmp_and_damaged_names, snapshots_once_per_window_and_pruned, profile_follows_the_same_rules}`; `storage::tests::{format1_library_loads_as_format2, failed_update_snapshot_blocks_the_format_upgrade}`; `labels::tests::a_value_the_label_lacks_stays_unknown`; desktop `tests::{journal_write_lands_in_its_month_file_and_leaves_the_library, older_backup_is_saved_in_this_format}`.
- Acceptance greps all met: no `library-damaged-` literal in `quarantine`, no `store.save`/`check_unlocked` in `mutate_journal`, no `today()` or `Store::` in tracker code, no `let _ = self.snapshot` in `after_load`, no zero-seeded nutrient in `SettingsPage.svelte`.

## Deviations from Plan

None that change behavior. Small, in-scope choices:

- The no-null assertion in `format1_library_loads_as_format2` checks the My Food's `per_serving` object, not the whole file, because other library fields (`last_sync` and similar) legitimately serialize as `null`.
- `DiaryEntry.grams` and `deleted_at` get `skip_serializing_if` so month files hold no `null` (the round-trip test asserts it).
- `labels::tests::a_value_the_label_lacks_stays_unknown` added for the "no sugar line gives None" assertion the plan asked for.

## Known limits (for later plans)

- A locked journal file returns the library's sentences (`DAMAGED`, `READ_ONLY`, `NO_SAFETY_COPY`), which say "library". Phase 3 should give the diary its own wording when it wires a screen.
- The Settings editor still uses `Partial<Nutrition>`; 02-07 moves it to `Nutrients`. `MyFood` in `api.ts` does not yet declare `piece` and `piece_g`; they pass through at runtime but 02-07 should add them to the type.
- T-02-26 accepted remainder stands: if the history folder cannot be written, the file stays format 1 for that session.

## Needs owner

- **Older executables on the same data or sync folder (D-16).** `LIBRARY_FORMAT` is now 2. Any build from before Phase 1's format guard has no "newer file" check, so if one is still run against `%APPDATA%\RecipeBox` or the sync folder it will re-save `library.json` and turn unknown My Food values into 0 and drop pieces. Builds from Phase 1 on open the library read-only. Confirm no pre-Phase-1 exe is still used on this data.

## Threat Flags

None. No new network endpoint, auth path or trust boundary beyond the planned journal files.

## Self-Check: PASSED

- Files exist: `app/src/tracker/mod.rs`, `app/src/tracker/day.rs`, `app/src/tracker/journal.rs`.
- Commits reachable from HEAD: f8b3644, 4f5de37, c29bfb7.
