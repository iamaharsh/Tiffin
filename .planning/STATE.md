---
gsd_state_version: "1.0"
current_phase: 02
current_phase_name: Tracker Data and Food Database
status: executing
stopped_at: Phase 2 UI-SPEC approved
last_updated: "2026-11-15T04:57:55.618Z"
last_activity: 2026-11-14
last_activity_desc: Phase 01 complete, transitioned to Phase 2
state_head: c2ca9de4bc877c3fbb31476adc6819350cd193fe
progress:
  total_phases: 5
  completed_phases: 1
  total_plans: 15
  completed_plans: 8
  percent: 20
---

# Project State

## Project Reference

See: .planning/PROJECT.md (updated 2026-11-14)

**Core value:** Your recipe library and food diary are never lost or silently corrupted, and logging what you ate gives correct calories and macros against a target that fits your goals.
**Current focus:** Phase 2 — Tracker Data and Food Database

## Current Position

Phase: 02 (Tracker Data and Food Database) — READY TO EXECUTE
Plan: 2 of 7
Status: Executing (paused: low system memory after 02-01)
Last activity: 2026-11-14 — 02-01 complete (tracker storage, Nutrients, library format 2)

Progress: [██░░░░░░░░] 20%

## Performance Metrics

**Velocity:**
- Total plans completed: 8
- Average duration: -
- Total execution time: 0 hours

**By Phase:**

| Phase | Plans | Total | Avg/Plan |
|-------|-------|-------|----------|
| 01 | 8 | - | - |

**Recent Trend:**
- Last 5 plans: -
- Trend: -

*Updated after each plan completion*
**Per-Plan Metrics:**

| Plan | Duration | Tasks | Files |
|------|----------|-------|-------|
| Phase 01 P01 | 13 min | 2 tasks | 8 files |
| Phase 01 P02 | 12 min | 2 tasks | 5 files |
| Phase 01 P03 | 46 min | 3 tasks | 3 files |
| Phase 01 P04 | 25 min | 2 tasks | 9 files |
| Phase 01 P05 | 20 min | 2 tasks | 8 files |
| Phase 01 P06 | 20 min | 2 tasks | 10 files |
| Phase 01 P07 | 25 min | 3 tasks | 8 files |
| Phase 01 P08 | 27 min | 3 tasks | 2 files |

## Accumulated Context

### Decisions

Decisions are logged in the Key Decisions table in PROJECT.md.
Recent decisions affecting current work:

- Roadmap: the research's 10 phases are merged into 5 (coarse); within each phase, logic in the crate comes before screens
- Phase 1: egui removal starts only after the four-state `Store::load` has landed
- Phase 2: tracker data goes in `journal\` month files plus `profile.json`, not in `library.json`; diary days are local `YYYY-MM-DD` strings; nutrients are `Option` (unknown is never 0)
- Phase 2: a custom food is a My Food (one list)
- Phase 4: exercise adds net `(MET − 1) × kg × hours`, labelled in the app
- [Phase 01]: Save gate never treats an uninspectable library.json as absent; it must read as good or be copied first
- [Phase 01]: replace_library is the only write path that bypasses mutate (way out of the damaged state)
- [Phase 01]: Save gate refuses (READ_ONLY) a library.json that turns out to be a newer format while the app is open, instead of rotating it into .bak
- [Phase 01]: Newer-ness is decided by the existing format field only, read from a Header before the full parse (D-07, no new field)
- [Phase 01]: Downloads: redirects are followed only by download(), each target re-checked; a host name is resolved once and both ureq and curl connect to that checked address
- [Phase 01]: Label OCR runs as an encoded PowerShell command with the image path in RECIPEBOX_OCR_IMAGE; the script catches its own errors so stderr stays plain text
- [Phase 01]: Nutrition refresh in load_state leaves modified unchanged (refresh_estimates would bump it and win every sync conflict)
- [Phase 01]: Old shortcuts are repointed on a background thread at start; PowerShell gets values only through RB_* environment variables
- [Phase 01]: Grocery tests moved into app/src/groceries.rs before main.rs was deleted; app/ is now a logic-only library (no egui, eframe, rfd, [[bin]])
- [Phase 01]: 01-06: classic window sources (app/src/ui) deleted with git rm; clean-build checks recorded, human check on real inbox/shortcuts left for end-of-phase verification
- [Phase 01]: 01-07: recipe-box skill names the release desktop exe and the inbox README; recovery dialog buttons use aria-disabled so focus is kept
- [Phase 01]: 01-08: ensure_not_newer checks Library.format in the two restore paths, not read_backup, so newer backups stay listed
- [Phase 01]: 01-08: Start Empty refused unless Problem::Damaged (inside replace_library); unreadable sync file returned as Err, only NotFound is a first sync

- [Phase 02 research]: LIBRARY_FORMAT is bumped with the new Option nutrient fields, so older builds open read-only instead of stripping them (owner prefers Claude decides; chosen for data safety)
- [Phase 02 research]: FNDDS mixed dishes stay out of the recipe nutrition estimator; only food search and the diary use them
- [Phase 02]: Open Food Facts User-Agent is Tiffin/<version> (harshb123456@outlook.com); used only for OFF requests

### Pending Todos

None yet.

### Blockers/Concerns

- [Phase 1] the data folder `%APPDATA%\RecipeBox\` must not be renamed through the Tiffin rebrand
- [Phase 1] labels::open_food_facts still uses its own ureq call (accepted risk T-01-15); move it onto the shared download() in Phase 5 (05-01)
- [Resolved 2026-11-14] Phase 2: the owner gave the Open Food Facts User-Agent contact address: harshb123456@outlook.com
- [Phase 2, owner decision pending] TRK-03 vs recipe estimates: recipe totals still count an unknown fiber, sugar or sodium as 0 (current behaviour, kept by 02-01/02-03). Owner picks (a) carry unknown through recipe totals (adds a plan 02-08) or (b) amend TRK-03 to exclude recipe estimates this milestone. Phase 2 verification cannot pass TRK-03 until this is settled.
- [Phase 2, owner question, non-blocking] Does a Recipe Box exe built before Phase 1 still run against the same data or sync folder? It has no newer-format guard (CONTEXT D-16).
- [Phase 2, owner check] Confirm the OFF contact address may sit as plain text in the code and binary (CONTEXT D-09 amended to match the 2026-11-14 decision).
- Phase 4: the Compendium licence asks that MET values not be altered; email the maintainers before any public release
- Phase 5: needs 3-5 real barcode photos and 10-20 real nutrition-label photos from the user; the USDA and CNF licence wording must be confirmed before release

## Deferred Items

Items acknowledged and deferred at milestone close, most recent first:

| Category | Item | Status | Deferred At | Milestone |
|----------|------|--------|-------------|-----------|
| *(none)* | | | | |

## Session Continuity

Last session: 2026-11-14T23:57:01.636Z
Stopped at: Phase 2 UI-SPEC approved
Resume file: .planning/phases/02-tracker-data-and-food-database/02-UI-SPEC.md
