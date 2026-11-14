# Coding Conventions

**Analysis Date:** 2026-11-13

## Scope of the Codebase

Two front ends share one Rust logic crate:

- `app/` - Rust crate `recipe_box` (lib at `app/src/lib.rs`, bin at `app/src/main.rs`). The classic egui desktop app is behind the `egui` feature (`app/Cargo.toml`). Logic modules (`storage.rs`, `importer.rs`, `nutrition.rs`, `groceries.rs`, `model.rs`, ...) are used by both UIs. UI code lives in `app/src/ui/`.
- `desktop/` - Tauri 2 shell (`desktop/src-tauri/`, crate `recipe-box-desktop`, depends on `recipe_box` with `default-features = false`) plus a Svelte 5 + TypeScript web UI (`desktop/src/`).

Conventions below are split by language. Where a rule is only true in one half of the repo, that is stated.

## Naming Patterns

**Rust files and modules:**
- `snake_case.rs` one module per domain noun: `app/src/storage.rs`, `app/src/nutrition.rs`, `app/src/ui/meals.rs`.
- Tauri command modules in `desktop/src-tauri/src/` are named by feature: `grocery.rs`, `meals.rs`, `menus.rs`, `pantry.rs`, `settings.rs`, `importing.rs`.

**Rust functions and variables:**
- `snake_case` for functions, methods, locals (`parse_ingredient`, `write_atomic`, `snapshot_unless_recent` in `app/src/storage.rs`).
- Predicates often use `is_`/`has_`-style or plain nouns: `instance::is_running()`, `Timer::done`.
- Helpers that convert enums to UI strings are named `*_word` or `*_name`: `expiry_word` in `desktop/src-tauri/src/pantry.rs`.

**Rust types:**
- `PascalCase` structs and enums: `Library`, `Recipe`, `PantryItem`, `MealType`, `Expiry` (`app/src/model.rs`).
- Wire types for the web UI are `#[derive(Serialize)]` structs named after the TypeScript type they map to: `Card`, `Detail`, `Overview` in `desktop/src-tauri/src/lib.rs` match `desktop/src/lib/api.ts`.

**Rust constants:**
- `SCREAMING_SNAKE_CASE`: `GONE` and `CLASSIC_OPEN` in `desktop/src-tauri/src/lib.rs`, `PHOTO_JPEG_QUALITY` in `app/src/storage.rs`. Shared user-facing error strings are constants so both UIs show the same text.

**TypeScript and Svelte:**
- Components: `PascalCase.svelte`, one component per file in `desktop/src/lib/` (`Dialog.svelte`, `RecipeDetail.svelte`, `TimerTray.svelte`). Top-level page shell is `desktop/src/App.svelte`.
- Non-component modules: `camelCase.ts` (`api.ts`), except runes-based state modules which use the `.svelte.ts` suffix: `desktop/src/lib/timers.svelte.ts`.
- Functions and variables: `camelCase` (`startTimer`, `formatLeft`, `refresh`, `startEdit`).
- Types: `PascalCase` aliases via `type` (not `interface`): `Card`, `Detail`, `Draft`, `Piece`, `MealType` in `desktop/src/lib/api.ts`.
- Union string literal types for enumerations: `export type Section = 'recipes' | 'browser' | ...`, `export type Units = 'original' | 'metric' | 'us'`.
- Tauri command names are `snake_case` on the Rust side and invoked by the same snake_case name from TS, e.g. `invoke<Overview>('overview')` in `desktop/src/lib/api.ts`. Argument keys are camelCase in TS and are mapped by Tauri (`{ recipeId, day, kind }` in `addMeal`).

## Code Style

**Rust formatting:**
- No `rustfmt.toml`, `.editorconfig`, or clippy config is committed. Existing code is written close to rustfmt's default style but with long lines (up to ~180 columns) and one-line `match` arms and struct literals. Do not reformat existing files wholesale; keep the surrounding style.
- Four-space indentation. Trailing commas on multi-line literals.

**TypeScript/Svelte formatting:**
- Two-space indentation, single quotes, semicolons in `.ts` and `.svelte` script blocks. Some older files (`desktop/src/lib/timers.svelte.ts`) use semicolons; keep the file's existing choice.
- Compact one-line declarations are common in component `<style>` blocks, e.g. `dialog.wide { width: min(560px, calc(100vw - 32px)); }` in `desktop/src/lib/Dialog.svelte`.
- No Prettier or ESLint config is present. `desktop/` relies on `npm run check` (`svelte-check` plus `tsc -p tsconfig.node.json`, see `desktop/package.json`) for static checks.

**TypeScript strictness:**
- `desktop/tsconfig.app.json` extends `@tsconfig/svelte` and sets `checkJs: true` and `allowJs: true`. Type errors are the primary style gate; keep new code type-clean rather than adding `any`.

## Import Organization

**Rust order (observed):**
1. `crate::` internal imports (`use crate::{mutate, Shared};`)
2. External crates (`use serde::{Deserialize, Serialize};`, `use tauri::Manager;`)
3. `std::` imports sometimes interleaved; no strict grouping is enforced.

Imports are often brace-grouped per crate: `use recipe_box::model::{self, GroceryList, Library, MealType, Nutrition, PantryItem, Recipe};`.

**TypeScript/Svelte order (observed):**
1. Framework and library (`import { invoke } from '@tauri-apps/api/core';`, `import type { Snippet } from 'svelte';`)
2. Local components and modules (`import Icon from './Icon.svelte';`, `import * as api from './lib/api'`-style)

**Path aliases:** None configured. Use relative imports (`./lib/api`, `../lib/...`).

**Barrel files:** Not used. `app/src/lib.rs` re-exports modules with `pub mod` only and contains no re-exported items. Import directly from the module path (`recipe_box::storage::Store`).

## Module Layout (Rust)

- Logic modules expose `pub fn` at the top and keep private helpers below. The module doc comment is a `//!` block at the top of the file describing the module's job in one or two sentences, e.g. `app/src/model.rs`: "Library data: recipes, categories, pantry, grocery lists, meals, menus and settings."
- Every public item that is not self-explanatory gets a `///` doc comment, often citing the behaviour it mirrors from the classic app (`/// World cuisines offered as sub-categories of "Cuisines".`).
- Short comments explain *why*, and sometimes cite a changelog or mechanic id: `// fit: longer side to the limit, never enlarged (0x060005f3)` in `app/src/storage.rs` tests.
- Known shortcuts use a tagged comment: `// shortcut: main.rs declares these modules again for the classic egui app; drop that copy when it is retired.` in `app/src/lib.rs`. Follow this form for new shortcuts.

## Error Handling

**Rust logic layer (`app/src/`):**
- Fallible functions return `Result<T, String>`. Convert library errors with `.map_err(|e| e.to_string())?` (ubiquitous in `app/src/storage.rs`).
- User-facing messages are written in full sentences and are shown directly in the UI: `"Can't open the backup: {}"`, `"This file isn't a Recipe Box backup."` (`app/src/storage.rs`).
- Use `format!` with context when the path matters: `format!("Can't open {}: {}", path.display(), e)`.
- Atomic file writes go through `write_atomic` in `app/src/storage.rs` (write to temp, then rename). Use it for any new file that holds user data.

**Tauri command layer (`desktop/src-tauri/src/`):**
- Every `#[tauri::command]` returns `Result<T, String>` so the frontend `invoke` rejects with a readable message.
- State mutations go through the `mutate` / `mutate_keeping_undo` helpers in `desktop/src-tauri/src/lib.rs`. These check `instance::is_running()` (classic app open) and reload the library from disk before applying the change. Do not lock `Shared` and write the store directly in a new command.
- Shared state is `Mutex<AppState>` (`pub(crate) type Shared = Mutex<AppState>;`). Locks are taken with `.lock().unwrap()`, which is the existing convention; a poisoned lock is treated as fatal.
- Known "not found" case uses the `GONE` constant rather than a new message.

**`unwrap()` / `expect()`:**
- Non-test code uses `unwrap()` in a few places (about 37 occurrences in `desktop/src-tauri/src/`, mostly on mutex locks), and some parse/regex setup (`Selector::parse("li").unwrap()` in `app/src/importer.rs`). Treat these as acceptable only for infallible setup or lock acquisition. For anything reading user input, files or network data, return `Result<_, String>` and use `?`.

**Svelte/TypeScript:**
- Every `await api.*` call in a handler is wrapped in `try { ... } catch (e) { fail(String(e)); }` (see `refresh()` in `desktop/src/App.svelte`). `fail` surfaces the message to the user.
- Use `.catch(() => null)` only for optional lookups where a missing value is a normal outcome, e.g. `open = await api.recipe(id, 1, 'original').catch(() => null);` in `desktop/src/App.svelte`.
- `localStorage` access is wrapped in `try`/`catch` because private mode can throw: `remembered` and `remember` in `desktop/src/App.svelte`.
- Empty catch blocks are allowed only with a comment saying why: `catch { /* private mode */ }`.

## Logging

**Rust:** `println!`/`eprintln!` are used sparingly; the egui app shows results in its UI. Do not add a logging crate without a need.

**Web UI:** No logger. Surface problems through the `fail()` path or a visible message, not `console.log`.

## Comments

**When to comment:**
- Explain non-obvious behaviour and the reason for it: `// They count against the clock (an end time), so they stay right when the window is hidden or the computer is busy.` (`desktop/src/lib/timers.svelte.ts`).
- Mark race-sensitive or ordering-sensitive logic: `const mine = ++seq; // a slower older answer never replaces a newer one` (`desktop/src/App.svelte`).
- Mark shortcuts with `shortcut:` as shown above.
- Svelte markup accessibility intent is documented in comments above the component: `// A sheet over the window: the browser's own modal <dialog>, so focus stays inside, Esc closes it...` (`desktop/src/lib/Dialog.svelte`).

**JSDoc/TSDoc:** Used for exported helpers and props in `desktop/src/lib/api.ts` (`/** Step text; a piece with \`seconds\` is a time phrase that can start a timer. */`). Use `/** ... */` on exported types and API wrappers whose argument meaning is not obvious.

**Rust doc comments:** `///` on public functions and types, `//!` for module headers.

## Function Design

**Size:** Logic functions in `app/src/` are often long and linear (the importer and nutrition modules are the largest). Keep new functions focused; split helpers out when a function passes ~80 lines.

**Parameters:**
- Rust: pass `&Library`, `&mut Library`, or `&mut Store` explicitly rather than reaching for globals. Pass `&Path` for file locations.
- Tauri commands take `state: tauri::State<Shared>` first, then IDs as `u64` and data as serde-deserialized structs.

**Return values:**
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

**Exports (Rust):** `pub` items are re-exported only through their module path. `app/src/lib.rs` declares `pub mod` for each logic module. Keep UI-only code out of those modules; it belongs under `app/src/ui/` or `desktop/src-tauri/src/` (the Tauri crate must not depend on egui).

**Feature gating:** Anything that needs egui or rfd goes behind `#[cfg(feature = "egui")]` or lives in `app/src/ui/`. The logic crate must compile with `default-features = false`.

**Barrel files:** None.

**Shared state across layers:** Shared mutable state is `Mutex`-wrapped inside the Tauri shell only. Logic functions take plain `&mut` references.

## Adding New Code

- New recipe-level logic: a function in the right `app/src/*.rs` module, returning `Result<_, String>`, with a `#[cfg(test)] mod tests` block at the bottom (see Testing).
- New Tauri command: add to the feature module under `desktop/src-tauri/src/`, register it in the `invoke_handler` in `desktop/src-tauri/src/lib.rs`, add a typed wrapper to `desktop/src/lib/api.ts`, and call it from a Svelte component.
- New UI component: one `PascalCase.svelte` file in `desktop/src/lib/` using runes and the shared CSS variables.
- New self-test for a release check: add to `app/src/selftest.rs` (see Testing).

---

*Convention analysis: 2026-11-13*
