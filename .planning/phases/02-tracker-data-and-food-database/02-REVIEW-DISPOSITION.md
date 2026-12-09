---
phase: 02-tracker-data-and-food-database
review: 02-REVIEW.md
fix_report: 02-REVIEW-FIX.md
updated: 2026-11-26
counts: { critical: 3, warning: 5, info: 4 }
---

# Phase 2 review disposition

Owner chose "fix critical and warnings" (2026-11-15). After the fixes: app 130 tests pass, desktop 31 pass, `npm run check` 0 errors.

| Finding | Severity | Disposition | Where |
|---------|----------|-------------|-------|
| CR-01 same-name My Food save overwrites another food | Critical | fixed (needs human check) | 3a8769f |
| CR-02 amount rounded before calories | Critical | fixed (needs human check) | dae4316 |
| CR-03 non-finite inbox numbers break library.json | Critical | fixed | 784c85b |
| WR-01 unbounded Retry-After | Warning | fixed | 436dc61 |
| WR-02 negative or absurd OFF values saved as ready | Warning | fixed | 7cf28c3 |
| WR-03 non-finite diary amount makes a month unreadable | Warning | fixed (write-side check; entry-side check left for Phase 3 diary commands) | f73032e |
| WR-04 restore replaces diary before library save | Warning | fixed (needs human check) | 5d537f5 |
| WR-05 Metric/US toggle mid-load leaves figures empty | Warning | fixed (no JS test framework; check by hand) | 96fb9fa |
| IN-01 build_foods.py claims SHA-256 checks it does not do | Info | open | |
| IN-02 in_estimator ignores calorie bit; parse_row accepts nan/inf | Info | open (no row affected today) | |
| IN-03 product can be listed twice (code compare differs) | Info | open | |
| IN-04 stale .bak after restore; contact email has no release gate; failed snapshot can write format 1 | Info | open (contact email is already a release blocker in STATE.md) | |

Kept on purpose: an inbox food with the same name still replaces the existing one; that is the inbox's update path.

## 02-08 review (2026-11-15, REVIEW.md rewritten for the 02-08 changes)

IDs below are from the new `02-REVIEW.md` and are prefixed `08-` so they do not collide with the rows above (the earlier review is at `git show 3e1ce2b:.planning/phases/02-tracker-data-and-food-database/02-REVIEW.md`). counts: { critical: 0, warning: 3, info: 3 }

| Finding | Severity | Disposition | Where |
|---------|----------|-------------|-------|
| 08-WR-01 My Food with no serving weight counted as a known zero | Warning | fixed 2026-11-26 (the line gets no weight, so it is skipped, never counted as 0) | 580ea3c |
| 08-WR-02 all-blank nutrition form saved as all-unknown hand-typed value; exports an empty tracker row | Warning | fixed 2026-12-09 (a blank form returns the recipe to its calculated estimate; test a_blank_nutrition_form_goes_back_to_the_estimate) | |
| 08-WR-03 page-imported nutrition is per serving but stored as the recipe total (pre-existing) | Warning | fixed (found already fixed 2026-12-09) | 0164c3f |
| 08-IN-01 second snapshot on first start overwrites the upgrade snapshot (same-second name) | Info | fixed (found already fixed 2026-12-09; same_second_snapshots_never_overwrite) | |
| 08-IN-02 in_estimator does not require calories | Info | open (same as IN-02 above) | |
| 08-IN-03 page values: thousands separators, no upper bound | Info | open | |

## Re-review after 02.1 (2026-11-17, REVIEW.md rewritten, base dd9d1a7)

Scope: 36 Phase 2 source files changed by 02.1 that no earlier review covered. counts: { critical: 1, warning: 3, info: 7 }.

| Finding | Severity | Disposition | Where |
|---------|----------|-------------|-------|
| CR-01 10 s updater timeout also applies to the installer download | Critical | skipped (false positive: tauri-plugin-updater 2.14.1 builds the `Update` with `timeout: None`, updater.rs:735, so the download has no timeout) | |
| WR-01 Segmented resize observer cancels the spring on every selection | Warning | fixed 2026-12-09 (the observer has its own effect; not seen running, the web build needs its WebAssembly built first) | |
| WR-02 half-failed inbox move imports files from both folders | Warning | fixed 2026-12-09 (an old-inbox file identical to one already in the new inbox or its Imported folder is left alone; test a_half_moved_inbox_imports_each_file_once) | |
| WR-03 barcode lookup follows redirects with the contact email in the User-Agent | Warning | fixed 2026-11-23 (the lookup uses `importer::secure_agent()`, which sets `redirects(0)`) | e8f4307 |
| IN-01 update gate misses some drafts; "Try again" inert while one is open | Info | partly fixed 2026-12-09 (an open Pantry edit now holds the update, and an install blocked by an open edit says so instead of doing nothing; Meals, Menus, Grocery dialogs and running timers are still not counted) | |
| IN-02 MOVED_FOLDERS read by position in three modules | Info | fixed 2026-12-09 (BACKUPS, TRACKER_EXPORTS, INBOX constants; a test pins each to its row) | |
| IN-03 dead update settings and UPDATE_REMIND_DAYS | Info | open | |
| IN-04 redundant old.exists() in take_waiting | Info | open | |
| IN-05 contact email stored in library.json travels with backups and sync | Info | open | |
| IN-06 per-machine old install leaves a toast on every launch | Info | open | |
| IN-07 data-manifest and key-canva tool edge cases | Info | open | |
