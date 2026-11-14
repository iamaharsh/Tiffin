<!-- GSD:project-start source:PROJECT.md -->

## Project

**Tiffin (code name: Recipe Box)**

A recipe manager for home cooks: it saves recipes from the web, helps you cook, plans meals and groceries, and calculates nutrition. It started as an improved rebuild of Paprika 3 and now runs as a Tauri + Svelte desktop app on Windows. This milestone removes the old egui app, fixes data-safety and security holes, and adds a full calorie and health tracker inspired by Cronometer and MyFitnessPal. The tracker covers a food diary, macros, exercise, biometrics and goals, with barcode and nutrition-label scanning from images.

**Core Value:** Your recipe library and food diary are never lost or silently corrupted. Logging what you ate, from the database, a barcode, a label photo or one of your own recipes, gives correct calories and macros against a target that fits your goals.

### Constraints

- **Tech stack**: Rust + Tauri 2 + Svelte 5. Logic goes in the `recipe_box` crate so later web and mobile builds can reuse it.
- **Platform**: Windows desktop this milestone. Code must not lock out a later web, iOS or Android build (keep logic out of the UI, and no Windows-only APIs in core logic without a fallback path).
- **Offline-first**: core logging works offline against the bundled database. Online lookups (Open Food Facts) are an enhancement and fail gracefully.
- **Data safety**: no change may lose or overwrite user data. Format changes need migration and go through the existing snapshot/backup path.
- **Security**: URLs from imported pages are untrusted. Validate them at the shared function, not at the callers.
- **Licensing**: food data must be redistributable (USDA FDC is public domain; Open Food Facts is ODbL; Health Canada CNF is under the open government licence).

<!-- GSD:project-end -->

<!-- GSD:stack-start source:codebase/STACK.md -->

## Technology Stack

## Languages

- Rust (edition 2021) - All recipe logic, storage, importer, nutrition, and the classic egui window in `app/src/`. The Tauri shell in `desktop/src-tauri/src/` is also Rust.
- TypeScript - Svelte front end and API client in `desktop/src/lib/api.ts`, `desktop/src/main.ts`, and `desktop/src/lib/timers.svelte.ts`.
- Svelte 5 components - Desktop UI screens in `desktop/src/App.svelte` and `desktop/src/lib/*.svelte`.
- Python - Offline data build script `app/tools/build_foods.py` (builds `app/data/foods.tsv` from USDA and Health Canada CSVs; not part of the runtime).
- PowerShell - Embedded scripts run at runtime for Windows OCR (`app/src/labels.rs`) and the desktop shortcut (`app/src/shortcut.rs`).
- CSS - Plain stylesheet in `desktop/src/app.css`.

## Runtime

- Native Windows desktop executable (primary target; `app/src/shortcut.rs`, `app/src/ingredients.rs` and `app/src/labels.rs` use Windows APIs). Code also has `macos`/`xdg-open` branches in `app/src/cooking.rs`.
- Tauri 2 webview runtime for the `desktop/` app (WebView2 on Windows).
- Standalone egui/eframe window for the classic app (`app/src/main.rs`).
- Cargo - Two crates, with lockfiles present: `app/Cargo.lock` and `desktop/src-tauri/Cargo.lock`.
- npm - `desktop/package.json`, lockfile `desktop/package-lock.json` present.
- Lockfile: present for both Cargo crates and the npm project.
- No package manifest at the repository root.

## Frameworks

- eframe 0.31 (egui) - Classic desktop UI, `app/Cargo.toml` (optional `egui` feature, on by default).
- Tauri 2.12.5 (`tauri`) - Desktop shell for the web UI, `desktop/src-tauri/Cargo.toml`. Config in `desktop/src-tauri/tauri.conf.json`.
- Svelte ^5.57.3 - Component framework for the web UI, `desktop/package.json`.
- `@tauri-apps/api` ^2.12.4 - Frontend bridge to Rust commands (`invoke`, `convertFileSrc`), used in `desktop/src/lib/api.ts`.
- Built-in Rust test harness (`#[cfg(test)]` modules, e.g. in `app/src/inbox.rs`, `app/src/labels.rs`, `desktop/src-tauri/src/importing.rs`, `desktop/src-tauri/src/lib.rs`).
- In-app self-test module `app/src/selftest.rs` (runs checks from the Settings window; used as a runtime check, not a test runner).
- No JS unit-test framework (no Vitest/Jest config present). Type checking only via `svelte-check` and `tsc`.
- Vite ^8.3.6 - Dev server (fixed port 5173, `strictPort`) and bundler, config `desktop/vite.config.ts`.
- `@sveltejs/vite-plugin-svelte` ^7.3.1 - Svelte compilation, `desktop/vite.config.ts`.
- `svelte.config.js` in `desktop/` is empty (`export default {}`).
- TypeScript ~6.0.3 - Type checking, configs `desktop/tsconfig.json`, `desktop/tsconfig.app.json`, `desktop/tsconfig.node.json`.
- `svelte-check` ^4.7.7 - Used by the `check` script.
- `@tauri-apps/cli` ^2.12.4 - `tauri` script; build hooks are `npm run dev` and `npm run build` (`desktop/src-tauri/tauri.conf.json`).
- `tauri-build` 2.7.4 - Build script, `desktop/src-tauri/build.rs`.

## Key Dependencies

- `scraper` 0.29 - HTML parsing for recipe pages (JSON-LD and microdata import).
- `ureq` 2 (features `native-tls`, `gzip`; default features off) - Blocking HTTP client for recipe pages, pictures, and Open Food Facts lookups.
- `native-tls` 0.2 - TLS backend for `ureq` (Windows SChannel by default).
- `image` 0.25 (`png`, `jpeg`, `webp`, `gif`, `bmp`, `ico`) - Photo decoding, resizing, and icon writing.
- `serde` 1 (`derive`) and `serde_json` 1 - Library file format, backups, Claude inbox JSON, and tracker exports.
- `base64` 0.22 - Photo encoding in backups.
- `rfd` 0.15 (optional, `egui` feature) - Native file dialogs.
- `eframe` 0.31 (optional, `egui` feature) - Classic window.
- `recipe_box` (path dependency `../../app`, `default-features = false`) - Reuses all logic from the classic crate without egui.
- `tauri` 2.12.5 - App shell and IPC.
- `tauri-plugin-single-instance` 2 - One window per user; second launches forward their arguments (`desktop/src-tauri/src/lib.rs`).
- `window-vibrancy` 0.8 (Windows only) - Mica backdrop, `mica` command in `desktop/src-tauri/src/lib.rs`.
- `serde` 1.0 (`derive`) - Command payloads.
- `@tauri-apps/api` ^2.12.4 - Runtime bridge.
- `@types/node` ^24.19.2 - Type definitions for config files.
- `@tsconfig/svelte` ^5.0.8 - Base TypeScript config.
- Bundled OFL-licensed font in `app/data/fonts/` (license `app/data/fonts/OFL.txt`) and `desktop/src/assets/fonts/` (license `desktop/src/assets/fonts/OFL.txt`).
- `app/data/foods.tsv` - Bundled food nutrition table (built offline from USDA FoodData Central and Health Canada CNF by `app/tools/build_foods.py`). Compiled into the binary with `include_str!` (`app/src/nutrition.rs` line 84), so no file is read at runtime.
- Unit and store-section data used by the parser is embedded in the Rust crate (see `app/src/ingredients.rs`); the `app/data/` folder itself holds only the food table and fonts.

## Configuration

- No required environment variables are read for configuration. Environment variables read at runtime, all for locating folders or user identity:
- `.env` files: none detected in the repository.
- `library.json` plus `history/` snapshots in the data folder (`app/src/storage.rs`).
- Photos folder under the data folder (`app/src/storage.rs` `photos_dir()`).
- Backups in `Documents/Recipe Box Backups` (`app/src/storage.rs` `backups_dir()`).
- Tracker exports in `Documents/Recipe Box Tracker Exports/<service>` (`app/src/health.rs`).
- Claude inbox folder with a README (`app/src/inbox.rs`).
- `app/Cargo.toml` - Crate `recipe_box`; `[features] default = ["egui"]`; dev profile `opt-level = 1`, dependencies `opt-level = 2`.
- `desktop/src-tauri/Cargo.toml` - Crate `recipe-box-desktop`, `crate-type = ["staticlib", "cdylib", "rlib"]`.
- `desktop/src-tauri/tauri.conf.json` - Window (1180x780, min 720x520, transparent), bundle targets `all`, icons in `desktop/src-tauri/icons/`, and CSP.
- `desktop/src-tauri/capabilities/default.json` - Tauri permissions for window `main`: `core:default` only.
- `desktop/src-tauri/gen/schemas/` - Generated Tauri schemas (generated; do not hand-edit).

## Platform Requirements

- Rust toolchain (stable; no `rust-version` pinned).
- Node.js with npm (no version pin file such as `.nvmrc` detected).
- Windows 10/11 for full functionality (OCR and shortcut features call PowerShell; the Tauri build targets Windows, macOS, Linux via `bundle.targets = "all"`).
- Tauri 2 prerequisites (WebView2 on Windows).
- Installed Windows desktop app. Built via `tauri build` for the web UI; classic app built via `cargo build` in `app/`.
- Data stays on the local machine in `%APPDATA%\RecipeBox`. No server or hosted backend.
- Optional sync through a user-chosen folder (OneDrive, Dropbox, or any folder), see `INTEGRATIONS.md`.
- Built frontend output in `desktop/dist/` (generated by `vite build`; git-ignored in `desktop/.gitignore`).

<!-- GSD:stack-end -->

<!-- GSD:conventions-start source:CONVENTIONS.md -->

## Conventions

## Scope of the Codebase

- `app/` - Rust crate `recipe_box` (lib at `app/src/lib.rs`, bin at `app/src/main.rs`). The classic egui desktop app is behind the `egui` feature (`app/Cargo.toml`). Logic modules (`storage.rs`, `importer.rs`, `nutrition.rs`, `groceries.rs`, `model.rs`, ...) are used by both UIs. UI code lives in `app/src/ui/`.
- `desktop/` - Tauri 2 shell (`desktop/src-tauri/`, crate `recipe-box-desktop`, depends on `recipe_box` with `default-features = false`) plus a Svelte 5 + TypeScript web UI (`desktop/src/`).

## Naming Patterns

- `snake_case.rs` one module per domain noun: `app/src/storage.rs`, `app/src/nutrition.rs`, `app/src/ui/meals.rs`.
- Tauri command modules in `desktop/src-tauri/src/` are named by feature: `grocery.rs`, `meals.rs`, `menus.rs`, `pantry.rs`, `settings.rs`, `importing.rs`.
- `snake_case` for functions, methods, locals (`parse_ingredient`, `write_atomic`, `snapshot_unless_recent` in `app/src/storage.rs`).
- Predicates often use `is_`/`has_`-style or plain nouns: `instance::is_running()`, `Timer::done`.
- Helpers that convert enums to UI strings are named `*_word` or `*_name`: `expiry_word` in `desktop/src-tauri/src/pantry.rs`.
- `PascalCase` structs and enums: `Library`, `Recipe`, `PantryItem`, `MealType`, `Expiry` (`app/src/model.rs`).
- Wire types for the web UI are `#[derive(Serialize)]` structs named after the TypeScript type they map to: `Card`, `Detail`, `Overview` in `desktop/src-tauri/src/lib.rs` match `desktop/src/lib/api.ts`.
- `SCREAMING_SNAKE_CASE`: `GONE` and `CLASSIC_OPEN` in `desktop/src-tauri/src/lib.rs`, `PHOTO_JPEG_QUALITY` in `app/src/storage.rs`. Shared user-facing error strings are constants so both UIs show the same text.
- Components: `PascalCase.svelte`, one component per file in `desktop/src/lib/` (`Dialog.svelte`, `RecipeDetail.svelte`, `TimerTray.svelte`). Top-level page shell is `desktop/src/App.svelte`.
- Non-component modules: `camelCase.ts` (`api.ts`), except runes-based state modules which use the `.svelte.ts` suffix: `desktop/src/lib/timers.svelte.ts`.
- Functions and variables: `camelCase` (`startTimer`, `formatLeft`, `refresh`, `startEdit`).
- Types: `PascalCase` aliases via `type` (not `interface`): `Card`, `Detail`, `Draft`, `Piece`, `MealType` in `desktop/src/lib/api.ts`.
- Union string literal types for enumerations: `export type Section = 'recipes' | 'browser' | ...`, `export type Units = 'original' | 'metric' | 'us'`.
- Tauri command names are `snake_case` on the Rust side and invoked by the same snake_case name from TS, e.g. `invoke<Overview>('overview')` in `desktop/src/lib/api.ts`. Argument keys are camelCase in TS and are mapped by Tauri (`{ recipeId, day, kind }` in `addMeal`).

## Code Style

- No `rustfmt.toml`, `.editorconfig`, or clippy config is committed. Existing code is written close to rustfmt's default style but with long lines (up to ~180 columns) and one-line `match` arms and struct literals. Do not reformat existing files wholesale; keep the surrounding style.
- Four-space indentation. Trailing commas on multi-line literals.
- Two-space indentation, single quotes, semicolons in `.ts` and `.svelte` script blocks. Some older files (`desktop/src/lib/timers.svelte.ts`) use semicolons; keep the file's existing choice.
- Compact one-line declarations are common in component `<style>` blocks, e.g. `dialog.wide { width: min(560px, calc(100vw - 32px)); }` in `desktop/src/lib/Dialog.svelte`.
- No Prettier or ESLint config is present. `desktop/` relies on `npm run check` (`svelte-check` plus `tsc -p tsconfig.node.json`, see `desktop/package.json`) for static checks.
- `desktop/tsconfig.app.json` extends `@tsconfig/svelte` and sets `checkJs: true` and `allowJs: true`. Type errors are the primary style gate; keep new code type-clean rather than adding `any`.

## Import Organization

## Module Layout (Rust)

- Logic modules expose `pub fn` at the top and keep private helpers below. The module doc comment is a `//!` block at the top of the file describing the module's job in one or two sentences, e.g. `app/src/model.rs`: "Library data: recipes, categories, pantry, grocery lists, meals, menus and settings."
- Every public item that is not self-explanatory gets a `///` doc comment, often citing the behaviour it mirrors from the classic app (`/// World cuisines offered as sub-categories of "Cuisines".`).
- Short comments explain *why*, and sometimes cite a changelog or mechanic id: `// fit: longer side to the limit, never enlarged (0x060005f3)` in `app/src/storage.rs` tests.
- Known shortcuts use a tagged comment: `// shortcut: main.rs declares these modules again for the classic egui app; drop that copy when it is retired.` in `app/src/lib.rs`. Follow this form for new shortcuts.

## Error Handling

- Fallible functions return `Result<T, String>`. Convert library errors with `.map_err(|e| e.to_string())?` (ubiquitous in `app/src/storage.rs`).
- User-facing messages are written in full sentences and are shown directly in the UI: `"Can't open the backup: {}"`, `"This file isn't a Recipe Box backup."` (`app/src/storage.rs`).
- Use `format!` with context when the path matters: `format!("Can't open {}: {}", path.display(), e)`.
- Atomic file writes go through `write_atomic` in `app/src/storage.rs` (write to temp, then rename). Use it for any new file that holds user data.
- Every `#[tauri::command]` returns `Result<T, String>` so the frontend `invoke` rejects with a readable message.
- State mutations go through the `mutate` / `mutate_keeping_undo` helpers in `desktop/src-tauri/src/lib.rs`. These check `instance::is_running()` (classic app open) and reload the library from disk before applying the change. Do not lock `Shared` and write the store directly in a new command.
- Shared state is `Mutex<AppState>` (`pub(crate) type Shared = Mutex<AppState>;`). Locks are taken with `.lock().unwrap()`, which is the existing convention; a poisoned lock is treated as fatal.
- Known "not found" case uses the `GONE` constant rather than a new message.
- Non-test code uses `unwrap()` in a few places (about 37 occurrences in `desktop/src-tauri/src/`, mostly on mutex locks), and some parse/regex setup (`Selector::parse("li").unwrap()` in `app/src/importer.rs`). Treat these as acceptable only for infallible setup or lock acquisition. For anything reading user input, files or network data, return `Result<_, String>` and use `?`.
- Every `await api.*` call in a handler is wrapped in `try { ... } catch (e) { fail(String(e)); }` (see `refresh()` in `desktop/src/App.svelte`). `fail` surfaces the message to the user.
- Use `.catch(() => null)` only for optional lookups where a missing value is a normal outcome, e.g. `open = await api.recipe(id, 1, 'original').catch(() => null);` in `desktop/src/App.svelte`.
- `localStorage` access is wrapped in `try`/`catch` because private mode can throw: `remembered` and `remember` in `desktop/src/App.svelte`.
- Empty catch blocks are allowed only with a comment saying why: `catch { /* private mode */ }`.

## Logging

## Comments

- Explain non-obvious behaviour and the reason for it: `// They count against the clock (an end time), so they stay right when the window is hidden or the computer is busy.` (`desktop/src/lib/timers.svelte.ts`).
- Mark race-sensitive or ordering-sensitive logic: `const mine = ++seq; // a slower older answer never replaces a newer one` (`desktop/src/App.svelte`).
- Mark shortcuts with `shortcut:` as shown above.
- Svelte markup accessibility intent is documented in comments above the component: `// A sheet over the window: the browser's own modal <dialog>, so focus stays inside, Esc closes it...` (`desktop/src/lib/Dialog.svelte`).

## Function Design

- Rust: pass `&Library`, `&mut Library`, or `&mut Store` explicitly rather than reaching for globals. Pass `&Path` for file locations.
- Tauri commands take `state: tauri::State<Shared>` first, then IDs as `u64` and data as serde-deserialized structs.
- Rust: `Result<T, String>` for fallible work; plain values for pure queries; `Option<T>` for "may not exist" (`find_times`, `split_quick_add`).
- TypeScript: `Promise<T>` from `invoke<T>(...)` wrappers. Wrappers are one-liners in `desktop/src/lib/api.ts` (`export const setRating = (id: number, rating: number) => invoke<void>('set_rating', { id, rating });`). Add new commands the same way.

## Svelte 5 Component Conventions

- Use runes: `$props()` for props, `$state()` for local mutable state, `$derived()` for computed values, `$effect()` for side effects. Example in `desktop/src/lib/Stars.svelte`: `let { rating, size = 14, onrate }: { ... } = $props();` and `const shown = $derived(hover || rating);`.
- Type props inline in the destructuring annotation. Optional callbacks use `onsomething?:` (`onrate`, `onclose`) and are called with `?.()`.
- Events use attribute syntax: `onclick`, `onpointerenter`, `oncancel`. Do not use the Svelte 4 `on:click` form; the codebase has none.
- Children and slots: `Snippet` type with `{@render children()}` (`desktop/src/lib/Dialog.svelte`).
- Accessibility: interactive custom controls carry ARIA roles and labels (`role="radiogroup"`, `aria-checked`, `aria-label="{n} star{n > 1 ? 's' : ''}"` in `desktop/src/lib/Stars.svelte`). Icon-only buttons include a visually hidden label (`<span class="sr">New recipe</span>` in `desktop/src/App.svelte`). Keep this pattern for new controls.
- Modals use the native `<dialog>` element with `showModal()` in an `$effect` (`desktop/src/lib/Dialog.svelte`). Do not build a custom focus trap.
- Styles are component-scoped `<style>` blocks. Shared look is through CSS custom properties defined in `desktop/src/app.css` (`var(--card)`, `var(--ink)`, `var(--rule)`, `var(--ease-out)`, `var(--font-display)`). Use the variables; do not hard-code colours.
- Global child styling uses `:global(...)` scoped to a parent, as in `.sheet :global(.btn)` in `desktop/src/lib/Dialog.svelte`.

## Module Design

## Adding New Code

- New recipe-level logic: a function in the right `app/src/*.rs` module, returning `Result<_, String>`, with a `#[cfg(test)] mod tests` block at the bottom (see Testing).
- New Tauri command: add to the feature module under `desktop/src-tauri/src/`, register it in the `invoke_handler` in `desktop/src-tauri/src/lib.rs`, add a typed wrapper to `desktop/src/lib/api.ts`, and call it from a Svelte component.
- New UI component: one `PascalCase.svelte` file in `desktop/src/lib/` using runes and the shared CSS variables.
- New self-test for a release check: add to `app/src/selftest.rs` (see Testing).

<!-- GSD:conventions-end -->

<!-- GSD:architecture-start source:ARCHITECTURE.md -->

## Architecture

## System Overview

```text

```

## Pattern Overview

- Single source of truth for rules: parsing, unit math, import rules, grocery aggregation,
- The whole library is one JSON document (`Library` in `app/src/model.rs`), loaded into memory
- Feature flag `egui` (`app/Cargo.toml`) gates the window code. With it off, the crate compiles
- One running window per user, enforced by a localhost socket handshake
- Cross-window coexistence is by lock-out, not by merge: while the classic window is running,

## Layers

- Purpose: data types and calendar/unit helpers for recipes, pantry, grocery lists, meals,
- Location: `app/src/model.rs`
- Contains: `Library`, `Recipe`, `PantryItem`, `GroceryList`, `Meal`, `Menu`, `Settings`,
- Depends on: `serde`, `serde_json`
- Used by: every other module in the crate, both shells.
- Purpose: business rules without UI or I/O.
- Location: `app/src/ingredients.rs` (amount/unit parsing, scaling, fraction display,
- Depends on: `model`
- Used by: `importer`, the egui UI, and the Tauri command layer.
- Purpose: turn a web address, pasted text, or inbox file into a `Recipe` draft.
- Location: `app/src/importer.rs` (fetch via `ureq`, JSON-LD and HTML extraction via `scraper`,
- Depends on: `model`, `rules`, `ingredients`, `nutrition`
- Used by: `main.rs --import`, the Browser and Review screens in both shells.
- Purpose: load, save, snapshot, backup/restore, folder sync, photo files.
- Location: `app/src/storage.rs`
- Contains: `Store` (atomic save via temp file + rename, `.bak` fallback, history snapshots,
- Depends on: `model`
- Used by: both shells. `Store` has a `read_only` flag used by the Tauri build when the classic
- Purpose: native Windows window, all screens, dialogs, autosave.
- Location: `app/src/ui/` (`mod.rs` is the root `App`; `recipes.rs`, `review.rs`, `groceries.rs`,
- Depends on: all domain modules, `eframe`, `rfd`
- Used by: `app/src/main.rs` only.
- Purpose: the Tauri window's screens and client state.
- Location: `desktop/src/` (`App.svelte` is the root, routes by a `section` state variable and
- Depends on: `desktop/src/lib/api.ts` only, for every backend call. Plus `@tauri-apps/api`.
- Used by: `desktop/index.html` through `desktop/src/main.ts`.
- Purpose: expose domain operations to the web UI as typed commands and shape data for display.
- Location: `desktop/src-tauri/src/lib.rs` (state, view builders, `run()`, command registry),
- Depends on: `recipe_box` crate, `tauri`.
- Used by: the Svelte app through `invoke()`.

## Data Flow

### Primary Request Path (Tauri: edit and save a recipe)

### Primary Request Path (egui: import a recipe)

### Second-instance and external-launch flow

- Egui: state lives in `ui::App` fields (`app/src/ui/mod.rs`), with autosave on change.
- Tauri: a single `Mutex<AppState>` (`desktop/src-tauri/src/lib.rs`, `AppState` holds `lib`,
- Svelte: `$state` runes in `desktop/src/App.svelte`. Only per-viewer preferences
- Timers in the web UI: `desktop/src/lib/timers.svelte.ts`, shown by `TimerTray.svelte`.

## Key Abstractions

- Purpose: the whole persisted document.
- Definition: `app/src/model.rs` (around line 466).
- Pattern: plain serde struct; `next_id` for ids; `tombstones` so deletions survive sync;
- Purpose: all disk I/O for the library.
- Definition: `app/src/storage.rs` (line 67).
- Pattern: owns the directory, a `read_only` switch, and snapshot timing.
- Purpose: per-domain HTML selectors for recipe sites, each with a fixture for self-test.
- Definition: `app/src/rules.rs`; applied in `app/src/importer.rs` (`apply_rule_html`).
- Pattern: built-in rules, overridable by domain from a rules update file
- Purpose: the one mutable state object shared by commands.
- Definition: `desktop/src-tauri/src/lib.rs` (`pub(crate) type Shared = Mutex<AppState>`).
- Pattern: every command takes `tauri::State<Shared>`; writes go through `mutate`.
- Purpose: keep the Rust and TypeScript shapes in step.
- Definition: Rust `#[derive(Serialize)]` structs in `desktop/src-tauri/src/*.rs`; TypeScript
- Pattern: hand-maintained mirror, no codegen.
- Purpose: recipe pictures stored as files next to the library.
- Definition: `app/src/storage.rs` (`photos_dir`, `save_photo_bytes`, `write_photo`).
- Pattern: Tauri serves them through the custom `photo://` URI scheme, restricted to safe file

## Entry Points

- Location: `app/src/main.rs` (`fn main`)
- Triggers: launching `recipe_box.exe`, `--import`, `--self-test`, `--screenshot`,
- Responsibilities: arg parsing, single-instance handoff, window rect, starts `eframe`.
- Location: `desktop/src-tauri/src/main.rs` calls `recipe_box_desktop::run()` defined in
- Triggers: `npm run tauri dev` or the built installer; `--import`, `--data-dir`, "Open with".
- Responsibilities: load state, register the `photo` scheme, register commands, start Tauri.
- Location: `desktop/src/main.ts` (mounts `App.svelte`, calls `mica` command).
- Triggers: loaded by Tauri's webview from `desktop/index.html`.
- `app/src/selftest.rs` runs release checks (`--self-test`); `app/tools/build_foods.py`

## Architectural Constraints

- **Threading:** The egui app runs its UI on the main thread. Instance listening runs on one
- **Global state:** `nutrition::set_my_foods` stores My Foods in module-level state
- **Circular imports:** None between modules within the crate. The `recipe_box` crate is
- **Module declarations are duplicated:** `app/src/lib.rs` and `app/src/main.rs` both declare
- **Desktop depends on the classic crate:** the Tauri app cannot ship without `app/`, and its
- **Storage location is fixed per user:** `storage::data_dir()` uses `%APPDATA%\RecipeBox`

## Anti-Patterns

### Oversized screen modules

### Writing the library without `mutate`

### Duplicating a rule in the web layer

## Error Handling

- Load failures fall back to the `.json.bak` copy (`Store::load` in `app/src/storage.rs`).
- Non-fatal sync or backup problems are reported in `SyncReport`; sync retries back off as
- Data that is unknown or missing is defaulted, not rejected (`Library` uses serde defaults

## Cross-Cutting Concerns

<!-- GSD:architecture-end -->

<!-- GSD:skills-start source:skills/ -->

## Project Skills

No project skills found. Add skills to any of: `.claude/skills/`, `.agents/skills/`, `.cursor/skills/`, `.github/skills/`, or `.codex/skills/` with a `SKILL.md` index file.
<!-- GSD:skills-end -->

<!-- GSD:workflow-start source:GSD defaults -->

## GSD Workflow Enforcement

Before using Edit, Write, or other file-changing tools, start work through a GSD command so planning artifacts and execution context stay in sync.

Use these entry points:
- `/gsd-fast` for a trivial task inline, with no subagents and no PLAN.md
- `/gsd-quick` for small fixes, doc updates, and ad-hoc tasks
- `/gsd-debug` for investigation and bug fixing
- `/gsd-execute-phase` for planned phase work

Do not make direct repo edits outside a GSD workflow unless the user explicitly asks to bypass it.
<!-- GSD:workflow-end -->

<!-- GSD:profile-start -->

## Developer Profile

> Profile not yet configured. Run `/gsd-profile-user` to generate your developer profile.
> This section is managed by `generate-claude-profile` -- do not edit manually.
<!-- GSD:profile-end -->
