# Codebase Structure

**Analysis Date:** 2026-11-13

## Directory Layout

```
RecipeStorageApp/                       # repo root (not a git repo)
├── app/                                # Rust crate `recipe_box`: domain logic + classic egui app
│   ├── src/                            # library root lib.rs, binary main.rs, domain modules
│   │   └── ui/                         # egui screens (classic window only)
│   ├── data/                           # foods.tsv, bundled font + OFL licence
│   ├── tools/                          # build_foods.py (generates foods data)
│   ├── shots/                          # demo-data library and screenshots
│   ├── mechanics.json                  # rule values read from the original app
│   └── MECHANICS.md                    # write-up of those rules
├── desktop/                            # Tauri + Svelte app (the new UI)
│   ├── src/                            # Svelte front end
│   │   ├── lib/                        # screens, dialogs, api.ts, timers.svelte.ts
│   │   └── assets/fonts/               # bundled font + OFL licence
│   ├── src-tauri/                      # Rust command layer (depends on ../../app)
│   │   ├── src/                        # lib.rs + one file per feature area
│   │   ├── capabilities/               # Tauri permission capability
│   │   ├── gen/schemas/                # generated Tauri schemas (do not edit)
│   │   └── icons/                      # app icons
│   └── .vscode/                        # editor recommendations
├── .impeccable/                        # design-review tool state (config, surfaces, cache)
├── .planning/codebase/                 # generated codebase maps (this document set)
├── checks/                             # review round outputs (round-0 … round-8, asks)
├── capture/                            # capture notes (README only)
├── inbox/                              # empty recipe inbox folder in the repo
├── investigation.cany/                 # investigation evidence, journal, unknowns (JSON/JSONL)
├── logo-concepts/                      # logo exploration notes
├── pinned/                             # play log
├── reference/                          # third-party design analysis (not applied)
├── referenceImages/                    # reference pictures
├── DESIGN.md                           # root design notes (third-party brand analysis)
├── PRODUCT.md                          # product principles
├── Tiffin-Name-and-Logo-Guideline.md   # naming and logo guideline
├── Tiffin logo*.png                    # logo files
├── craft.json, feed.json, usage.json   # tool data files
└── build-activity.log                  # build log
```

## Directory Purposes

**`app/src/`:**
- Purpose: all domain logic and the classic window.
- Contains: `.rs` modules. `lib.rs` declares the modules for the `recipe_box` crate; `main.rs`
  declares them again for the binary.
- Key files: `model.rs` (data types), `storage.rs` (load/save/backup/sync), `importer.rs`
  (web and text import), `ingredients.rs` (amounts and units), `groceries.rs` (list rules),
  `nutrition.rs` (nutrition math), `rules.rs` (site rules), `instance.rs` (single instance),
  `inbox.rs` (recipe inbox), `selftest.rs` (release checks).

**`app/src/ui/`:**
- Purpose: egui screens for the classic window.
- Contains: one file per section or dialog area.
- Key files: `mod.rs` (root `App`, navigation, dialogs, autosave), `recipes.rs` (recipe
  browser and detail), `review.rs` (post-import review), `groceries.rs`, `pantry.rs`, `meals.rs`,
  `myfoods.rs`, `settings.rs`, `photos.rs`, `widgets.rs` (shared widgets).
- Compiled only when the `egui` feature is on (the default).

**`app/data/`:**
- Purpose: static data bundled with the crate.
- Contains: `foods.tsv`, font and licence.
- Generated: `foods.tsv` from `app/tools/build_foods.py`.
- Committed: Yes.

**`app/shots/`:**
- Purpose: demo library and screenshot output for `--screenshot` and `--data-dir` testing.
- Contains: `demo-data/library.json`, `demo-data/history/snapshot-*.json`.
- Generated: partly (screenshots, snapshots).
- Committed: Yes (demo data).

**`desktop/src/`:**
- Purpose: the Svelte front end for the Tauri window.
- Contains: `App.svelte` (root, routing, toasts, dialogs), `main.ts` (mount), `app.css`
  (styles, including the `mica` class), `lib/` (components).
- Key files: `lib/api.ts` (all `invoke` calls and TypeScript types), `lib/Sidebar.svelte`,
  `lib/RecipeList.svelte`, `lib/RecipeDetail.svelte`, `lib/RecipeEditor.svelte`,
  `lib/CookMode.svelte`, `lib/timers.svelte.ts`.

**`desktop/src/lib/`:**
- Purpose: one component per screen or dialog.
- Naming: `<Name>Page.svelte` for full sections (`PantryPage`, `MealsPage`, `MenusPage`,
  `GroceriesPage`, `ImportPage`, `ReviewPage`, `SettingsPage`); `<Name>Dialog.svelte` for modal
  dialogs (`GroceryDialog`, `MealDialog`, `ApplyMenuDialog`); shared controls are generic names
  (`Dialog`, `Menu`, `Segmented`, `Icon`, `Stars`, `Photo`, `FoodArt`).

**`desktop/src-tauri/src/`:**
- Purpose: Tauri commands and per-feature glue.
- Contains: `lib.rs` (state, `Overview`/`Card`/`Detail` view structs, shared helpers `mutate`
  and `change`, the command list and `run()`), and `grocery.rs`, `pantry.rs`, `meals.rs`,
  `menus.rs`, `importing.rs`, `settings.rs`.
- Entry: `main.rs` only calls `recipe_box_desktop::run()`.

**`desktop/src-tauri/gen/`:**
- Purpose: schemas generated by Tauri's build step.
- Generated: Yes.
- Committed: Yes. Do not edit by hand.

**`.planning/codebase/`:**
- Purpose: reference documents for planning and execution.
- Generated: Yes, by `/gsd-map-codebase`.

**Non-code folders (`checks/`, `investigation.cany/`, `reference/`, `referenceImages/`,
`logo-concepts/`, `pinned/`, `capture/`, `inbox/`):**
- Purpose: review outputs, investigation records, design references, and notes. None of them
  is read by the build.
- Treat as data, not source.

## Key File Locations

**Entry Points:**
- `app/src/main.rs`: classic app `main`, argument handling, window setup.
- `app/src/lib.rs`: crate root for `recipe_box`.
- `desktop/src-tauri/src/main.rs`: Tauri binary entry.
- `desktop/src-tauri/src/lib.rs`: `run()`, the Tauri builder and command registration.
- `desktop/src/main.ts`: Svelte mount.
- `desktop/src/App.svelte`: web root component.

**Configuration:**
- `app/Cargo.toml`: crate features (`egui` default), dependencies, dev profile.
- `desktop/src-tauri/Cargo.toml`: Tauri crate and its path dependency on `../../app`.
- `desktop/src-tauri/tauri.conf.json`: window and bundle settings.
- `desktop/src-tauri/capabilities/default.json`: Tauri permissions.
- `desktop/package.json`: Svelte, Vite and Tauri CLI scripts (`dev`, `build`, `check`, `tauri`).
- `desktop/vite.config.ts`, `desktop/svelte.config.js`, `desktop/tsconfig*.json`: front-end
  build and type settings.

**Core Logic:**
- `app/src/model.rs`: `Library` and all record types.
- `app/src/storage.rs`: persistence, backups, sync.
- `app/src/importer.rs`: import pipeline.
- `app/src/ingredients.rs`: ingredient parsing and scaling.
- `app/src/groceries.rs`, `app/src/nutrition.rs`, `app/src/cooking.rs`: domain rules.
- `desktop/src-tauri/src/lib.rs`: command layer core.

**Testing:**
- Rust unit tests sit in `#[cfg(test)] mod tests` blocks at the bottom of each file
  (for example `desktop/src-tauri/src/lib.rs` and `app/src/instance.rs`).
- `app/src/selftest.rs`: release checks run by `recipe_box --self-test`, with fixtures from
  `app/src/rules.rs`.
- No Svelte or front-end test files are present. Checks are `npm run check` in `desktop/`
  (svelte-check and tsc).

## Naming Conventions

**Files:**
- Rust modules: `snake_case.rs`, one concept per file (`storage.rs`, `importer.rs`).
- Svelte components: `PascalCase.svelte` (`RecipeEditor.svelte`).
- Svelte runes module: `camelCase.svelte.ts` (`timers.svelte.ts`).
- TypeScript utility: `camelCase.ts` (`api.ts`).
- Data files: `snake_case` or `kebab-case` for runtime files (`recipe-box-sync.json`,
  `library.json`, `snapshot-<unix-seconds>.json`).

**Directories:**
- Lower-case, single word (`ui`, `lib`, `src-tauri`). Root-level notes use UPPER case
  (`DESIGN.md`, `PRODUCT.md`).

**Rust identifiers:**
- Types `PascalCase`; functions and fields `snake_case`; constants `SCREAMING_SNAKE_CASE`
  (`SNAPSHOT_MIN_GAP`, `CLASSIC_OPEN`).
- Tauri commands are `snake_case` functions and are called from TypeScript with the same name
  (`save_recipe` in Rust, `saveRecipe` wrapper in `api.ts`, `invoke('save_recipe')`).

**TypeScript identifiers:**
- Types `PascalCase` (`Card`, `Overview`, `Draft`); functions and wrappers `camelCase`.

## Where to Add New Code

**New domain rule or data type (both shells need it):**
- Implementation: `app/src/<feature>.rs`, then add `pub mod <feature>;` to **both**
  `app/src/lib.rs` and `app/src/main.rs`.
- Types: `app/src/model.rs`. Fields that are saved must have serde defaults so older
  `library.json` files still load.
- Tests: a `#[cfg(test)] mod tests` block in the same file; add a release check to
  `app/src/selftest.rs` when the rule is user-visible.

**New Tauri feature (web screen plus command):**
- Command: `desktop/src-tauri/src/<feature>.rs` with `#[tauri::command]` functions; register
  each one in `generate_handler!` in `desktop/src-tauri/src/lib.rs`.
- Writes: call `crate::mutate` (or `change`) so the instance check and reload-from-disk
  happen.
- TypeScript types and wrapper: `desktop/src/lib/api.ts`.
- Screen: `desktop/src/lib/<Name>Page.svelte`, plus a `section` value in `App.svelte` and a
  sidebar entry in `desktop/src/lib/Sidebar.svelte`.

**New egui screen or dialog (classic window only):**
- Implementation: `app/src/ui/<area>.rs`, declared in `app/src/ui/mod.rs`.
- Shared widgets: `app/src/ui/widgets.rs`.

**New web component:**
- Implementation: `desktop/src/lib/<Name>.svelte`. Use `Dialog.svelte` for modal dialogs and
  `Menu.svelte` for context menus.
- Styles: `desktop/src/app.css`, using the existing CSS variables for label colours
  (`labelVar()` in `api.ts`).

**Site import rule:**
- `app/src/rules.rs`: add a `SiteRule` with its fixture page. Run `--self-test` to check it.

**Utilities:**
- Rust shared helpers: the matching domain module in `app/src/`, not `desktop/src-tauri/`.
- Web shared helpers: `desktop/src/lib/` (a `.ts` file next to `api.ts`).

## Special Directories

**`app/target/`, `desktop/src-tauri/target/`, `desktop/node_modules/`:**
- Purpose: build output and installed dependencies.
- Generated: Yes.
- Committed: No (ignored). Skipped in this map.

**`desktop/src-tauri/gen/`:**
- Purpose: Tauri-generated permission schemas.
- Generated: Yes.
- Committed: Yes.

**`app/shots/`:**
- Purpose: demo library for `--data-dir` runs (`npx tauri dev -- -- --data-dir app/shots/demo-data`).
- Generated: partly.
- Committed: Yes.

**`%APPDATA%\RecipeBox\` (outside the repo):**
- Purpose: the live library, photos, history snapshots, instance file.
- Generated: Yes, at runtime.
- Committed: No.

**`%USERPROFILE%\Documents\Recipe Box Backups` (outside the repo):**
- Purpose: one-file backups (`.recipebox`).
- Generated: Yes, at runtime.

---

*Structure analysis: 2026-11-13*
