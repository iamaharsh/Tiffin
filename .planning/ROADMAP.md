# Roadmap: Tiffin

## Overview

Milestone 1 first makes the existing app safe to build on: the egui app goes, a damaged library can no longer be replaced by sample data, and imported URLs can no longer reach local files or curl options. Next comes the tracker's data layer: its own storage, local calendar dates, "unknown is not zero" nutrients and a searchable offline food database. The food diary screens are built on top of that layer. Targets, exercise and body tracking follow, then barcode and label capture, the dashboard and reports, and a privacy and release review. Each phase builds its storage and logic layer in the `recipe_box` crate before its screens, so later web and mobile builds can reuse the logic.

## Phases

**Phase Numbering:**
- Integer phases (1, 2, 3): Planned milestone work
- Decimal phases (2.1, 2.2): Urgent insertions (marked with INSERTED)

Decimal phases appear between their surrounding integers in numeric order.

- [x] **Phase 1: Cleanup, Data Safety and Security** - One front end, a load path that never overwrites a damaged library, and URL downloads limited to http/https (completed 2026-11-14)
- [x] **Phase 2: Tracker Data and Food Database** - Tracker storage, local dates and unknown-nutrient rules, plus offline food search, portions and custom foods (completed 2026-11-17)
- [x] **Phase 02.1: Tiffin rebrand, updater and sort control** (INSERTED) - The app is called Tiffin with the leaf logo and brand palette, updates itself from GitHub Releases, has a modern sort control, and closes the two Phase 2 UAT gaps (completed 2026-11-17)
- [x] **Phase 3: Food Diary** - Daily diary with meals, logging from foods, My Foods and recipes, frozen history, and speed features (completed 2026-11-17)
- [x] **Phase 4: Targets, Exercise and Body** - Safe calorie target and macro goals, exercise budget, body measurements and weight trend
- [x] **Phase 5: Scanning, Insights and Release** - Barcode and label photos, dashboard, charts, reports and suggestions, and privacy review

## Phase Details

### Phase 1: Cleanup, Data Safety and Security
**Goal**: The Tauri desktop app is the only front end. The user's library is never overwritten by sample data or stripped by an older build, and imported URLs cannot reach local files or act as curl options.
**Depends on**: Nothing (first phase)
**Requirements**: CLEAN-01, CLEAN-02, CLEAN-03, CLEAN-04, CLEAN-05, SAFE-01, SAFE-02, SAFE-03, SAFE-04, SAFE-05, SEC-01, SEC-02, SEC-03
**Success Criteria** (what must be TRUE):
  1. With neither `library.json` nor `library.json.bak` present (a first run), the app starts a fresh library. With `library.json` missing or damaged and a good `library.json.bak`, the app recovers from the backup and says so. With it truncated or garbled and no good backup, the app keeps the file under a dated name, shows a message with its location and never saves sample data over it.
  2. A library written by a newer version opens read-only with an explanation and is not re-saved. The data folder stays `%APPDATA%\RecipeBox\`.
  3. Importing from a `file:///` or `ftp://` link, a link that starts with `-`, or a page that redirects to `file://` is refused with a message. Normal http/https recipe pages and photos still import, and label photos whose paths contain spaces or quotes still read correctly.
  4. The egui app no longer exists: `app/` builds as a library with no egui, eframe or rfd. The "classic window open" banner and the read-only lock-out are gone, and the repository has a root `.gitignore`.
  5. After `cargo clean`, a recipe sent by Claude through the inbox folder or `--import` still arrives in the desktop app, and all crate and desktop tests pass, including the grocery tests moved out of `app/src/ui/`.
**Plans**: 8/8 plans complete
**Research**: Not needed. The research already contains the code-level removal order.
**Order inside phase**: the egui removal (01-04, 01-05, 01-06, in that order) starts only after 01-01 (load states), 01-02 (newer-version guard) and 01-03 (download function) have landed. Take a safety copy of `%APPDATA%\RecipeBox\` before any change.

Plans:
**Wave 1**
- [x] 01-01-PLAN.md (wave 1): Safety copy of the data folder, root `.gitignore` and a baseline commit; `Store::load` with the Missing / Loaded / Damaged states, verified quarantine copies, `.bak` rules, the lock and its messages, the recovery commands and the two dialogs

**Wave 2** *(blocked on Wave 1 completion)*
- [x] 01-02-PLAN.md (wave 2): The TooNew state: a library (or `.bak`) whose `format` is newer than this build opens read-only with a banner and is never re-saved; inbox and `--import` drops wait in the inbox
- [x] 01-03-PLAN.md (wave 2): One validated download function in `importer` (http/https only, `--proto`, `--proto-redir`, `--` separator, local-network refusal on every redirect, size and redirect limits); the OCR helper gets the image path from an environment variable; tests for each rejected case

**Wave 3** *(blocked on Wave 2 completion)*
- [x] 01-04-PLAN.md (wave 3): egui removal, part 1: the desktop exe takes over `--import`, `--self-test`, the inbox README and the old shortcuts; remove `is_running()`, the classic banner and the second-writer reload; port the classic window's start-up jobs

**Wave 4** *(blocked on Wave 3 completion)*
- [x] 01-05-PLAN.md (wave 4): egui removal, part 2: move the grocery tests out of `ui/`, delete `main.rs` and `instance.rs`, drop the `egui` feature, eframe and rfd, and the classic-only shortcut code, so `app/` is a library

**Wave 5** *(blocked on Wave 4 completion)*
- [x] 01-06-PLAN.md (wave 5): egui removal, part 3: delete `app/src/ui/` and check the Claude flow and all tests after `cargo clean`

**Wave 6** *(blocked on Wave 5 completion)*
- [x] 01-07-PLAN.md (wave 6): point the `recipe-box` Claude skill at the desktop exe, update the codebase docs and desktop/README.md, and run the finishing UI review (web-design-guidelines plus Impeccable) on the phase's Svelte changes

**Gap closure** *(from 01-VERIFICATION.md and 01-REVIEW.md)*
- [x] 01-08-PLAN.md (wave 4, gap closure): `storage::ensure_not_newer` refuses restoring a backup or rolling back to a snapshot from a newer build (CR-01); a save that finds a newer library.json locks the store (WR-02); Start an Empty Library only on a damaged library (WR-01); an unreadable sync file is never overwritten (WR-03)

### Phase 2: Tracker Data and Food Database
**Goal**: The tracker has a safe place to keep its data and an offline food database the user can search. Storage, dates and nutrient rules are settled before any diary data exists.
**Depends on**: Phase 1
**Requirements**: TRK-01, TRK-02, TRK-03, TRK-05, FOOD-01, FOOD-02, FOOD-04, FOOD-05, PRIV-01
**Success Criteria** (what must be TRUE):
  1. User can search about 18k bundled generic foods offline and gets the right food near the top even with a typo (for example "chiken brest"). Pressing "Search online" adds Open Food Facts branded results. Nothing is sent while typing, and with the network off the search still works and says online results are unavailable.
  2. User can pick a food, choose an amount in only the units that food supports (grams, ounces, cups, tablespoons, servings, pieces) and see its calories and macros. A nutrient the food does not report shows "–", not 0.
  3. User can create a custom food by hand and then find it in search.
  4. A backup made now includes the tracker files. Restore offers "recipes only" or "everything", and a backup made before this milestone still restores. The sync settings say that diary and body data stay on this PC.
  5. Tracker data lives in its own month files and profile file next to the library, saved atomically. A damaged tracker file is kept aside under a dated name, just like a damaged library. Day keys are local calendar dates; no screen writes diary entries yet, so crate tests check entries logged at 23:30 and across DST changes.
**Plans**: 8/8 plans complete
**UI hint**: yes
**Research**: Needed. Check the current FDC nutrient ids (Atwater 2047/2048 vs 1008 for SR Legacy, Foundation Foods energy), NLEA vs total sugars and fat ids, the CNF 2026 conversion-factor layout, and the index's size and search time (target 50 ms per keystroke). Also check the Open Food Facts Search-a-licious limits; design for 8 searches per minute.
**Decisions**: I decided that a custom food is a My Food: one list, not a second food store. The food search is built as a component the user can open on its own now; in Phase 3 it becomes the diary's add-food dialog. Nutrients stay at seven fields with `Option` semantics, with `serde` defaults left in place for future columns.

Plans:
**Wave 1**
- [x] 02-01: Tracker storage: `journal\YYYY-MM.json` and `profile.json` with atomic save, the quarantine and format guard shared with the library, local `YYYY-MM-DD` days, the frozen entry shape, `Option` nutrients and a piece for My Foods, `LIBRARY_FORMAT` 2 after a snapshot, `mutate_journal`

**Wave 2** *(blocked on Wave 1 completion)*
- [x] 02-02: Backups include the tracker; restore "recipes only" or "everything"; old backups still restore; diary data never reaches the sync folder, and Settings says so
- [x] 02-03: Food table rebuilt from Foundation, SR Legacy, CNF 2026 and FNDDS (about 18,000 foods, `python -I`, verified archives) with unreported values kept unknown; recipe estimates redone once after a snapshot

**Wave 3** *(blocked on Wave 2 completion)*
- [x] 02-04: `foods::search` (one ranked, typo-tolerant list with `strsim`) and `foods::portions` (only supported units, amounts, rounding, unit changes, the My Food per-100 g preview)

**Wave 4** *(blocked on Wave 3 completion)*
- [x] 02-05: Open Food Facts search on demand with a rate limit, offline states and a local cache; the Foods page commands

**Wave 5** *(blocked on Wave 4 completion)*
- [x] 02-06: Foods page: offline search as you type, Search Online, and the detail panel with amount and unit

**Wave 6** *(blocked on Wave 5 completion)*
- [x] 02-07: Custom foods on the Foods page (My Foods editor moved out of Settings), Save to My Foods for online results, finishing UI review

**Gap closure** *(after verification; TRK-03)*
- [x] 02-08: Recipe nutrition totals carry unknown: `Recipe.nutrition` stored as `Nutrients`, an unreported fiber, sugar or sodium is never summed as 0 and shows "–", old libraries and hand-typed values load unchanged, estimates redone once (`ESTIMATOR_VERSION` 4) after a snapshot, `LIBRARY_FORMAT` stays 2

### Phase 02.1: Tiffin rebrand, updater and sort control (INSERTED)

**Goal:** The desktop app looks and installs as Tiffin (brand guideline, `Tiffin-Name-and-Logo-Guideline.md`), can update itself to a new signed version, and the Phase 2 UAT gaps are closed. The data folder `%APPDATA%\RecipeBox` does not move, and the one-time move of the Documents folders (Backups, Tracker Exports, Inbox) to their Tiffin names never loses or overwrites a file.
**Requirements**: BRAND-01, BRAND-02, BRAND-03, BRAND-04, BRAND-05, UPD-01, UPD-02, UPD-03, UPD-04, SORT-01, FIX-01, FIX-02
**Depends on:** Phase 2
**Decisions (owner, 2026-11-16):**
  - Logo: concept C, the wordmark-led lockup with the leaf (`Tiffin recipe organizer logoleaf.png`), used as the guideline describes (store listings, about, web). The app icon, .ico (16-256 px) and favicon are a refined Canva icon derived from C, simplified so it holds at 16 px.
  - Rebrand scope: name, logo and palette. Every user-facing "Recipe Box" becomes Tiffin. The accent moves from teal to terracotta #C8553D with cream #FFF6E9, cocoa #2B2118 and olive #6B7A3A, contrast-checked in light and dark; DESIGN.md is updated. The data folder `%APPDATA%\RecipeBox` does not move (SAFE-05).
  - Updater: Tauri updater plugin with signed installers on GitHub Releases; checks on launch and asks before installing. A GitHub repo and a signing key are needed.
  - Sort control: the sort-by selectors (Recipes in App.svelte, Pantry in PantryPage.svelte) get a modern control in line with the rest of the design.
**Success Criteria** (what must be TRUE):
  1. The window title, installer, Start-menu and Desktop shortcuts, About/Settings and every user-facing string say Tiffin. The new icon shows in the taskbar, title bar and installer and stays legible at 16 px. Existing libraries, backups and shortcuts keep working, and the old "Recipe Box" install is not left behind as a second app that can open the real data.
  2. The app uses the brand palette in light and dark mode with all text at WCAG AA contrast, and DESIGN.md matches the shipped tokens.
  3. When a newer signed release is on GitHub, the app says so on launch and installs it only after the user agrees. An unsigned or tampered update is refused, and no network or update failure blocks the app. A library snapshot is taken before an update installs.
  4. The Recipes and Pantry sort controls look like part of the app (not a default browser select), work with the keyboard and a screen reader, and keep their current sort behaviour.
  5. Saving a My Food whose name already exists shows the warning under Name with focus on Name (02-UAT test 8). The window is never see-through while the app loads (G-02-11).
**Plans:** 17/17 plans complete

Plans:
**Wave 1**
- [x] 02.1-01-PLAN.md (wave 1): UAT gaps: a taken My Food name is reported under Name (preview_of, one NAME_TAKEN sentence from check_my_food_name); the window starts hidden, gets Mica in Rust setup and is shown after first paint with a 5 s fallback
- [x] 02.1-03-PLAN.md (wave 1): Crate: safe stateless move of the three Documents folders (copy, byte-compare, delete; never overwrite), resolvers, two-folder backup list and inbox scan, Tiffin backup stem, every crate string says Tiffin, Store::can_snapshot for the updater
- [x] 02.1-04-PLAN.md (wave 1): Tiffin palette light and dark (toast tokens included) with a contrast check tool, solid focus ring, concept C lockup (Logo.svelte) in the sidebar and About, page strings and DESIGN.md
- [x] 02.1-06-PLAN.md (wave 1): Release pipeline: tag-triggered sign-and-publish workflow, release-only updater config, version gate; owner decides what goes public (OFF contact in the binary included, hold path defined), creates the repo, the signing key and the secrets
- [x] 02.1-07-PLAN.md (wave 1): D-02 proof: data manifest tool and safety copy, then the old Recipe Box uninstaller is run silently and shown not to touch %APPDATA%\RecipeBox (owner chooses where)

**Wave 2** *(blocked on 02.1-04)*
- [x] 02.1-02-PLAN.md (wave 2): Segmented sort control on Recipes (hidden in Recent and Top Rated) and Pantry (short labels), with arrows/Home/End, resize re-measure, bold sizer, status text, a wrapping 720 px toolbar and a scripted keyboard/screen-reader/reduced-motion check
- [x] 02.1-05-PLAN.md (wave 2): App icon: SVG masters, tauri icon set, six-layer .ico with a simplified 16-32 px mark; owner supplies the refined Canva export (the drawn mark only as a recorded deviation) and approves the lockup against concept C

**Wave 3** *(blocked on 02.1-01, 02.1-02, 02.1-03, 02.1-04, 02.1-07)*
- [x] 02.1-08-PLAN.md (wave 3): Tiffin identity (fyi.tiffin.desktop, tiffin.exe, NSIS, 0.2.0), launch migration (folder moves, silent old-app removal from the crate, old shortcuts) with a one-time notice, shell strings, Claude skill swap

**Wave 4** *(blocked on 02.1-03, 02.1-04, 02.1-06, 02.1-08)*
- [x] 02.1-09-PLAN.md (wave 4): Rust-only updater: launch check and banner, snapshot-first Install and restart, failure reasons, What's new, unsaved-edit guard

**Wave 5** *(blocked on 02.1-09)*
- [x] 02.1-10-PLAN.md (wave 5): Settings › About with Check for updates and the update status line; channel and snooze controls removed from the UI, stored fields kept; the remaining pages' unsaved drafts hold the install

**Wave 6** *(blocked on 02.1-05, 02.1-10)*
- [x] 02.1-11-PLAN.md (wave 6): Release build smoke and sweeps, finishing UI review (web-design-guidelines and Impeccable) with fixes, publish to the public repo and tag v0.2.0

**Wave 7** *(blocked on 02.1-07, 02.1-11)*
- [x] 02.1-12-PLAN.md (wave 7): Prove it on this PC: first launch removes Recipe Box and moves folders with the data intact, a wrong-key build refuses the update, the real update installs after a snapshot, offline stays quiet

**Gap closure** *(from 02.1-VERIFICATION.md and 02.1-REVIEW.md; owner chose "Fix + release 0.2.1")*
- [x] 02.1-13-PLAN.md (wave 5, gap closure): WR-02: install_update downloads and verifies first, then runs the unsaved check and the snapshot, then installs; a failed download leaves no snapshot. WR-01: the version bump after the "before update from X" snapshot is saved through Store::save, so the snapshot is taken once
- [x] 02.1-14-PLAN.md (wave 7, gap closure, after 02.1-13): version 0.2.1, the full local gate (tests, checks, tauri build, self-test), a code-only fast-forward push to the private repo iamaharsh/Tiffin and the annotated tag v0.2.1; the owner checks Actions and Releases

**Gap closure 2** *(from 02.1-UAT.md tests 6 and 8, G-02.1-6 and G-02.1-8)*
- [x] 02.1-15-PLAN.md (wave 8, gap closure G-02.1-6): release.yml rewrites latest.json after tauri-action to the direct releases/download link (desktop/tools/direct-feed-urls.mjs, gh release upload --clobber) and fails the run otherwise; the published v0.2.1 feed is replaced only after the owner approves (checkpoint)
- [x] 02.1-16-PLAN.md (wave 8, gap closure G-02.1-8): Settings › Appearance offers Follow Windows / Light / Dark, remembered on this PC, applied before first paint, with the title bar, Mica and the About lockup following (theme.ts, one dark block under data-theme, core:window:allow-set-theme)
- [x] 02.1-17-PLAN.md (wave 9, gap closure G-02.1-8, after 02.1-16): the sidebar goes back to its look before the lockup (About keeps it), DESIGN.md and BRAND-02/03 match what ships, and both UI reviewers check the changed UI

### Phase 3: Food Diary
**Goal**: User can log what they eat each day from the database, their own recipes and My Foods, and see correct per-meal and daily totals that never change after the fact.
**Depends on**: Phase 2
**Requirements**: DIARY-01, DIARY-02, DIARY-03, DIARY-04, DIARY-05, DIARY-06, DIARY-07, DIARY-08, DIARY-09, DIARY-10, FOOD-03, TRK-04
**Success Criteria** (what must be TRUE):
  1. User opens a day's diary split into Breakfast, Lunch, Dinner and Snacks and can move between days or jump to a date. A meal logged at 11:30 pm shows on that day.
  2. User can add a database food, a My Food, a quick-add calorie entry, or a number of servings or grams of one of their recipes to a meal. Recent and frequent foods, My Foods and recipes appear in search before they type, and totals update immediately.
  3. User sees per-meal and daily calories, protein, carbs, fat, fiber and net carbs, and can edit an entry's amount, move it to another meal, or delete it and undo.
  4. Editing a recipe, a My Food or the food database after logging leaves past days' totals unchanged.
  5. User can copy yesterday or a single meal into today, log today's planned meals from the meal plan in one step, and mark a day complete.
**Plans**: 5/5 plans complete (03-05 gap closure planned)
**UI hint**: yes
**Research**: Not needed. Frozen-snapshot entries and the command shape are specified in the research ARCHITECTURE.md.

Plans:
**Wave 1**
- [x] 03-01-PLAN.md — (wave 1) Diary logging in the crate and commands: entries frozen at log time (database foods, My Foods, recipes by servings or grams, quick add), `DayView` totals that carry unknowns with D-16 net carbs, recent and frequent foods, recipes in search; the shell sends the local day

**Wave 2** *(blocked on Wave 1 completion)*
- [x] 03-02-PLAN.md — (wave 2) Edits and speed rules in the crate and commands: failed writes leave the diary as on disk, delete, edit and move with one-level undo, copy a day or a meal, mark a day complete (`JOURNAL_FORMAT` 2), log today's planned meals as one batch
- [x] 03-03-PLAN.md — (wave 2, beside 03-02) Diary page and Add Food dialog: meal sections, sticky summary, day navigation and date picker, add foods, My Foods, recipes and quick add in one dialog session, Recent and Frequent before typing

**Wave 3** *(blocked on Wave 2 completion)*
- [x] 03-04-PLAN.md — (wave 3) On the page: delete with undo and Ctrl+Z, Edit Entry (amount, unit, meal), Copy Yesterday and Copy to Today, Mark Day Complete, Log Today's Planned Meals

**Wave 4** *(blocked on Wave 3 completion)*
- [x] 03-05-PLAN.md — (wave 4, gap closure CR-01 / DIARY-10) The Meals planner's Today becomes the diary's local day: `overview` takes the local day from the webview; tests cover the local day behind UTC, ahead of it and across a year end; saved `Meal.day` values are left as stored

### Phase 4: Targets, Exercise and Body
**Goal**: User gets a safe daily calorie target and macro goals that fit their body and goal, logs exercise and body measurements, and sees what is left today and how their weight is trending.
**Depends on**: Phase 3
**Requirements**: GOAL-01, GOAL-02, GOAL-03, GOAL-04, GOAL-05, GOAL-06, GOAL-07, EXER-01, EXER-02, EXER-03, BODY-01, BODY-02, BODY-03
**Success Criteria** (what must be TRUE):
  1. User enters sex, birth date, height, weight and activity level in metric or imperial units, picks lose, maintain or gain at a rate, and sees the computed daily calorie target with how it was worked out. An unsafe request is adjusted, and the app shows the original request and the reason.
  2. User can set macro goals in grams or percentages or start from a preset, and give each weekday its own targets. Changing targets later leaves past days judged against the target in force on that day.
  3. User can log one of about 100+ activities with a duration, see the estimated calories burned for their weight, and override that number. The diary shows remaining calories as target + exercise − food, using the add-back percentage (default 100%), and each macro against its goal, with no alarming red styling.
  4. User can log weight, body fat and measurements (one value per day per measure, editable and deletable). They see a weight chart with raw weigh-ins and a smoothed trend over a chosen range, and a forecast date for their goal weight once there is enough data.
**Plans**: 10/10 plans executed
**UI hint**: yes
**Research**: Needed. Exact calorie floors (1200 / 1500 kcal or 0.8 × BMR, medium confidence), wording for the loss-rate cap, the 2024 Adult Compendium edition, its redistribution terms (MET values must not be altered; email the maintainers before a public release) and whether its PDF values transcribe cleanly.
**Order inside phase**: targets (04-01 to 04-03) before the exercise budget (04-04, 04-05), then body (04-06 to 04-08). Exercise uses net `(MET − 1) × kg × hours`, labelled in the app, so the activity level is not counted twice.
**Carried from Phase 2**: TRK-05 is only partly done there (diary month files and `profile.json`). When exercise and body records are added, extend `journal::bundle_from_disk`, `check_bundle`, `restore_bundle` and the 02-02 backup and restore tests so they are backed up, restored by "everything", and kept out of the sync folder.

Plans:
**Wave 1**
- [x] 04-01-PLAN.md (wave 1): Goal engine in the crate: one format bump (JOURNAL_FORMAT 3, PROFILE_FORMAT 2) declaring exercise, body and target records; Mifflin-St Jeor with floors, caps, BMI and age guards and their explanations; units; macro modes and presets; dated weekday templates
- [x] 04-09-PLAN.md (wave 1, beside 04-01): The cited 2024 Compendium MET table built offline into `app/data/mets.tsv` (committed locally, permission pending, a header-only stand-in for public snapshots), with the count and codes not placed in its header; the permission email draft
- [x] 04-10-PLAN.md (wave 1, beside 04-01): Targets and Body section look: tile tokens, title inks, contrast-check pairs, target and trend icons, DESIGN.md entries

**Wave 2** *(blocked on 04-01)*
- [x] 04-02-PLAN.md (wave 2): Targets commands, the diary budget (Remaining, formula line, macro goals, template) and the trend-weight, ask-once and drift rules; backups carry the new records (TRK-05 carry-over)

**Wave 3** *(blocked on 04-02; 04-03 also on 04-10, 04-04 also on 04-09)*
- [x] 04-03-PLAN.md (wave 3): Targets page: About You with per-field units, the target with how it was worked out, My Own Number, add-back, drift note, macro editor, weekday plan and template dialog, draft and Save Targets
- [x] 04-04-PLAN.md (wave 3, beside 04-03): Exercise in the crate and commands: the 2024 Compendium table from 04-09 compiled in (and the public stand-in accepted), net kcal frozen at log time, override and Use estimate, custom activities, one undo and Copy Yesterday with food

**Wave 4** *(blocked on Wave 3)*
- [x] 04-05-PLAN.md (wave 4): Diary budget and exercise screens: Remaining cell, formula line, macro meters in amber words, the Exercise section, Add Exercise, Edit Exercise and New Activity
- [x] 04-06-PLAN.md (wave 4, beside 04-05): Body log in the crate and commands: one value per day per measure with ask-once, custom measures that archive, trend-first headline, chart data over six ranges and the goal forecast

**Wave 5** *(blocked on Wave 4)*
- [x] 04-07-PLAN.md (wave 5): Body page, Log Measurement, the d3-scale legitimacy checkpoint, and the reusable LineChart (d3 scales only) with range picker and table view

**Wave 6** *(blocked on 04-07)*
- [x] 04-08-PLAN.md (wave 6): Log Weight from the Diary with the drift offer, Edit Measurements and Manage Measures, and the finishing UI review with both reviewers

### Phase 5: Scanning, Insights and Release
**Goal**: User can log packaged foods from a barcode or label photo and see their progress on a dashboard and in reports. Health data stays private and can be deleted.
**Depends on**: Phase 4
**Requirements**: SCAN-01, SCAN-02, SCAN-03, SCAN-04, SCAN-05, SCAN-06, BODY-04, BODY-05, BODY-06, BODY-07, PRIV-02, PRIV-03, PRIV-04
**Success Criteria** (what must be TRUE):
  1. User can pick or drop a photo of a UPC/EAN barcode, see the product looked up, choose an amount and add it to a meal. A product scanned before also works offline.
  2. User can pick or drop a nutrition-label photo and get an editable draft custom food (per serving and per 100 g handled, kJ converted). Online and OCR values with obvious errors are flagged, nothing is saved without review, and when a food is not found the app offers database, then barcode, then label photo, then manual entry.
  3. User has a Home dashboard tab with today's calories and macros, planned meals and recent activity; the share of days meeting macro targets over the last week, month, 3 months, 6 months, year and all time; a streak of consecutive logged days; a daily energy bar chart (x = day, y = kcal) stacked and colour-coded by kcal from protein, carbs and fat (alcohol when known); and a weight-change chart (x = date, y = change) with a dotted goal line. A Reports tab shows, over a chosen range of complete days: calories consumed as a colour donut, calories burned as resting energy (BMR) plus logged exercise, remaining calories, macro targets against actual, and a complete nutrient summary.
  4. User sees foods and their own recipes that fit the protein, carbs and fat left today.
  5. An About/data-sources screen credits USDA, Health Canada, Open Food Facts and the Compendium of Physical Activities. User can delete all their health data, including its snapshots, in one action. Logs contain no health data, and online lookups send only the barcode or the search text.
**Plans**: 3 plans
**UI hint**: yes
**Research**: Needed. Test `rxing` on real phone photos (it has only been tested on generated images; collect 3-5 photos from the user). Recheck the Open Food Facts v3 product rate limit (design for 12 per minute). Run a timeboxed OCR bake-off of `ocrs` vs Windows OCR on 10-20 real labels. Confirm the USDA and CNF licence wording before release.

Plans:
- [x] 05-01: Barcode and label capture: `rxing` decode with multi-scale and rotation retry, check digit verified before any lookup, Open Food Facts v3 with a GTIN cache and a validation pass, label photo to draft custom food, the not-found chain
- [x] 05-02: Home dashboard (macro hit rate by range, logging streak, stacked energy chart, weight-change chart with goal line) and Reports tab (calorie donut, BMR + exercise burned, remaining calories, macros vs targets, full nutrient summary over complete days), remaining-macro suggestions from the database and the user's recipes
- [x] 05-03: Privacy and release review: About/data-sources screen, delete all health data with snapshot pruning, audit of logs and outgoing requests

**Owner request (added 2026-11-20), to plan with this phase:** the user can long-press a sidebar tab and move it anywhere in the sidebar order. Today the order is the fixed `sections` list in `desktop/src/lib/Sidebar.svelte` (Diary, Targets, Body, Recipes, Groceries, Pantry, Foods, Meal Plan, Menus, Browser), and the app always opens on Recipes (`section = $state('recipes')` in `desktop/src/App.svelte`).

Also decided by the owner:
- The new Home dashboard tab (05-02) is the first tab in the sidebar by default, until the user moves it.
- Each sidebar tab has a small vertical-dots button (⋮, three dots; the owner is open to two dots if three looks cluttered, but two can read as a drag grip, so compare both in the build), shown quietly so the sidebar stays uncluttered. That button, or right-clicking the tab (both offered), opens a small menu with **Make Launch Page**, which sets the tab Tiffin opens on at start. This choice lives in the sidebar, not on the Settings page. Default until the user picks one: Home (confirmed 2026-11-21). The order and the launch page are saved in the library's `Settings`. Folder sync keeps settings per computer, so they stay on each computer; the owner chose to keep it that way for now (2026-11-21), and cross-device sync of them waits for the web/mobile sync design. Phase order confirmed 2026-11-21: 05-02 (dashboard, Reports, these sidebar changes) first; 05-01 waits for the owner's 3-5 real barcode and label photos; then 05-03. The same menu is the natural place for the keyboard way to reorder (Move Up / Move Down) and Reset Order.

Decide when planning:
- Scope: only that section list, or also the Library views and categories below it; Settings stays pinned at the bottom.
- Where the order is saved: a per-device preference (like other view choices in `localStorage`), or `Settings` in the library so it follows the user to other devices (PRODUCT.md wants one layout everywhere; a new `Settings` field needs a serde default, not a format bump).
- A keyboard way to do the same move (for example a "Move Up / Move Down" menu or Alt+Arrow on a focused tab), since a long-press drag alone is mouse- and touch-only; plus a way back to the default order.
- How long-press tells itself apart from a click, and that a press that never moves still opens the tab.

## Progress

**Execution Order:**
Phases execute in numeric order: 1 → 2 → 3 → 4 → 5

| Phase | Plans Complete | Status | Completed |
|-------|----------------|--------|-----------|
| 1. Cleanup, Data Safety and Security | 8/8 | Complete    | 2026-11-14 |
| 2. Tracker Data and Food Database | 8/8 | Complete    | 2026-11-17 |
| 3. Food Diary | 5/5 | Complete    | 2026-11-17 |
| 4. Targets, Exercise and Body | 10/10 | Complete    | 2026-11-20 |
| 5. Scanning, Insights and Release | 3/3 | Complete    | 2026-11-23 |

**Coverage:** 60/60 v1 requirements mapped (see REQUIREMENTS.md, Traceability).

## Backlog

### Phase 999.1: Follow-up — Phase 02.1 deferred UAT follow-up: Test 3 (BACKLOG)

**Goal:** Prove UPD-04: an update signed with the wrong key is refused and Tiffin keeps running
**Source phase:** 02.1
**Deferred at:** 2026-11-17 during /gsd-verify-work 02.1 session completion
**Follow-ups:**
- [x] Rust unit test for the `BAD_SIGNATURE` refusal mapping in `desktop/src-tauri/src/update.rs` (runs in the release workflow on MSVC; the local windows-gnu toolchain cannot load it)
- [x] Test 3: real wrong-key refusal run with a throw-away-key build (done 2026-12-09: a 0.0.1 build against a local feed offering 99.0.0 signed with a throw-away key refused it with the security-check message and kept running)
