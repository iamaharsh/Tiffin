<!-- refreshed: 2026-11-13 -->
# Architecture

**Analysis Date:** 2026-11-13

## System Overview

```text
┌──────────────────────────────────────────────────────────────────────────┐
│                     Presentation (two front ends)                         │
├──────────────────────────────────┬───────────────────────────────────────┤
│  Classic egui window             │  Tauri window (web UI)                 │
│  `app/src/main.rs`               │  `desktop/src/main.ts`                 │
│  `app/src/ui/*.rs`               │  `desktop/src/App.svelte`              │
│  (feature "egui", default)       │  `desktop/src/lib/*.svelte`            │
└───────────────┬──────────────────┴──────────────────┬────────────────────┘
                │ direct calls                         │ invoke() IPC
                │                                      ▼
                │                  ┌──────────────────────────────────────┐
                │                  │  Tauri command layer                  │
                │                  │  `desktop/src-tauri/src/lib.rs`       │
                │                  │  + `grocery.rs` `pantry.rs` `meals.rs`│
                │                  │    `menus.rs` `importing.rs`          │
                │                  │    `settings.rs`                      │
                │                  │  Typed client: `desktop/src/lib/api.ts`│
                │                  └──────────────────┬───────────────────┘
                │                                      │ depends on crate
                ▼                                      ▼
┌──────────────────────────────────────────────────────────────────────────┐
│              Domain / logic crate `recipe_box`  (`app/src/lib.rs`)        │
│  model · ingredients · nutrition · importer · rules · groceries · cooking │
│  labels · health · inbox · instance · selftest · shortcut                 │
└───────────────────────────────┬──────────────────────────────────────────┘
                                 │ load / save / snapshot / backup / sync
                                 ▼
┌──────────────────────────────────────────────────────────────────────────┐
│  Storage: `app/src/storage.rs`  →  %APPDATA%\RecipeBox\ (library.json,   │
│  history\snapshot-*.json, photos\, instance-<user>.txt)                  │
│  Backups: ~\Documents\Recipe Box Backups   Sync: user-chosen folder       │
└──────────────────────────────────────────────────────────────────────────┘
```

The whole product is one Rust crate (`recipe_box`, `app/`) that owns all data rules. Two
shells sit on top of it: the original egui window and the Tauri + Svelte window. Both read and
write the same library file.

## Pattern Overview

**Overall:** Shared domain crate with two presentation shells (egui immediate-mode GUI and a
Tauri web view). The Tauri shell is a thin command layer; the egui shell holds its own
application state and calls the domain functions directly.

**Key Characteristics:**
- Single source of truth for rules: parsing, unit math, import rules, grocery aggregation,
  nutrition and sync merging all live in `app/src/` and are reused by `desktop/src-tauri/`
  through the path dependency `recipe_box = { path = "../../app", default-features = false }`
  (`desktop/src-tauri/Cargo.toml`).
- The whole library is one JSON document (`Library` in `app/src/model.rs`), loaded into memory
  and written back atomically. There is no database.
- Feature flag `egui` (`app/Cargo.toml`) gates the window code. With it off, the crate compiles
  without eframe/rfd, which is how the Tauri app consumes it.
- One running window per user, enforced by a localhost socket handshake
  (`app/src/instance.rs`) and, in the Tauri build, by `tauri_plugin_single_instance`.
- Cross-window coexistence is by lock-out, not by merge: while the classic window is running,
  the Tauri app is read-only (`instance::is_running()` checks in `desktop/src-tauri/src/lib.rs`).

## Layers

**Domain model:**
- Purpose: data types and calendar/unit helpers for recipes, pantry, grocery lists, meals,
  menus, settings.
- Location: `app/src/model.rs`
- Contains: `Library`, `Recipe`, `PantryItem`, `GroceryList`, `Meal`, `Menu`, `Settings`,
  `Nutrition`, `LIBRARY_FORMAT`, date helpers (`today`, `parse_date`, `fmt_date`),
  cuisine hints (`guess_cuisine`), label colour assignment (`assign_label_colors`).
- Depends on: `serde`, `serde_json`
- Used by: every other module in the crate, both shells.

**Domain rules (pure logic):**
- Purpose: business rules without UI or I/O.
- Location: `app/src/ingredients.rs` (amount/unit parsing, scaling, fraction display,
  step time detection), `app/src/nutrition.rs` (nutrition math, "My Foods" lookup),
  `app/src/groceries.rs` (aisle ranking, quick-add splitting, pantry subtraction),
  `app/src/cooking.rs` (cook-mode steps and timers), `app/src/labels.rs` (category colours),
  `app/src/health.rs` (health tracker export), `app/src/rules.rs` (per-site import rules with
  fixtures).
- Depends on: `model`
- Used by: `importer`, the egui UI, and the Tauri command layer.

**Import pipeline:**
- Purpose: turn a web address, pasted text, or inbox file into a `Recipe` draft.
- Location: `app/src/importer.rs` (fetch via `ureq`, JSON-LD and HTML extraction via `scraper`,
  duplicate detection, merge, tidy), `app/src/inbox.rs` (file-based inbox for Claude and other
  apps, `send_to_inbox`, `take_items`).
- Depends on: `model`, `rules`, `ingredients`, `nutrition`
- Used by: `main.rs --import`, the Browser and Review screens in both shells.

**Persistence and sync:**
- Purpose: load, save, snapshot, backup/restore, folder sync, photo files.
- Location: `app/src/storage.rs`
- Contains: `Store` (atomic save via temp file + rename, `.bak` fallback, history snapshots,
  pruning), `backup_with_photos`, `read_backup`, `merge_libraries`, `sync_folder`,
  `sync_photos`.
- Depends on: `model`
- Used by: both shells. `Store` has a `read_only` flag used by the Tauri build when the classic
  window is open.

**Presentation (egui):**
- Purpose: native Windows window, all screens, dialogs, autosave.
- Location: `app/src/ui/` (`mod.rs` is the root `App`; `recipes.rs`, `review.rs`, `groceries.rs`,
  `pantry.rs`, `meals.rs`, `myfoods.rs`, `settings.rs`, `photos.rs`, `widgets.rs`)
- Depends on: all domain modules, `eframe`, `rfd`
- Used by: `app/src/main.rs` only.

**Presentation (web):**
- Purpose: the Tauri window's screens and client state.
- Location: `desktop/src/` (`App.svelte` is the root, routes by a `section` state variable and
  a `view` string; screens in `desktop/src/lib/`)
- Depends on: `desktop/src/lib/api.ts` only, for every backend call. Plus `@tauri-apps/api`.
- Used by: `desktop/index.html` through `desktop/src/main.ts`.

**Command layer (Tauri):**
- Purpose: expose domain operations to the web UI as typed commands and shape data for display.
- Location: `desktop/src-tauri/src/lib.rs` (state, view builders, `run()`, command registry),
  plus feature modules `grocery.rs`, `pantry.rs`, `meals.rs`, `menus.rs`, `importing.rs`,
  `settings.rs`.
- Depends on: `recipe_box` crate, `tauri`.
- Used by: the Svelte app through `invoke()`.

## Data Flow

### Primary Request Path (Tauri: edit and save a recipe)

1. `RecipeEditor.svelte` calls `saveRecipe(id, draft)` (`desktop/src/lib/api.ts`), which
   invokes `save_recipe`.
2. The `save_recipe` command in `desktop/src-tauri/src/lib.rs` (around line 400) takes the
   `Shared` state and calls `change`/`mutate`.
3. `mutate` (`desktop/src-tauri/src/lib.rs`, line ~322) refuses if `instance::is_running()`,
   then locks the `Mutex<AppState>`, re-reads `library.json` from disk (`Store::load`) so
   edits from another instance are not lost, runs the closure, clears the grocery/pantry Undo
   buffer, and calls `Store::save`.
4. `Store::save` (`app/src/storage.rs`) writes `library.json` atomically, and takes a history
   snapshot if more than `SNAPSHOT_MIN_GAP` (600 s) has passed since the last one.
5. The command returns; the Svelte app refreshes `overview` and `list` through `api.ts`.

### Primary Request Path (egui: import a recipe)

1. `app/src/main.rs` parses args; `--import` goes straight to `inbox::send_to_inbox` and exits.
2. Otherwise `ui::App::new` (`app/src/ui/mod.rs`) starts; the Browser screen calls
   `importer::import_html` or `importer::import_text` (`app/src/importer.rs`).
3. The result becomes a `Review` (`app/src/ui/mod.rs`, struct near line 80), shown on the
   review page (`app/src/ui/review.rs`).
4. On save, `Store::save` writes the library, as above.

### Second-instance and external-launch flow

1. First launch: `instance::listen()` binds `127.0.0.1:0`, writes port and token to
   `%APPDATA%\RecipeBox\instance-<user>.txt` (`app/src/instance.rs`).
2. Second launch with arguments: `instance::signal_running` sends them over the socket and
   exits. The running window receives them through an `mpsc` channel (`ui::Options.instance_rx`).
3. Tauri build: `send_opened` in `desktop/src-tauri/src/lib.rs` queues recipe files or links
   into the inbox, and `tauri_plugin_single_instance` brings the window forward.

**State Management:**
- Egui: state lives in `ui::App` fields (`app/src/ui/mod.rs`), with autosave on change.
- Tauri: a single `Mutex<AppState>` (`desktop/src-tauri/src/lib.rs`, `AppState` holds `lib`,
  `store`, and a one-step `undo` buffer for grocery and pantry removals), registered with
  `.manage()`.
- Svelte: `$state` runes in `desktop/src/App.svelte`. Only per-viewer preferences
  (sort, grid or list mode) go to `localStorage`. The library never does.
- Timers in the web UI: `desktop/src/lib/timers.svelte.ts`, shown by `TimerTray.svelte`.

## Key Abstractions

**`Library`:**
- Purpose: the whole persisted document.
- Definition: `app/src/model.rs` (around line 466).
- Pattern: plain serde struct; `next_id` for ids; `tombstones` so deletions survive sync;
  `format` and `app_version` for migration. `Store::load` bumps `app_version` after taking a
  snapshot.

**`Store`:**
- Purpose: all disk I/O for the library.
- Definition: `app/src/storage.rs` (line 67).
- Pattern: owns the directory, a `read_only` switch, and snapshot timing.

**Site import rules (`SiteRule`):**
- Purpose: per-domain HTML selectors for recipe sites, each with a fixture for self-test.
- Definition: `app/src/rules.rs`; applied in `app/src/importer.rs` (`apply_rule_html`).
- Pattern: built-in rules, overridable by domain from a rules update file
  (`Library.rule_overrides`).

**`Shared` / `AppState` (Tauri):**
- Purpose: the one mutable state object shared by commands.
- Definition: `desktop/src-tauri/src/lib.rs` (`pub(crate) type Shared = Mutex<AppState>`).
- Pattern: every command takes `tauri::State<Shared>`; writes go through `mutate`.

**Typed IPC contract:**
- Purpose: keep the Rust and TypeScript shapes in step.
- Definition: Rust `#[derive(Serialize)]` structs in `desktop/src-tauri/src/*.rs`; TypeScript
  mirror types in `desktop/src/lib/api.ts` (`Card`, `Detail`, `Draft`, `Review`, `Groceries`,
  and so on).
- Pattern: hand-maintained mirror, no codegen.

**Photos:**
- Purpose: recipe pictures stored as files next to the library.
- Definition: `app/src/storage.rs` (`photos_dir`, `save_photo_bytes`, `write_photo`).
- Pattern: Tauri serves them through the custom `photo://` URI scheme, restricted to safe file
  names (`safe_photo_name` in `desktop/src-tauri/src/lib.rs`).

## Entry Points

**Classic app:**
- Location: `app/src/main.rs` (`fn main`)
- Triggers: launching `recipe_box.exe`, `--import`, `--self-test`, `--screenshot`,
  `--create-shortcut`.
- Responsibilities: arg parsing, single-instance handoff, window rect, starts `eframe`.

**Tauri app:**
- Location: `desktop/src-tauri/src/main.rs` calls `recipe_box_desktop::run()` defined in
  `desktop/src-tauri/src/lib.rs`.
- Triggers: `npm run tauri dev` or the built installer; `--import`, `--data-dir`, "Open with".
- Responsibilities: load state, register the `photo` scheme, register commands, start Tauri.

**Web front end:**
- Location: `desktop/src/main.ts` (mounts `App.svelte`, calls `mica` command).
- Triggers: loaded by Tauri's webview from `desktop/index.html`.

**Self-test and tooling:**
- `app/src/selftest.rs` runs release checks (`--self-test`); `app/tools/build_foods.py`
  builds `app/data/foods.tsv`.

## Architectural Constraints

- **Threading:** The egui app runs its UI on the main thread. Instance listening runs on one
  background thread (`app/src/instance.rs`) and sends through a channel. Tauri commands run on
  Tauri's runtime; state access is serialized by the `Mutex`. Photo upload is an `async`
  command (`add_photo`).
- **Global state:** `nutrition::set_my_foods` stores My Foods in module-level state
  (`app/src/nutrition.rs`). `ingredients::init_decimal_separator` sets a process-wide decimal
  separator (`app/src/ingredients.rs`), called from both `main` functions.
- **Circular imports:** None between modules within the crate. The `recipe_box` crate is
  compiled once per shell.
- **Module declarations are duplicated:** `app/src/lib.rs` and `app/src/main.rs` both declare
  the same domain modules. The `lib.rs` comment marks this as a shortcut to remove when the
  egui copy is retired.
- **Desktop depends on the classic crate:** the Tauri app cannot ship without `app/`, and its
  Cargo build compiles the domain code from there.
- **Storage location is fixed per user:** `storage::data_dir()` uses `%APPDATA%\RecipeBox`
  unless `--data-dir` overrides it. The two apps share this folder.

## Anti-Patterns

### Oversized screen modules

**What happens:** `app/src/ui/recipes.rs` (about 1,700 lines), `app/src/ui/mod.rs` (about
1,500 lines), and `desktop/src-tauri/src/lib.rs` (about 750 lines) each hold many unrelated
responsibilities. `desktop/src/App.svelte` (about 670 lines) owns routing, toasts, dialogs and
autosave in one component.
**Why it's wrong here:** New screens are added to the same file, and the two shells drift.
**Do this instead:** Put new domain behaviour in an `app/src/` module first. Put a new Tauri
command in the matching `desktop/src-tauri/src/<feature>.rs` file, not in `lib.rs`. Put a new
web screen in `desktop/src/lib/<Name>Page.svelte` and wire it through `api.ts`.

### Writing the library without `mutate`

**What happens:** A new Tauri command that calls `state.lock()` and `store.save()` directly
skips the reload from disk and the `instance::is_running()` check.
**Why it's wrong here:** It can overwrite changes made in the classic window, and it writes
while the other app is open.
**Do this instead:** Use `mutate` or `mutate_keeping_undo` (`desktop/src-tauri/src/lib.rs`).

### Duplicating a rule in the web layer

**What happens:** Logic such as amount formatting or grocery aggregation written in
TypeScript.
**Why it's wrong here:** Both shells must give the same results from the same library.
**Do this instead:** Add the rule to `app/src/` and expose it through a command. The web UI
only formats what Rust returns (for example `Card.total_time` is a string made in Rust).

## Error Handling

**Strategy:** Result-based. Domain functions return `Result<T, String>`. Tauri commands return
`Result<T, String>` to the front end, with a few messages as constants (`GONE`, `CLASSIC_OPEN`
in `desktop/src-tauri/src/lib.rs`). Errors are shown as toasts in `App.svelte` (`fail()`).

**Patterns:**
- Load failures fall back to the `.json.bak` copy (`Store::load` in `app/src/storage.rs`).
- Non-fatal sync or backup problems are reported in `SyncReport`; sync retries back off as
  `5 × (n+1)²` s capped at 600 s (`storage::sync_retry_delay`).
- Data that is unknown or missing is defaulted, not rejected (`Library` uses serde defaults
  for newer fields).

## Cross-Cutting Concerns

**Logging:** `eprintln!` and `println!` only. No logging crate is in use.

**Validation:** Recipe fields are normalized by `tidy_recipe` (`app/src/importer.rs`) and by
the Tauri `tidy` command. Photo names are checked by `safe_photo_name`. Site HTML is parsed
with `scraper`.

**Authentication:** Not applicable. Local, single-user application. The localhost instance
socket uses a random token written in the user's own data folder.

**Persistence safety:** Atomic writes, a `.bak` copy, history snapshots pruned to
`snapshots_to_keep` (minimum 5), and a one-file backup format (`BACKUP_EXT = "recipebox"`).

---

*Architecture analysis: 2026-11-13*
