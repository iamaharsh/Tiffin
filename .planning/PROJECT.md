# Tiffin (code name: Recipe Box)

## What This Is

A recipe manager for home cooks: it saves recipes from the web, helps you cook, plans meals and groceries, and calculates nutrition. It started as an improved rebuild of Paprika 3 and now runs as a Tauri + Svelte desktop app on Windows. This milestone removes the old egui app, fixes data-safety and security holes, and adds a full calorie and health tracker inspired by Cronometer and MyFitnessPal. The tracker covers a food diary, macros, exercise, biometrics and goals, with barcode and nutrition-label scanning from images.

## Core Value

Your recipe library and food diary are never lost or silently corrupted. Logging what you ate, from the database, a barcode, a label photo or one of your own recipes, gives correct calories and macros against a target that fits your goals.

## Requirements

### Validated

<!-- Inferred from the existing codebase (see .planning/codebase/). -->

- ✓ Recipe library: create, edit, photos, categories/cuisines, pin, trash, paged list, search — existing
- ✓ Web import with per-line confidence flags, review/cleanup view, 12 tested site rules plus a rules-update file — existing
- ✓ Recipe inbox folder and `--import` flag (Claude and other apps can send recipes) — existing
- ✓ Cook mode with step-by-step view, timers and scaling — existing
- ✓ Meal plans, menus, grocery lists grouped by store section, pantry with expiry and pantry-aware lists — existing
- ✓ Nutrition per recipe from bundled USDA/CNF table (`app/data/foods.tsv`), editable estimates — existing
- ✓ My Foods (branded products) filled from a product link, barcode number (Open Food Facts) or label photo (Windows OCR) — existing
- ✓ Health tracker export files (Cronometer/MyFitnessPal-ready CSV/JSON) — existing
- ✓ Snapshots with rollback, one-file backup/restore, folder sync with merge and retry back-off — existing
- ✓ Duplicate detection and merge, self-tests, single-instance Tauri app, installer — existing
- ✓ All screens ported to the Tauri + Svelte desktop app (`desktop/`) with the new Mac-style design — existing
- ✓ Classic egui app removed completely; `app/` is a logic-only library and the Tauri app is the only front end — Phase 1
- ✓ All classic-app interaction removed (`instance::is_running()` lock-out, egui feature, `main.rs`, `ui/`) — Phase 1
- ✓ An unreadable library file is kept under a dated name, the user sees a clear message, and the app never overwrites it with sample data; a newer-version library opens read-only — Phase 1
- ✓ Image and page downloads accept only http/https URLs, cannot inject curl options and cannot reach local hosts — Phase 1
- ✓ The app looks and installs as Tiffin (icon, palette, lockup in Settings › About, Light / Dark / Follow Windows choice); `%APPDATA%\RecipeBox` stays put and the Documents folders move to Tiffin names without losing a file — Phase 02.1
- ✓ Self-update from signed GitHub Releases with a snapshot first and an unsaved-edit guard; the release feed links straight to the installer — Phase 02.1 (the wrong-key refusal is not yet tested: backlog 999.1)
- ✓ Segmented sort control on Recipes and Pantry — Phase 02.1
- ✓ Tracker storage kept apart from the library (monthly files plus profile, atomic saves, local-day dates); backups carry it and it stays out of folder sync — Phase 2
- ✓ Search a bundled offline food database (USDA + Canadian, about 18k foods, typo-tolerant) and branded foods online via Open Food Facts on demand; units limited to what a food supports; custom foods by hand; unknown nutrients stay unknown — Phase 2
- ✓ Food diary by meal (Breakfast, Lunch, Dinner, Snacks) with day navigation; log database foods, My Foods, recipes by servings or grams and quick adds; entries frozen at log time; edit, move, delete with undo, copy a day or meal, mark complete, log today's planned meals — Phase 3

### Active

**Health and calorie tracking (desktop)**
- [ ] Daily totals for calories, protein, carbs and fat against targets
- [ ] Macro goals as grams or percentages, with presets (e.g. high-protein, low-carb)
- [ ] Exercise log (running, weightlifting, swimming, etc.) that estimates energy burned and adds it to the day's budget
- [ ] Profile with height, weight, age, sex and activity level, plus a goal rate (e.g. lose 0.5 kg/week); the app computes the daily calorie target
- [ ] Log body weight, body-fat percentage and body measurements over time, with trend charts
- [ ] Barcode from an image (picked or dropped on desktop): look up the product and log it with a chosen amount
- [ ] Nutrition-label photo creates a custom food when the database has no match

### Out of Scope

- Sync merge bugs (deleted pantry/grocery/meal/menu items come back, meals link to the wrong recipe) — deferred until mobile and web exist, when sync gets redesigned anyway
- QR codes — the user wants standard product barcodes (UPC/EAN) only
- AI meal-photo recognition — needs a paid AI API; deferred to a later milestone
- Voice logging — deferred to a later milestone
- Wearable and health-platform sync (Apple Health, Google Health, Garmin, Fitbit, Oura) — phone-only platforms; moves to the mobile milestone
- Live camera scanning — mobile milestone only; desktop reads images instead
- Web version — milestone 2
- iOS and Android apps — milestone 3
- New features in the egui UI — being deleted

## Context

- Brownfield. One Rust crate `recipe_box` (`app/`) owns all data rules; the Tauri shell (`desktop/src-tauri/`) is a thin command layer; the Svelte UI (`desktop/src/`) calls it through `desktop/src/lib/api.ts`. Codebase map: `.planning/codebase/`.
- The whole library is one JSON document (`Library` in `app/src/model.rs`) saved atomically under `%APPDATA%\RecipeBox\`, with `.bak`, snapshots and backups. The diary and biometrics will live in the same store unless research says otherwise.
- Every Tauri write goes through `mutate()` (reload from disk, change, save); `Store::check_unlocked` refuses writes while the library is damaged or from a newer build. `replace_library` is the only path that bypasses `mutate` (the way out of the damaged state).
- `Store::load` tells missing, damaged and newer-format files apart (Phase 1); downloads go through one vetted `download()` (http/https only, local hosts refused, redirects re-checked).
- Existing building blocks the tracker should reuse: nutrition math and food table (`app/src/nutrition.rs`, `app/data/foods.tsv`, `app/tools/build_foods.py`), My Foods, Open Food Facts barcode lookup, Windows OCR for label photos (`app/src/labels.rs`), health export (`app/src/health.rs`).
- Design reference: 41 Cronometer screenshots in `referenceImages/cronometer/` (dashboard, diary, trends/charts, weight charts, targets + profile, macro scheduler, fasting, settings). Follow the app's own design system (`DESIGN.md`), not Cronometer's look.
- The user doesn't code; they run the app with `npm.cmd run tauri dev` from PowerShell. They track macros themselves (gram-measured high-protein bowls, seitan, protein powder).
- The user wants Claude to decide open questions and state "I decided: …".

## Constraints

- **Tech stack**: Rust + Tauri 2 + Svelte 5. Logic goes in the `recipe_box` crate so later web and mobile builds can reuse it.
- **Platform**: Windows desktop this milestone. Code must not lock out a later web, iOS or Android build (keep logic out of the UI, and no Windows-only APIs in core logic without a fallback path).
- **Offline-first**: core logging works offline against the bundled database. Online lookups (Open Food Facts) are an enhancement and fail gracefully.
- **Data safety**: no change may lose or overwrite user data. Format changes need migration and go through the existing snapshot/backup path.
- **Security**: URLs from imported pages are untrusted. Validate them at the shared function, not at the callers.
- **Licensing**: food data must be redistributable (USDA FDC is public domain; Open Food Facts is ODbL; Health Canada CNF is under the open government licence).

## Key Decisions

| Decision | Rationale | Outcome |
|----------|-----------|---------|
| Delete the egui app instead of locking it out | Two front ends writing one file caused lost edits; the Tauri port is complete | ✓ Good — done in Phase 1, shortcuts migrated |
| Defer sync merge fixes | Sync gets redesigned for web and mobile anyway | — Pending |
| Barcodes only, no QR | User's choice; packaged foods use UPC/EAN | — Pending |
| Offline food base + online Open Food Facts | Large generic database works offline; branded and barcode data needs a live source; free with no account | — Pending |
| Desktop reads barcode and label images, no live camera | Camera scanning is planned for mobile | — Pending |
| Calorie target uses Mifflin-St Jeor × activity factor, adjusted for goal rate; exercise adds to budget | Industry standard, matches Cronometer and MyFitnessPal behaviour | — Pending |
| Milestones: 1 cleanup + desktop tracker, 2 web, 3 iOS/Android | User approved | — Pending |
| Newer-ness decided by the existing `format` field only; newer libraries, backups and snapshots are read-only or refused | No new field needed; an older build never strips newer data | ✓ Good — Phase 1 |
| Public name Tiffin; "Recipe Box" stays as the internal code name for now | Tiffin-Name-and-Logo-Guideline.md records the choice | ✓ Good — shipped as 0.2.0/0.2.1 in Phase 02.1 |
| Updates ship through a public GitHub repo (code-only snapshot, MIT) and a CI step that rewrites latest.json to direct download links | Owner made the repo public 2026-11-16; tauri-action only writes API asset links | ✓ Good — Phase 02.1 (next tag is the CI step's first real run) |
| Sidebar stays plain; the lockup lives only in Settings › About | Owner at UAT 2026-11-17 | ✓ Good — Phase 02.1 |

## Evolution

This document evolves at phase transitions and milestone boundaries.

**After each phase transition** (via `/gsd-transition`):
1. Requirements invalidated? → Move to Out of Scope with reason
2. Requirements validated? → Move to Validated with phase reference
3. New requirements emerged? → Add to Active
4. Decisions to log? → Add to Key Decisions
5. "What This Is" still accurate? → Update if drifted

**After each milestone** (via `/gsd-complete-milestone`):
1. Full review of all sections
2. Core Value check — still the right priority?
3. Audit Out of Scope — reasons still valid?
4. Update Context with current state

---
*Last updated: 2026-11-17 after Phase 3*
