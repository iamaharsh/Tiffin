# Testing Patterns

**Analysis Date:** 2026-11-13

## Test Framework

**Rust (both crates):**
- Built-in `cargo test` harness. No `rstest`, `proptest`, or `mockall` in `app/Cargo.toml`.
- Config: none beyond `app/Cargo.toml` and `desktop/src-tauri/Cargo.toml`. `[profile.dev]` sets `opt-level = 1`, and dependencies at `opt-level = 2`, which keeps test runs reasonably quick.

**Release self-test (in-app harness):**
- `app/src/selftest.rs` defines a custom check runner: `run_all(lib: &Library) -> Vec<TestResult>`. Each check is built with the helper `t(group, name, passed, detail)`.
- Runs from the CLI: `recipe-box-desktop.exe --self-test` prints every check and exits with code 1 on failure (handled in `run()` in `desktop/src-tauri/src/lib.rs`).
- The same module is also exercised by `cargo test --all-targets` (`selftest.rs` has one `#[test]`).

**Svelte / TypeScript (`desktop/`):**
- No unit-test runner. No `vitest`, `jest`, `@testing-library/svelte`, or Playwright config is present in `desktop/package.json` or `desktop/`.
- The only automated gate is static: `npm run check` (`svelte-check --tsconfig ./tsconfig.app.json && tsc -p tsconfig.node.json`) from `desktop/package.json`.

**Assertion library:** Rust `assert!`, `assert_eq!`, `assert!(..., "{}", detail)` for messages.

**Run Commands:**
```bash
cd app && cargo test --all-targets                 # All logic tests (the gnu toolchain has no rustdoc, so doctests cannot run; plain `cargo test` fails on them)
cd app && cargo test --all-targets ingredients     # One module's tests by name filter
cd desktop/src-tauri && cargo run -- --self-test   # Release checks, exit code 1 on failure
cd desktop/src-tauri && cargo test --all-targets   # Tauri shell tests (few)
cd desktop && npm run check              # Svelte + TS type check (only JS-side gate)
cd desktop && npm run build              # Vite build, catches bundling errors
```
Watch and coverage commands are not configured. Run `cargo test --all-targets` for watch-like loops with `cargo watch -x test` if installed locally (not a project dependency).

## Test File Organization

**Location (Rust):**
- Unit tests are co-located in the same file, in a `#[cfg(test)] mod tests { use super::*; ... }` block at the bottom of the module. Examples: `app/src/storage.rs` (line ~492), `app/src/ingredients.rs` (line ~1297), `app/src/groceries.rs`, `app/src/importer.rs`, `app/src/nutrition.rs`, `app/src/labels.rs`, `app/src/rules.rs`, `app/src/cooking.rs`.
- Cross-cutting checks (timers, step mode, video links, import rules, parser, data safety) live in `app/src/selftest.rs`, not in `app/tests/`. There is no `app/tests/` directory and none should be created unless a true integration test needs it.
- `desktop/src-tauri/src/` has a small number of `#[test]` functions in `lib.rs`, `importing.rs`, `meals.rs`, `pantry.rs`.

**Naming (Rust):**
- Test functions are `snake_case` descriptions of behaviour, not `test_` prefixed: `parses_basic`, `unicode_and_glued`, `ranges_and_words`, `every_builtin_rule_passes_its_fixture`, `host_parsing`, `original_photo_scale_rule` (`app/src/ingredients.rs`, `app/src/storage.rs`, `app/src/rules.rs`).

**Naming (self-test checks):**
- Groups are Title Case strings (`"Timers"`, `"Step-by-step"`, `"Data safety"`), and check names are sentences describing the expected behaviour: `"Counts down"`, `"Pause holds the time"`, `"Stops at the last step"`.

**Structure:**
```rust
// app/src/ingredients.rs (bottom of file)
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_basic() {
        let p = parse_ingredient("1 1/2 cups all-purpose flour, sifted");
        assert_eq!(p.quantity, Some(1.5));
        assert_eq!(p.unit.as_deref(), Some("cup"));
        assert_eq!(p.name, "all-purpose flour");
        assert_eq!(p.prep, "sifted");
    }
}
```

## Test Structure

**Suite organization (Rust):** One `mod tests` per file, flat list of `#[test]` functions. Group related asserts within one test by behaviour (`parses_basic`, then the `unicode_and_glued` case for a different input shape).

**Self-test organization (`app/src/selftest.rs`):**
```rust
// ---- timers
let mut tm = Timer::new("Pasta", 90);
tm.tick(30.0);
out.push(t("Timers", "Counts down", (tm.remaining - 60.0).abs() < 1e-6, tm.display()));
```
- Sections are marked with `// ---- <group>` comments.
- Floating-point comparisons use an epsilon: `(x - expected).abs() < 1e-6`.
- Each check pushes a `TestResult` with the observed value in `detail` so the UI can show what failed.

**Patterns:**
- Setup: construct the struct inline (`Timer::new(...)`, `StepMode::new(1, steps.clone())`) or via a helper such as `test_jpeg(w, h)` in `app/src/storage.rs` for image bytes.
- Teardown: none explicit. Tests that touch the filesystem use `std::env::temp_dir()` paths; clean up with `fs::remove_dir_all` where used. Keep new file-based tests in a unique temp subdirectory.
- Assertion: `assert_eq!` for values, `assert!` for predicates. Give a message when the failure would otherwise be opaque (`assert!(t.passed, "{}: {}", t.domain, t.detail)` in `app/src/rules.rs`).

## Mocking

**Framework:** None. No mocking crate. Dependencies are exercised directly.

**Patterns:**
- Filesystem: use real temp files and directories (`storage` tests write and read real JSON).
- Network: the importer uses `ureq` and `scraper`. Tests feed in HTML fixtures as strings and parse them rather than fetching URLs. Rules are checked against built-in fixtures (`test_all(&[])` in `app/src/rules.rs`).
- Time: functions take the current day or timestamp as an argument (`model::expiry_status(e, today)`, `storage::sync_retry_delay(n)`), so tests pass fixed values. Prefer this pattern over reading the clock in tested logic. `model::today()` is the only clock read on the UI path.
- Tauri state: command functions take `tauri::State<Shared>`. Test the logic in `recipe_box` (the `app/` crate) rather than the command wrapper.

**What to Mock:**
- Avoid mocking. Pass in fixture data and temp paths.
- If an external source must be simulated, supply the input bytes or string the code would have received.

**What NOT to Mock:**
- Serialization (`serde_json`), image decoding, HTML parsing, and filesystem atomic-write behaviour. Test them for real.

## Fixtures and Factories

**Test data:**
- Recipe fixtures are constructed with `Recipe` and `Default` or struct update syntax (see `app/src/storage.rs` tests that import `crate::model::Recipe`).
- Built-in demo data lives in the repository: `app/shots/demo-data/library.json`, `app/shots/demo-data/history/snapshot-*.json`, `app/data/foods.tsv`. The demo library is used for screenshots and manual "worst-case" checks, not as an automated fixture.
- Generated image fixtures are built in code, e.g. `test_jpeg(w, h)` in `app/src/storage.rs` (despite its name it encodes PNG bytes; keep the name or rename both sites together).

**Location:**
- Inline in the test module for Rust.
- Static data under `app/data/` and `app/shots/demo-data/`. The lookup data `app/data/foods.tsv` is produced by `app/tools/build_foods.py`.

## Coverage

**Requirements:** None enforced. No `tarpaulin`, `cargo llvm-cov`, or coverage threshold in CI or config.

**View coverage:** Not configured. If needed, `cargo llvm-cov` can be installed locally; it is not a project dependency.

## Test Types

**Unit tests (Rust):** The bulk of the tests. Pure logic in `app/src/` (parsers, nutrition calculations, grocery aggregation, label formatting, rule matching, storage round trips).

**Self-tests (release checks):** `app/src/selftest.rs` covers user-facing behaviour (timers, step mode, video links, import rules, ingredient parser, sync backoff). These run from the app and the CLI, and are the closest thing to integration tests.

**Integration tests:** None as a separate test directory. The Tauri shell's own tests are limited to `desktop/src-tauri/src/`.

**Frontend tests:** None. Svelte components and `desktop/src/lib/timers.svelte.ts` have no automated tests. Verification is `npm run check` plus manual runs (`npm run dev` / `npm run tauri dev`).

**E2E tests:** Not used.

## Common Patterns

**Async testing:** Not used. The logic crate is synchronous; the Tauri shell is driven by Tauri's runtime and has no async tests.

**Error testing (Rust):** Assert on the `Err` string, or on `is_err()`, and check the user-facing message when it matters:
```rust
let err = read_backup(&bad_path).unwrap_err();
assert_eq!(err, "This file isn't a Recipe Box backup.");
```
Use `matches!` for enum variants (e.g. `Expiry::Expired`). Do not `unwrap()` on a result you expect to fail.

**Round-trip testing:** Save, reload, compare. Used for storage and backup (`save` then `load`, `backup_with_photos` then `read_backup`).

**Deterministic time:** Pass the day or elapsed seconds in as parameters. Example: `sync_retry_delay(0..6)` expected values `[5, 20, 45, 80, 125, 180]` in `app/src/selftest.rs`.

## When Adding Tests

- New logic function in `app/src/*.rs`: add a `#[test]` in that file's `mod tests`. Cover the happy path and at least one edge case (empty input, unicode, boundary).
- New user-visible release behaviour: add a check in `app/src/selftest.rs` under the matching `// ---- group` section, so it shows in Help > Run self-tests.
- New Tauri command: keep logic in `app/` and test it there. Add a `#[test]` in `desktop/src-tauri/src/` only for shell-specific behaviour.
- New Svelte component or store: there is no harness. Add `npm run check` coverage (typed props, typed `api` wrappers) and verify manually with `npm run dev`. If a frontend test runner is introduced later, record it here and in `desktop/package.json`.
- Known gap: no automated tests cover the Svelte UI, the Tauri command wiring, or `desktop/src/lib/timers.svelte.ts`. Treat changes there as needing manual verification.

---

*Testing analysis: 2026-11-13*
