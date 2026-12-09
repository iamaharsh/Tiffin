---
gsd_state_version: "1.0"
milestone: v0.2.0
current_phase: 05
current_phase_name: Scanning, Insights and Release
status: complete
stopped_at: Milestone 1 complete (Phase 5 done 2026-11-23)
last_updated: "2026-11-27T02:51:28Z"
last_activity: 2026-11-23
last_activity_desc: Phase 5 complete; Tiffin 0.4.0 released
state_head: 1c0ff6efa18d91452d2198950c52c998fb71f8b2
progress:
  total_phases: 6
  completed_phases: 6
  total_plans: 51
  completed_plans: 51
---

# Project State

## Project Reference

See: .planning/PROJECT.md (updated 2026-11-17)

**Core value:** Your recipe library and food diary are never lost or silently corrupted, and logging what you ate gives correct calories and macros against a target that fits your goals.
**Current focus:** Milestone 1 complete (all 6 phases in ROADMAP.md). Milestone 2 (web) is tracked in `.planning/MILESTONE-2-WEB.md`, not here.

## Current Position

Phase: 05 (Scanning, Insights and Release) — COMPLETE
Plan: 3 of 3
Status: Milestone 1 complete — Phase 4 on 2026-11-20 (verification gaps closed), Phase 5 on 2026-11-23
Last activity: 2026-11-23 — Phase 5 complete; Tiffin 0.4.0 released

Progress: [██████████] 100%

## Performance Metrics

**Velocity:**
- Total plans completed: 51
- Average duration: -
- Total execution time: 0 hours

**By Phase:**

| Phase | Plans | Total | Avg/Plan |
|-------|-------|-------|----------|
| 01 | 8 | - | - |
| 02.1 | 17 | - | - |
| 02 | 8 | - | - |
| 03 | 5 | - | - |
| 04 | 10 | - | - |
| 05 | 3 | - | - |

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
| Phase 02 P02 | 70 min | 3 tasks | 5 files |
| Phase 02 P03 | 30 min | 2 tasks | 4 files |
| Phase 02 P04 | 55 min | 2 tasks | 7 files |
| Phase 02 P05 | 30 min | 3 tasks | 6 files |
| Phase 02 P06 | 25 min | 2 tasks | 9 files |
| Phase 02 P07 | 18 min | 3 tasks | 9 files |
| Phase 02 P08 | 40 min | 2 tasks | 11 files |
| Phase 02.1 P01 | 20 min | 2 tasks | 7 files |
| Phase 02.1 P03 | 25 min | 3 tasks | 6 files |
| Phase 02.1 P04 | 15 min | 3 tasks | 9 files |
| Phase 02.1 P06 | 20 min | 2 tasks | 5 files |
| Phase 02.1 P07 | 25 min | 3 tasks | 1 files |
| Phase 02.1 P02 | 15 min | 2 tasks | 4 files |
| Phase 02.1 P05 | 35 min | 3 tasks | 60 files |
| Phase 02.1 P08 | n/a | 3 tasks | 9 files |
| Phase 02.1 P09 | 45 min | 2 tasks | 10 files |
| Phase 02.1 P10 | 20min | 3 tasks | 8 files |
| Phase 02.1 P12 | 25 min | 2 tasks | 0 files |
| Phase 02.1 P13 | 25min | 2 tasks | 3 files |
| Phase 02.1 P14 | 25min | 2 tasks | 5 files |
| Phase 02.1 P16 | 10min | 2 tasks | 8 files |
| Phase 02.1 P15 | 15 min | 2 tasks | 5 files |
| Phase 02.1 P17 | 20 min | 2 tasks | 4 files |
| Phase 03 P01 | ~1h | 3 tasks | 8 files |
| Phase 03 P02 | 35min | 3 tasks | 6 files |
| Phase 3 P03 | 50min | 3 tasks | 11 files |
| Phase 03 P04 | 30min | 3 tasks | 5 files |
| Phase 03 P05 | 12 min | 2 tasks | 4 files |
| Phase 04 P01 | 35 min | 3 tasks | 4 files |
| Phase 04 P09 | 25 min | 2 tasks | 2 files |
| Phase 04 P10 | 10 min | 2 tasks | 4 files |
| Phase 04 P02 | 70 min | 3 tasks | 8 files |
| Phase 04 P03 | 25 min | 3 tasks | 9 files |
| Phase 04 P04 | 35min | 3 tasks | 8 files |
| Phase 04 P05 | 45min | 3 tasks | 10 files |
| Phase 04 P06 | 50min | 3 tasks | 4 files |
| Phase 04 P07 | 75 min | 3 tasks | 10 files |
| Phase 04 P08 | 90min | 3 tasks | 6 files |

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
- [Phase 02]: 02-02: the sync-folder copy of a backup is written with journal None (PRIV-01); restore Everything copies every journal file into journal/history/restore-<stamp>/ and writes a full pre-restore backup first
- [Phase 02]: 02-02: a backup's diary month key must pass is_month_key or the whole restore is refused (never sanitised); a backup without a diary is always recipes only
- [Phase 02]: 02-03: foods.tsv blank cell = not reported; FNDDS rows and foods missing protein, fat or carbs are kept out of the recipe estimator by in_estimator; ESTIMATOR_VERSION 3 rewrites estimates only after the snapshot succeeded
- [Phase 02]: 02-03: for 02-08, recipe totals are summed in nutrition::calculate over plain-f32 Nutrition (unknown fiber, sugar, sodium of DB foods and all My Foods unknowns count as 0); Recipe.nutrition is Option<Nutrition>
- [Phase 02]: 02-04: food search ranks all sources in one list; the food the recipe estimator picks gets a +1.5 lever, and a My Food keeps its place above it
- [Phase 02]: 02-04: unit conversion, 1-decimal rounding and the My Food form rules (preview, check_food) live in recipe_box::foods; the window only shows what they return
- [Phase 02]: 02-05: the Open Food Facts send limiter (8 per rolling 60 s) is checked inside off_search; a 429 or 503 blocks for Retry-After or 60 s; the contact constant carries a shortcut comment (Settings before release)
- [Phase 02]: 02-05: opened online products are cached in cache/off-products.json (cap 5,000, not backed up); OFF serving text is stored without its gram weight
- [Phase 02]: 02-06: Search Online is the only caller of api.offSearch (button and Ctrl+Enter); enabling comes from the crate's online_ready, and unit conversion and rounding come from the crate.
- [Phase 02]: 02-06: results column uses minmax(0,1fr) so the 1100 px two-column breakpoint does not overflow (440+360+24 needs 1132 px).
- [Phase 02]: 02-07: save_my_food runs foods::check_food before mutate; the My Food form shows the crate's problem, per-100 g line and warnings and keeps no rule copy
- [Phase 02]: 02-07: Save to My Foods saves directly only when the draft is ready and no My Food has that name (same-name save replaces); otherwise the prefilled form opens
- [Phase 02]: 02-08: Recipe.nutrition is Nutrients; calculate sums Nutrients::plus from ZERO so unknown is never summed as 0; LIBRARY_FORMAT stays 2 (old plain numbers load as known); plain-f32 Nutrition deleted
- [Phase 02]: 02-08: real-data gate still open: pre-Phase-1 exe must be uninstalled or repointed before any 02-08 build opens %APPDATA%\RecipeBox
- [Phase 02.1]: check_my_food_name returns foods::NAME_TAKEN so the preview and the save-time refusal use one sentence
- [Phase 02.1]: Mica applied in Rust setup while the window is hidden; show_window is a Rust command, capabilities stay core:default (assumption A4 to confirm at end-of-phase UAT)
- [Phase 02.1]: move_folder never overwrites: identical files count as moved, different ones keep the old folder; backups, tracker exports and inbox resolve through pick_folder so the old folder stays in use until emptied
- [Phase 02.1]: Solid --focus-ring token for the outline; --focus becomes a 25% color-mix halo so 18 halo rules stay untouched
- [Phase 02.1]: Logo.svelte mask id from $props.id(); lockup drawn by hand pending owner approval in plan 02.1-05
- [Phase 02.1]: Plan 06: publish decision is hold. The OFF contact e-mail may not ship in a public binary and moving it to Settings is out of this phase. Preferences kept for the follow-up phase: code-only public snapshot, no licence, repo iamaharsh/Tiffin (private for now). Updater UPD-01..UPD-04 and plans 09-12 move to a new phase (e.g. 02.2). (Superseded 2026-11-16: the owner made iamaharsh/Tiffin public and MIT-licensed it; the LICENSE and README credits are on origin main as c7f5a7d, local 913a44e. The "no licence" preference no longer applies.)
- [Phase 02.1]: 02.1-07: silent old-app uninstall (/S _?=dir) blocks (1.47s) and leaves %APPDATA%\RecipeBox unchanged; owner chose run-here
- [Phase 02.1]: Segmented status text is set only on a user change (click or key), so first render and outside value changes announce nothing
- [Phase 02.1]: Owner chose Canva concept C (tins, leaf, wordmark) as the icon and lockup art; lockup is a keyed raster because Canva Free exports no SVG
- [Phase 02.1]: First Tiffin version is 0.2.0; launch migration skipped for debug builds and --data-dir; NSIS owns Tiffin.lnk
- [Phase 02.1]: 02.1-09: owner decision 2026-11-16 "Private now, public later" lifts the plan 06 hold for a private release; plan 06 Task 3 done by the owner (signing key at %USERPROFILE%\.tauri\tiffin.key, secrets TAURI_SIGNING_PRIVATE_KEY and TAURI_SIGNING_PRIVATE_KEY_PASSWORD on GitHub); updater pubkey and endpoint compiled into tauri.conf.json
- [Phase 02.1]: 02.1-09: install_update takes no unsaved argument; snapshot_first reads AppState.unsaved and Store::can_snapshot() under one lock, so no caller can skip the guard
- [Phase 02.1]: Plan 12: update proofs (banner, snapshot-first install, wrong-key refusal, offline-quiet) deferred until the repo is public; moved to end-of-phase UAT and the before-going-public list
- [Phase 02.1]: 02.1-13: update gate runs after the download (after_download); version bump saved after its snapshot; same-second snapshots get unique names
- [Phase 02.1]: 02.1-14: release 0.2.1 published from the Task 1 commit a743ea7 as one code-only fast-forward (c2eb495), tag v0.2.1
- [Phase 02.1]: Capabilities now core:default plus core:window:allow-set-theme; one dark token block keyed by data-theme
- [Phase 03]: My Foods get no uid: FoodRef::MyFood keeps the name; a rename keeps the old name in aliases so diary history still resolves
- [Phase 03]: Recipe weight is known only when nutrition was not hand-typed and every ingredient line weighed; otherwise recipes log by serving with figures per serving
- [Phase 03]: When per_100g is false a diary entry's basis is for one unit and the entry holds amount of them
- [Phase 03]: 03-02: undo slot lives on Journal and follows the last good save; JOURNAL_FORMAT 2 (complete days), PROFILE_FORMAT 1; format-1 month copied to history before first rewrite
- [Phase 03]: 03-02: D-11 applies to every entry, quick adds edit as portions; a single add clears the pending undo
- [Phase 3]: 03-03: Dialog gets an optional oncancel so Esc can undo typed text while a backdrop click closes; below 640 px the diary head is display: contents so the summary bar stays sticky
- [Phase 03]: 03-04: a single add clears the page's pending undo and replaces a live Undo toast with an Added note, mirroring the crate's take_undo
- [Phase 03]: 03-04: Edit Entry saves exactly what FoodDetail.current() shows for every entry, quick adds included
- [Phase 03]: 03-05: planner Today is the diary's local day (overview takes the webview's local day); saved Meal.day values are not migrated
- [Phase 04]: 04-01: one journal format bump for the phase (month files 3, profile 2); Grams per kg follows the day's own weigh-in via day_target(weight_kg), replacing RESEARCH A13 per D-09 — A later weigh-in never changes an earlier day; the record's basis weight is only the fallback
- [Phase 04]: 04-01: Sex Other uses the -78 midpoint offset and the higher 1,500 kcal floor; under 18 gets no calculated target but a manual number keeps the floor with the under-18 sentence — D-03 discretion and RESEARCH Open Question 2
- [Phase 04]: 04-01: the breakdown Goal line is the printed target minus printed maintenance, and a maintenance-bound floor uses its own sentence — Printed lines always add up and the text never contradicts the number
- [Phase 04]: 04-09: mets.tsv holds 1,111 of 1,114 stated Compendium rows (130 common, 17 hidden); five codes repeat in the PDF and get -2 ids — The PDF text yields no other code and MET pair; a short table is recorded in the header, never padded
- [Phase 04]: 04-09: mets.tsv is committed locally only; public release snapshots ship the header-only stand-in from build_mets.py --stand-in — The maintainers' reply on embedding is still pending; the crate must accept an empty table (04-04). Superseded 2026-11-29: the owner chose to publish the full table without written permission; `--check-release` now requires the full table.
- [Phase 04]: 04-10: Targets and Body tile values (#4F5FD8, #139585) passed the contrast tool unchanged; inks defined once in the light :root as color-mix(35%) and resolved by contrast-check per theme
- [Phase 04]: 04-02: Remaining is computed from the printed whole numbers; unknown food calories make it unknown, and an exercise with no calories is left out with a note (the term reads a dash and credits nothing)
- [Phase 04]: 04-02: a Targets-page weight is a weigh-in, so Save asks once (max of 2 kg and 5%) and writes nothing until confirmed; drift is offered only for a calculated target from a trend weight, and only accept_update writes it
- [Phase 04]: 04-03: an emptied macro box is sent as -1 and a bad calorie change as 1,000,000 so the crate answers with its own sentence; changing a macro mode empties its box
- [Phase 04]: 04-03: macro readouts and the day number stay hidden until a calorie target exists, since the crate computes macros against 0 kcal otherwise
- [Phase 04]: Exercise estimate is net (MET - 1) x kg x hours, frozen with the weight at log time; unknown with no weight, never 0
- [Phase 04]: A MET entry logged with no weight stays unknown when edited; the person's own number sticks until Use estimate
- [Phase 04]: Whole-day Copy Yesterday copies live workouts; one undo covers food, exercise and body lists
- [Phase 04]: Crate and tests accept the header-only mets.tsv stand-in (zero Compendium rows, custom activities still work)
- [Phase 04]: Diary over-budget and over-goal states are amber words with no sign or red; --heart stays on delete actions
- [Phase 04]: Edit Exercise: an own number is sent only when present; clearing it sends use_estimate, an untouched estimate stays an estimate
- [Phase 04]: 04-06: the Body headline trend is the all-history EWMA, not weight_basis, so 2 to 4 weigh-ins never lead with the scale number (D-24)
- [Phase 04]: 04-06: forecast direction comes from the goal kind (Lose down, Gain up); with Maintain the side the 28-day trend started on decides, which separates at-goal from moving-away
- [Phase 04]: 04-06: custom measure names are unique across archived ones too, so Restore Measure never makes two of a name
- [Phase 04]: Body rows carry exact numbers (Row.values) so Edit Measurements prefills from numbers, never from rounded cell text
- [Phase 04]: d3-scale 4.0.3 and @types/d3-scale 4.0.9 installed at exact versions after owner approval; LineChart imports only scaleLinear
- [Phase 04]: 04-08: Edit Measurements prefills from BodyRow.values and sends only changed boxes; Update Target is the only caller of accept_target_update

### Pending Todos

- [Done 2026-11-16, 02.1-12] [After Phase 2 verification, owner request 2026-11-15] Uninstall the old Tauri build (`%LOCALAPPDATA%\Recipe Box`, built 2026-11-13), then build and install the latest version (`tauri build`) and repoint the desktop shortcut. Do this before the new build opens the real data folder. Done: Tiffin 0.2.0 installed over Recipe Box 0.1.0, removed the old app and left working shortcuts.

### Blockers/Concerns

- [Resolved 2026-11-16] [Phase 1] the data folder `%APPDATA%\RecipeBox\` must not be renamed through the Tiffin rebrand. Held: `storage::DATA_FOLDER` is still `RecipeBox` (a test guards it), and the 02.1-12 migration removed nothing from it.
- [Resolved 2026-11-26] [Phase 2] review 08-WR-01: a My Food with no serving weight counts as a known zero; fix before diary logging (Phase 3). Fixed in 580ea3c: `grams_mine` gives no weight to a My Food without a finite serving weight above 0, so the line is skipped, never counted as 0.
- [Phase 2] re-review warnings WR-01 (Segmented spring snaps) and WR-02 (half-failed inbox move imports twice) are still open in 02-REVIEW-DISPOSITION.md (no fix found, checked 2026-11-26). WR-03 (barcode lookup follows redirects with the contact email) resolved 2026-11-23 in e8f4307: the lookup now uses `importer::secure_agent()`, which sets `redirects(0)`.
- [Resolved 2026-11-23] [Phase 1] labels::open_food_facts still uses its own ureq call (accepted risk T-01-15); move it onto the shared download() in Phase 5 (05-01). Resolved in e8f4307: it builds on `importer::secure_agent()` (checked address, no redirects) instead of its own agent, though it does not go through `download()`.
- [Resolved 2026-11-14] Phase 2: the owner gave the Open Food Facts User-Agent contact address: harshb123456@outlook.com
- [Resolved 2026-11-17] [Phase 2, decided 2026-11-15] TRK-03 vs recipe estimates: the owner chose to carry unknown through recipe totals (an unknown fiber, sugar or sodium is never summed as 0). Done in 02-08 (2026-11-15); Phase 2 needs re-verification of TRK-03. Re-verified: 02-VERIFICATION.md (passed) marks TRK-03 satisfied, recipe totals included.
- [Resolved 2026-11-16, 02.1-12: the old app was removed and the real data folder lost nothing (manifest diff removed 0)] [Phase 2, ACTION before real data, checked 2026-11-15] No classic (egui) build exists anywhere. The only old exe is the installed Tauri app at `%LOCALAPPDATA%\Recipe Box\recipe-box-desktop.exe` (desktop shortcut "Recipe Box"), built 2026-11-13, before Phase 1, so it has no newer-format guard and could re-save a format-2 library without the new fields (CONTEXT D-16). The real `%APPDATA%\RecipeBox\library.json` is still format 1. Until Phase 2 is done, test builds use `--data-dir` on a copy, never the real folder.
- [Resolved 2026-11-16, release blocker decided 2026-11-15] OFF contact address: the hard-coded address stays for testing only. Before the final release it must come from Settings or a user account, not the binary (CONTEXT D-09). Resolved: each user is asked for their own address in Settings › Online Food Search, the owner's address is not in the code, and an orchestrator scan of the published tree (origin/main) found no personal e-mail addresses.
- [Released 2026-11-30, 0.5.5] The web version's workout logging, recipe saving and diary figures are fixed and live. Still open: 04-UAT test 6 (screen reader), 05-UAT tests 6 to 8 (real photos, scanning in the app)
- [Closed 2026-12-09] The owner emailed the Compendium maintainers long ago and got no reply; they decided to use the table freely. Nothing further to send. (Older entry follows.) [Decided 2026-11-29] Phase 4: the Compendium licence asks that MET values not be altered; email the maintainers before any public release. The owner chose to publish without written permission. Sending the email (04-09-PLAN.md) is still worth doing, but first reword its sentence saying the public app leaves the table out
- Phase 5: needs 3-5 real barcode photos and 10-20 real nutrition-label photos from the user; the USDA and CNF licence wording must be confirmed before release. Update 2026-11-26: About credits each source as it asks (81c0fc2, 2026-11-21); the owner's real-photo check is still pending (REQUIREMENTS.md, SCAN-01..06)
- [Resolved 2026-11-16] Phase 02.1 publish HOLD (plan 06): lifted for a PRIVATE release by the owner's decision "Private now, public later". Plans 02.1-09..12 stay in this phase. Repo iamaharsh/Tiffin stays private; do not make it public until the OFF contact e-mail has left the binary (release blocker above). Until then the in-app update check reports "couldn't check" (anonymous requests to private release assets get 404); that is expected. Update 2026-11-16: the owner made the repo public ("I made the repo public now") after the OFF e-mail had left the binary (blocker above resolved), and licensed it MIT (c7f5a7d on origin main, local 913a44e). Anonymous update checks now work (02.1-UAT test 1 passed).
- [Superseded 2026-11-29: do not swap in the stand-in, `--check-release` now fails on it. A release must also credit the Compendium in the public README and say the table is not under MIT] Phase 4 release step (old): until the Compendium maintainers reply, every public release snapshot must run 'python -I app/tools/build_mets.py --stand-in $SRC/app/data/mets.tsv $W/app/data/mets.tsv', confirm --check prints 'OK: stand-in, 0 rows', and run the crate tests in the worktree before pushing (beside the Compendium licence blocker; owner sends the permission email in 04-09-PLAN.md)

### Quick Tasks Completed

| # | Description | Date | Commit | Directory |
|---|-------------|------|--------|-----------|
| 261117-erj | Diary follow-ups: visible Add button, Diary first in sidebar, planned meals first in suggestions, eaten check on Meals calendar | 2026-11-17 | 8c50df8 | [261117-erj-diary-follow-ups-visible-add-button-diar](./quick/261117-erj-diary-follow-ups-visible-add-button-diar/) |
| 261117-g0d | Rename Meals tab to Meal Plan; recipe picker popup on calendar day like Add Food | 2026-11-17 | ce61967 | [261117-g0d-rename-meals-tab-to-meal-plan-recipe-pic](./quick/261117-g0d-rename-meals-tab-to-meal-plan-recipe-pic/) |

### Roadmap Evolution

- Phase 02.1 inserted after Phase 2: Tiffin rebrand (concept C leaf logo, brand palette), GitHub Releases updater, modern sort control, plus Phase 2 UAT gap closure (test 8, G-02-11) (URGENT)
- Phase 5 edited: edited fields: success_criteria 3, plan 05-02; BODY-05/06 enriched (Home dashboard, Reports tab); fasting stays out of scope; burned calories = BMR + logged exercise until mobile milestone

## Deferred Items

Items acknowledged and deferred at milestone close, most recent first:

| Category | Item | Status | Deferred At | Milestone |
|----------|------|--------|-------------|-----------|
| UAT | Phase 999.1 (backlog): 02.1 Test 3, a real wrong-key update refusal with a throw-away-key build | deferred | 2026-11-17 | v0.2.0 |

## Session Continuity

Last session: 2026-11-26 (STATE.md synced with ROADMAP.md)
Stopped at: Milestone 1 complete (Phase 5, 2026-11-23)
Resume file: None
