# Requirements: Tiffin (code name: Recipe Box)

**Defined:** 2026-11-13
**Core Value:** Your recipe library and food diary are never lost or silently corrupted. Logging what you ate, from the database, a barcode, a label photo or one of your own recipes, gives correct calories and macros against a target that fits your goals.

## v1 Requirements

Milestone 1: cleanup and hardening, then the desktop health tracker.

### Cleanup (single front end)

- [x] **CLEAN-01**: The classic egui app is gone: `app/src/ui/`, `app/src/main.rs`, the `egui` feature and the eframe/rfd dependencies are deleted, and `app/` builds as a logic-only library
- [x] **CLEAN-02**: All classic-app coexistence code is removed (`instance::is_running()` checks, read-only lock-out, "classic window open" banner, reload-before-every-write that existed only for the second writer)
- [x] **CLEAN-03**: Recipes sent by Claude (inbox folder and `--import`) still arrive in the desktop app after the old exe is gone, and the `recipe-box` Claude skill points at the desktop app
- [x] **CLEAN-04**: Tests that lived in `app/src/ui/` are moved, not lost, and all crate and desktop tests pass
- [x] **CLEAN-05**: The repository has a root `.gitignore` covering build output, `node_modules` and personal data

### Data Safety

- [x] **SAFE-01**: When `library.json` is missing, the app starts with a fresh library (first run); if `library.json.bak` is readable it is restored instead, with a notice
- [x] **SAFE-02**: When `library.json` exists but cannot be read, the app keeps it under a dated name, shows a clear message with the file location, and never saves sample data over it
- [x] **SAFE-03**: When the main file is damaged but `library.json.bak` is good, the app recovers from the backup and says so; a damaged file is never rotated into `.bak`
- [x] **SAFE-04**: A library written by a newer version opens read-only with an explanation instead of being re-saved without the newer fields
- [x] **SAFE-05**: The data folder `%APPDATA%\RecipeBox\` stays where it is through the Tiffin rename

### Security

- [x] **SEC-01**: Image and page downloads accept only `http`/`https` URLs, checked in the shared download function rather than in each caller
- [x] **SEC-02**: URLs passed to curl cannot be read as curl options and cannot be redirected to `file://` or other non-web schemes
- [x] **SEC-03**: The label-OCR helper does not paste file paths into PowerShell script text

### Tracker Foundations

- [x] **TRK-01**: Diary, exercise and body data are stored separately from the recipe library (monthly files plus a profile file), saved atomically, and protected from damage the same way as the library
- [x] **TRK-02**: Diary days are the user's local calendar date, so a meal logged late in the evening lands on the correct day
- [x] **TRK-03**: A nutrient a food does not report shows as unknown ("–") and is never counted as zero
- [x] **TRK-04**: Each logged entry keeps the nutrition values it was logged with; later edits to a recipe, My Food or the database never change past days
- [x] **TRK-05**: Backups include the diary, exercise, body data and profile, and restore can bring back recipes only or everything; older backups still restore

### Food Database

- [x] **FOOD-01**: User can search a bundled offline database of generic foods (USDA Foundation/SR Legacy/FNDDS + Canadian Nutrient File, about 18k foods) with results ranked by relevance, tolerant of typos
- [x] **FOOD-02**: User can search branded foods online through Open Food Facts on demand (not as-you-type), and the app works normally when offline
- [x] **FOOD-03**: Search shows the user's recent and frequent foods, My Foods and recipes alongside database results
- [x] **FOOD-04**: User can pick an amount in grams, ounces, cups, tablespoons, servings or pieces, but only in units the food supports (volumes need density data)
- [x] **FOOD-05**: User can create a custom food by hand

### Diary

- [x] **DIARY-01**: User can view a day's diary split into Breakfast, Lunch, Dinner and Snacks, and move between days or jump to a date
- [x] **DIARY-02**: User can add a food to a meal with an amount, and calories and macros recalculate instantly
- [x] **DIARY-03**: User can log a number of servings (or grams) of one of their own recipes, using the recipe's calculated nutrition
- [x] **DIARY-04**: User can log a My Food (branded product)
- [x] **DIARY-05**: User can edit an entry's amount, move it to another meal, or delete it with undo
- [x] **DIARY-06**: User can quick-add calories (with optional macros) without picking a food
- [x] **DIARY-07**: User sees per-meal and daily totals for calories, protein, carbs, fat and fiber, plus net carbs
- [x] **DIARY-08**: User can copy the previous day or a single meal into the current day
- [x] **DIARY-09**: User can mark a day complete; only complete days count in averages and reports
- [x] **DIARY-10**: User can log today's planned meals from the meal plan in one step

### Targets and Profile

- [x] **GOAL-01**: User can enter sex, birth date, height, weight and activity level (everyday activity, not workouts), in metric or imperial units
- [x] **GOAL-02**: User can set a goal (lose, maintain or gain at a chosen rate) and the app computes a daily calorie target with Mifflin-St Jeor and shows how it got there
- [x] **GOAL-03**: Calorie targets are kept above safe minimums and loss rates are capped; when the app adjusts a request it shows the original request and the reason
- [x] **GOAL-04**: User can set macro goals as grams or percentages, or start from presets (balanced, high-protein, low-carb, keto)
- [x] **GOAL-05**: The diary shows remaining calories as target + exercise − food, and each macro against its goal, without alarming red styling
- [x] **GOAL-06**: Target changes are dated, so past days are judged against the target in force on that day
- [x] **GOAL-07**: User can set different targets for each weekday (for example training vs rest days)

### Exercise

- [x] **EXER-01**: User can log an activity (running, weightlifting, swimming and about 100+ others) with a duration, and the app estimates calories burned from MET values and their weight
- [x] **EXER-02**: User can override the estimated calories for an exercise entry
- [x] **EXER-03**: Logged exercise adds to the day's calorie budget, with a setting for how much is added back (default 100%), without double-counting the activity level

### Body and Trends

- [x] **BODY-01**: User can log body weight, body-fat percentage and body measurements (waist, hips, chest, etc.), one value per day per measure, and edit or delete them
- [x] **BODY-02**: User sees a weight chart with raw weigh-ins and a smoothed trend line over a selectable range
- [x] **BODY-03**: User sees a forecast date for reaching their goal weight once there is enough data
- [x] **BODY-04**: User sees charts of daily calories and macros over time
- [x] **BODY-05**: User sees a Home dashboard with today's calories, macros and planned meals, recent activity, macro-target hit rate over week / month / 3 months / 6 months / year / all time, a logging streak, a daily energy chart stacked by macro, and a weight-change chart with a goal line
- [x] **BODY-06**: User can view a Reports tab over a chosen date range (complete days only): calories consumed as a donut, calories burned as BMR + logged exercise, remaining calories, macros vs targets, and a complete nutrient summary
- [x] **BODY-07**: User sees suggestions of foods and their own recipes that fit the protein, carbs and fat remaining today

### Scanning (desktop: from images)

- [x] **SCAN-01**: User can pick or drop a photo of a product barcode (UPC/EAN); the app reads it and looks the product up
- [x] **SCAN-02**: After a barcode lookup, user can choose how much was eaten and add it to a meal in the diary
- [x] **SCAN-03**: Barcode lookups are cached, so a product scanned before works offline
- [x] **SCAN-04**: User can pick or drop a photo of a nutrition label and get an editable draft custom food (per-serving and per-100 g handled, kJ converted)
- [x] **SCAN-05**: Online and OCR values are checked for obvious errors and always shown for review before saving
- [x] **SCAN-06**: When a food isn't found, the app offers the next option: database → barcode → label photo → manual entry

### Privacy and Release

- [x] **PRIV-01**: Diary and body data stay on this PC (not in folder sync) this milestone, and the app says so
- [x] **PRIV-02**: Health data never appears in logs, and online lookups send only the barcode or search text
- [x] **PRIV-03**: An About/data-sources screen credits USDA, Health Canada, Open Food Facts and the Compendium of Physical Activities
- [x] **PRIV-04**: User can delete all their health data in one action, including its snapshots

### Tiffin Rebrand and Updates (Phase 02.1)

- [x] **BRAND-01**: The window title, installer, shortcuts, About/Settings and every user-facing string say Tiffin (shared error constants, backup file name, inbox README and Claude instructions included); backups named with the old "Recipe Box backup" stem still list and restore
- [x] **BRAND-02**: The app has the new Tiffin icon (taskbar, title bar, installer; .ico 16-256 px with a simplified mark at 16-32 px, legible at 16 px) and the "tiffin" wordmark lockup in Settings › About (the sidebar stays plain, owner decision at UAT 2026-11-17)
- [x] **BRAND-03**: The app uses the terracotta, cream, cocoa and olive palette in light and dark mode with all text at WCAG AA contrast, and DESIGN.md matches the shipped tokens; Settings › Appearance picks Follow Windows, Light or Dark, remembered on this PC
- [x] **BRAND-04**: The app installs as Tiffin (`fyi.tiffin.desktop`, `tiffin.exe`), and its first launch removes the old Recipe Box install and its Desktop and Start-menu shortcuts without touching `%APPDATA%\RecipeBox`
- [x] **BRAND-05**: The Backups, Tracker Exports and Inbox folders in Documents move once to their Tiffin names by copy, verify, then delete; on any failure nothing is deleted, the old folder stays in use, the user is told once, and the move retries on the next launch
- [x] **UPD-01**: A version tag on the public GitHub repo builds, signs and publishes the installer and `latest.json` to GitHub Releases
- [x] **UPD-02**: On launch the app checks for a newer signed release without blocking and shows a quiet banner (What's new, Install and restart, Later); Settings has Check for updates
- [x] **UPD-03**: A library snapshot is taken before an update installs; if it can't be taken, nothing is installed
- [x] **UPD-04**: An unsigned or tampered update is refused, and a network, signature or installer failure is shown as banner text while the current version keeps running
- [x] **SORT-01**: Recipes and Pantry sort with a segmented control that works with the keyboard and a screen reader and respects reduced motion, hidden in Recent and Top Rated, with the saved sort and sort behaviour unchanged
- [x] **FIX-01**: Saving a My Food with a name that already exists shows the warning under Name with focus on Name (02-UAT test 8)
- [x] **FIX-02**: The window is never see-through while the app loads (G-02-11)

## v2 Requirements

Deferred. Tracked but not in this milestone's roadmap.

### Tracker extras

- **XTRA-01**: Water tracking and day notes
- **XTRA-02**: Micronutrient panel (vitamins, minerals) and nutrient search
- **XTRA-03**: Saved custom meals and repeat items
- **XTRA-04**: Adaptive targets from weight trend and intake
- **XTRA-05**: Diary export as CSV

### Later milestones

- **WEB-01**: Web version of the app (milestone 2)
- **MOB-01**: iOS and Android apps with live camera barcode and label scanning (milestone 3)
- **MOB-02**: Wearable and health-platform sync (Apple Health, Google Health, Garmin, Fitbit, Oura) (milestone 3); until then desktop burned calories are BMR + logged exercise
- **SYNC-01**: Fix sync merge bugs (deleted items come back, meals link to wrong recipe) as part of the sync redesign
- **AI-01**: AI meal-photo recognition
- **VOICE-01**: Voice logging

## Out of Scope

| Feature | Reason |
|---------|--------|
| QR codes | User wants standard product barcodes only |
| Live camera scanning on desktop | Desktop reads images; camera belongs to mobile |
| Accounts, ads, social feeds | Not wanted; local-first app |
| Streaks and gamification | Eating-disorder sensitivity; neutral design |
| Fasting timer, progress photos, sleep, CGM, blood pressure | Outside the requested scope (re-confirmed 2026-11-17; fasting kept as a backlog idea) |
| Bundling the USDA Branded database | 3 GB; branded foods come from Open Food Facts |
| Guessed volume-to-weight conversions | Wrong numbers; volumes only where density data exists |
| New features in the egui UI | Being deleted |

## Traceability

Which phases cover which requirements. Updated during roadmap creation.

| Requirement | Phase | Status |
|-------------|-------|--------|
| CLEAN-01 | Phase 1 | Complete |
| CLEAN-02 | Phase 1 | Complete |
| CLEAN-03 | Phase 1 | Complete |
| CLEAN-04 | Phase 1 | Complete |
| CLEAN-05 | Phase 1 | Complete |
| SAFE-01 | Phase 1 | Complete |
| SAFE-02 | Phase 1 | Complete |
| SAFE-03 | Phase 1 | Complete |
| SAFE-04 | Phase 1 | Complete |
| SAFE-05 | Phase 1 | Complete |
| SEC-01 | Phase 1 | Complete |
| SEC-02 | Phase 1 | Complete |
| SEC-03 | Phase 1 | Complete |
| TRK-01 | Phase 2 | Complete |
| TRK-02 | Phase 2 | Complete |
| TRK-03 | Phase 2 | Complete |
| TRK-04 | Phase 3 | Complete |
| TRK-05 | Phase 2 | Complete |
| FOOD-01 | Phase 2 | Complete |
| FOOD-02 | Phase 2 | Complete |
| FOOD-03 | Phase 3 | Complete |
| FOOD-04 | Phase 2 | Complete |
| FOOD-05 | Phase 2 | Complete |
| DIARY-01 | Phase 3 | Complete |
| DIARY-02 | Phase 3 | Complete |
| DIARY-03 | Phase 3 | Complete |
| DIARY-04 | Phase 3 | Complete |
| DIARY-05 | Phase 3 | Complete |
| DIARY-06 | Phase 3 | Complete |
| DIARY-07 | Phase 3 | Complete |
| DIARY-08 | Phase 3 | Complete |
| DIARY-09 | Phase 3 | Complete |
| DIARY-10 | Phase 3 | Complete |
| GOAL-01 | Phase 4 | Complete |
| GOAL-02 | Phase 4 | Complete |
| GOAL-03 | Phase 4 | Complete |
| GOAL-04 | Phase 4 | Complete |
| GOAL-05 | Phase 4 | Complete |
| GOAL-06 | Phase 4 | Complete |
| GOAL-07 | Phase 4 | Complete |
| EXER-01 | Phase 4 | Complete |
| EXER-02 | Phase 4 | Complete |
| EXER-03 | Phase 4 | Complete |
| BODY-01 | Phase 4 | Complete |
| BODY-02 | Phase 4 | Complete |
| BODY-03 | Phase 4 | Complete |
| BODY-04 | Phase 5 | Complete |
| BODY-05 | Phase 5 | Complete |
| BODY-06 | Phase 5 | Complete |
| BODY-07 | Phase 5 | Complete |
| SCAN-01 | Phase 5 | Complete (owner's real-photo check pending) |
| SCAN-02 | Phase 5 | Complete (owner's real-photo check pending) |
| SCAN-03 | Phase 5 | Complete (owner's real-photo check pending) |
| SCAN-04 | Phase 5 | Complete (owner's real-photo check pending) |
| SCAN-05 | Phase 5 | Complete (owner's real-photo check pending) |
| SCAN-06 | Phase 5 | Complete (owner's real-photo check pending) |
| PRIV-01 | Phase 2 | Complete |
| PRIV-02 | Phase 5 | Complete |
| PRIV-03 | Phase 5 | Complete |
| PRIV-04 | Phase 5 | Complete |
| BRAND-01 | Phase 02.1 | Complete |
| BRAND-02 | Phase 02.1 | Complete |
| BRAND-03 | Phase 02.1 | Complete |
| BRAND-04 | Phase 02.1 | Complete |
| BRAND-05 | Phase 02.1 | Complete |
| UPD-01 | Phase 02.1 | Complete |
| UPD-02 | Phase 02.1 | Complete |
| UPD-03 | Phase 02.1 | Complete |
| UPD-04 | Phase 02.1 | Complete |
| SORT-01 | Phase 02.1 | Complete |
| FIX-01 | Phase 02.1 | Complete |
| FIX-02 | Phase 02.1 | Complete |

**Coverage:**
- v1 requirements: 72 total
- Mapped to phases: 72
- Unmapped: 0

---
*Requirements defined: 2026-11-13*
*Last updated: 2026-11-16 after Phase 02.1 planning (BRAND, UPD, SORT and FIX requirements added)*
