# Technology Stack

**Analysis Date:** 2026-11-13

## Languages

**Primary:**
- Rust (edition 2021) - All recipe logic, storage, importer, nutrition, and the classic egui window in `app/src/`. The Tauri shell in `desktop/src-tauri/src/` is also Rust.
- TypeScript - Svelte front end and API client in `desktop/src/lib/api.ts`, `desktop/src/main.ts`, and `desktop/src/lib/timers.svelte.ts`.
- Svelte 5 components - Desktop UI screens in `desktop/src/App.svelte` and `desktop/src/lib/*.svelte`.

**Secondary:**
- Python - Offline data build script `app/tools/build_foods.py` (builds `app/data/foods.tsv` from USDA and Health Canada CSVs; not part of the runtime).
- PowerShell - Embedded scripts run at runtime for Windows OCR (`app/src/labels.rs`) and the desktop shortcut (`app/src/shortcut.rs`).
- CSS - Plain stylesheet in `desktop/src/app.css`.

## Runtime

**Environment:**
- Native Windows desktop executable (primary target; `app/src/shortcut.rs`, `app/src/ingredients.rs` and `app/src/labels.rs` use Windows APIs). Code also has `macos`/`xdg-open` branches in `app/src/cooking.rs`.
- Tauri 2 webview runtime for the `desktop/` app (WebView2 on Windows).
- Standalone egui/eframe window for the classic app (`app/src/main.rs`).

**Package Managers:**
- Cargo - Two crates, with lockfiles present: `app/Cargo.lock` and `desktop/src-tauri/Cargo.lock`.
- npm - `desktop/package.json`, lockfile `desktop/package-lock.json` present.
- Lockfile: present for both Cargo crates and the npm project.
- No package manifest at the repository root.

## Frameworks

**Core:**
- eframe 0.31 (egui) - Classic desktop UI, `app/Cargo.toml` (optional `egui` feature, on by default).
- Tauri 2.12.5 (`tauri`) - Desktop shell for the web UI, `desktop/src-tauri/Cargo.toml`. Config in `desktop/src-tauri/tauri.conf.json`.
- Svelte ^5.57.3 - Component framework for the web UI, `desktop/package.json`.
- `@tauri-apps/api` ^2.12.4 - Frontend bridge to Rust commands (`invoke`, `convertFileSrc`), used in `desktop/src/lib/api.ts`.

**Testing:**
- Built-in Rust test harness (`#[cfg(test)]` modules, e.g. in `app/src/inbox.rs`, `app/src/labels.rs`, `desktop/src-tauri/src/importing.rs`, `desktop/src-tauri/src/lib.rs`).
- In-app self-test module `app/src/selftest.rs` (runs checks from the Settings window; used as a runtime check, not a test runner).
- No JS unit-test framework (no Vitest/Jest config present). Type checking only via `svelte-check` and `tsc`.

**Build/Dev:**
- Vite ^8.3.6 - Dev server (fixed port 5173, `strictPort`) and bundler, config `desktop/vite.config.ts`.
- `@sveltejs/vite-plugin-svelte` ^7.3.1 - Svelte compilation, `desktop/vite.config.ts`.
- `svelte.config.js` in `desktop/` is empty (`export default {}`).
- TypeScript ~6.0.3 - Type checking, configs `desktop/tsconfig.json`, `desktop/tsconfig.app.json`, `desktop/tsconfig.node.json`.
- `svelte-check` ^4.7.7 - Used by the `check` script.
- `@tauri-apps/cli` ^2.12.4 - `tauri` script; build hooks are `npm run dev` and `npm run build` (`desktop/src-tauri/tauri.conf.json`).
- `tauri-build` 2.7.4 - Build script, `desktop/src-tauri/build.rs`.

## Key Dependencies

**Critical (Rust, `app/Cargo.toml`):**
- `scraper` 0.29 - HTML parsing for recipe pages (JSON-LD and microdata import).
- `ureq` 2 (features `native-tls`, `gzip`; default features off) - Blocking HTTP client for recipe pages, pictures, and Open Food Facts lookups.
- `native-tls` 0.2 - TLS backend for `ureq` (Windows SChannel by default).
- `image` 0.25 (`png`, `jpeg`, `webp`, `gif`, `bmp`, `ico`) - Photo decoding, resizing, and icon writing.
- `serde` 1 (`derive`) and `serde_json` 1 - Library file format, backups, Claude inbox JSON, and tracker exports.
- `base64` 0.22 - Photo encoding in backups.
- `rfd` 0.15 (optional, `egui` feature) - Native file dialogs.
- `eframe` 0.31 (optional, `egui` feature) - Classic window.

**Critical (Rust, `desktop/src-tauri/Cargo.toml`):**
- `recipe_box` (path dependency `../../app`, `default-features = false`) - Reuses all logic from the classic crate without egui.
- `tauri` 2.12.5 - App shell and IPC.
- `tauri-plugin-single-instance` 2 - One window per user; second launches forward their arguments (`desktop/src-tauri/src/lib.rs`).
- `window-vibrancy` 0.8 (Windows only) - Mica backdrop, `mica` command in `desktop/src-tauri/src/lib.rs`.
- `serde` 1.0 (`derive`) - Command payloads.

**Infrastructure (Frontend, `desktop/package.json`):**
- `@tauri-apps/api` ^2.12.4 - Runtime bridge.
- `@types/node` ^24.19.2 - Type definitions for config files.
- `@tsconfig/svelte` ^5.0.8 - Base TypeScript config.

**Fonts:**
- Bundled OFL-licensed font in `app/data/fonts/` (license `app/data/fonts/OFL.txt`) and `desktop/src/assets/fonts/` (license `desktop/src/assets/fonts/OFL.txt`).

**Data:**
- `app/data/foods.tsv` - Bundled food nutrition table (built offline from USDA FoodData Central and Health Canada CNF by `app/tools/build_foods.py`). Compiled into the binary with `include_str!` (`app/src/nutrition.rs` line 84), so no file is read at runtime.
- Unit and store-section data used by the parser is embedded in the Rust crate (see `app/src/ingredients.rs`); the `app/data/` folder itself holds only the food table and fonts.

## Configuration

**Environment:**
- No required environment variables are read for configuration. Environment variables read at runtime, all for locating folders or user identity:
  - `APPDATA`, `XDG_DATA_HOME`, `HOME` - Library data folder (`app/src/storage.rs` `data_dir()`, resolves to `<APPDATA>/RecipeBox`).
  - `USERPROFILE`, `HOME` - Documents folder (`app/src/storage.rs` `documents_dir()`).
  - `USERNAME`, `USER` - Per-user instance file name (`app/src/instance.rs`).
  - `OneDrive`, `OneDriveConsumer` - Suggested sync folder detection (`desktop/src-tauri/src/settings.rs`).
- `.env` files: none detected in the repository.

**Persisted state (not config files):**
- `library.json` plus `history/` snapshots in the data folder (`app/src/storage.rs`).
- Photos folder under the data folder (`app/src/storage.rs` `photos_dir()`).
- Backups in `Documents/Recipe Box Backups` (`app/src/storage.rs` `backups_dir()`).
- Tracker exports in `Documents/Recipe Box Tracker Exports/<service>` (`app/src/health.rs`).
- Claude inbox folder with a README (`app/src/inbox.rs`).

**Build:**
- `app/Cargo.toml` - Crate `recipe_box`; `[features] default = ["egui"]`; dev profile `opt-level = 1`, dependencies `opt-level = 2`.
- `desktop/src-tauri/Cargo.toml` - Crate `recipe-box-desktop`, `crate-type = ["staticlib", "cdylib", "rlib"]`.
- `desktop/src-tauri/tauri.conf.json` - Window (1180x780, min 720x520, transparent), bundle targets `all`, icons in `desktop/src-tauri/icons/`, and CSP.
- `desktop/src-tauri/capabilities/default.json` - Tauri permissions for window `main`: `core:default` only.
- `desktop/src-tauri/gen/schemas/` - Generated Tauri schemas (generated; do not hand-edit).

## Platform Requirements

**Development:**
- Rust toolchain (stable; no `rust-version` pinned).
- Node.js with npm (no version pin file such as `.nvmrc` detected).
- Windows 10/11 for full functionality (OCR and shortcut features call PowerShell; the Tauri build targets Windows, macOS, Linux via `bundle.targets = "all"`).
- Tauri 2 prerequisites (WebView2 on Windows).

**Production:**
- Installed Windows desktop app. Built via `tauri build` for the web UI; classic app built via `cargo build` in `app/`.
- Data stays on the local machine in `%APPDATA%\RecipeBox`. No server or hosted backend.
- Optional sync through a user-chosen folder (OneDrive, Dropbox, or any folder), see `INTEGRATIONS.md`.
- Built frontend output in `desktop/dist/` (generated by `vite build`; git-ignored in `desktop/.gitignore`).

---

*Stack analysis: 2026-11-13*
