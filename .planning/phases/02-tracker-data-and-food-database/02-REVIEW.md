---
phase: 02-tracker-data-and-food-database
reviewed: 2026-11-15T00:00:00Z
depth: standard
files_reviewed: 29
files_reviewed_list:
  - DESIGN.md
  - app/Cargo.toml
  - app/src/foods/mod.rs
  - app/src/foods/off.rs
  - app/src/foods/portions.rs
  - app/src/inbox.rs
  - app/src/labels.rs
  - app/src/lib.rs
  - app/src/model.rs
  - app/src/nutrition.rs
  - app/src/storage.rs
  - app/src/tracker/day.rs
  - app/src/tracker/journal.rs
  - app/src/tracker/mod.rs
  - app/tools/build_foods.py
  - desktop/README.md
  - desktop/src-tauri/src/foods.rs
  - desktop/src-tauri/src/lib.rs
  - desktop/src-tauri/src/settings.rs
  - desktop/src/App.svelte
  - desktop/src/app.css
  - desktop/src/lib/FoodDetail.svelte
  - desktop/src/lib/FoodForm.svelte
  - desktop/src/lib/FoodSearch.svelte
  - desktop/src/lib/FoodsPage.svelte
  - desktop/src/lib/SettingsPage.svelte
  - desktop/src/lib/Sidebar.svelte
  - desktop/src/lib/SourceTag.svelte
  - desktop/src/lib/api.ts
findings:
  critical: 3
  warning: 5
  info: 4
  total: 12
  necessity: 0
status: issues_found
---

# Phase 2: Code Review Report

**Reviewed:** 2026-11-15
**Depth:** standard (diff against 40e5b36, surrounding code read as needed)
**Files Reviewed:** 29 (including `DESIGN.md` and `desktop/README.md`, which are docs)
**Status:** issues_found

## Summary

The journal layer (`journal.rs`), the restore path and the sync-folder privacy rule are well built. Damaged and newer files lock one file at a time. Restore copies and size-checks every file before it writes. Month keys are validated before they become file names. The sync-folder backup has no diary section, and a test proves it. Open Food Facts calls run outside every lock and are rate-limited before any request is made. Unknown nutrients are kept as `None` through search, the form and the preview. I found no way for health data to reach the sync folder.

Three defects stand out. They sit around the new Foods page, not in the journal.

- Saving a My Food silently overwrites or duplicates another food of the same name.
- The amount box rounds to one decimal before it computes, so common amounts such as 0.25 cup get the wrong calories.
- The Claude inbox can write a non-finite `serving_g` into `library.json`, which then fails to load.

Necessity (#4100) was not separately assessed, and no necessity findings are raised. I did not read `necessity-review.md`. The known recipe-totals gap (`nutrition::calculate`, `Nutrients::to_nutrition`, plan 02-08) is not re-reported.

## Critical Issues

### CR-01: Saving a My Food silently overwrites another food, or leaves duplicates (add and rename)

**File:** `app/src/nutrition.rs:1022-1036`, `desktop/src-tauri/src/settings.rs:415-422`, `desktop/src/lib/FoodForm.svelte:80-102`
**Issue:** `nutrition::save_my_food` picks the slot with `position(|x| (f.id != 0 && x.id == f.id) || x.name.eq_ignore_ascii_case(...))`. It takes the first entry in the sorted list that matches by id or by name. `FoodsPage.saveOnline` guards the name collision, but the form that this phase adds does not. It exposes two destructive paths:
1. **Add a Food** with a name that already exists (id 0). The existing food is replaced: its serving, piece weight, aliases and numbers are lost. Nothing is asked.
2. **Edit Food**, renaming A to the name of B. If B sorts before A, `position` matches B. B's slot then gets A's data with B's id, B's data is gone, and A stays as it was. If A sorts first, the result is two foods with the same name. Either way the My Foods list ends up wrong, and recipes are re-estimated against it.

This breaks the data-safety rule that no change may lose or overwrite user data. The library snapshot is the only way back, and it is rate-limited.

**Fix:** Refuse the collision in the command, since the page cannot be trusted. Have the page show the message and keep the form open.
```rust
// desktop/src-tauri/src/settings.rs, in save_my_food, before mutate()
let name = food.name.trim();
if state.lock().unwrap().lib.my_foods.iter().any(|x| x.id != food.id && x.name.trim().eq_ignore_ascii_case(name)) {
    return Err(format!("There is already a food called “{name}”. Pick another name or edit that one."));
}
```
Then match by id only in `nutrition::save_my_food` when `f.id != 0`, and by name only when `f.id == 0`. The inbox path relies on replace-by-name, so give it its own explicit "replace" behaviour instead of sharing the form's.

### CR-02: The amount is rounded to 1 decimal before the calories are computed, so common amounts are wrong and disagree with the box

**File:** `app/src/foods/mod.rs:400-405` (`amount`, `round1`), `desktop/src/lib/FoodDetail.svelte:60-67`
**Issue:** `amount()` does `a = round1(a)` and then computes `grams` and `nutrients` from the rounded amount. 0.25 cup becomes 0.3 cup, which is 20% too many grams and calories. 1/3 cup (0.33) becomes 0.3, which is 10% too few. 0.125 becomes 0.1, 0.75 stays 0.8 (round-half-away), and 1.25 tbsp becomes 1.3.

The doc comment says "the box, the weight line and the figures always agree". They do not. `FoodDetail.typed` calls `measure(v)` and never writes `a.amount` back into the box. Only a unit change does. The user sees `0.25` in the box next to figures computed for `0.3`. This is the "gives correct calories" promise in the core value, and the diary will build on this function.

A second effect: an amount below 0.05 rounds to 0 and returns `none(Some(0.0))`. The page then shows "– not reported" for a food whose values are known.

**Fix:** Do the arithmetic on the amount the person typed. Round only for display (grams and nutrients are already rounded by `display`).
```rust
let grams = a * to.grams;                      // unrounded input
Ok(Amount { amount: Some(a), grams: Some(round1(grams)), nutrients: display(&d.per100.scaled(grams / 100.0)) })
```
Keep `round1` only on the converted amount that is written back after a unit change. If the rounding really is wanted (D-15), show the rounded amount in the box immediately so the figures match what is on screen. Add a test for 0.25 cup and for 0.04 g.

### CR-03: A Claude-inbox food with a non-finite serving weight writes `null` into `library.json`, and the library then fails to load; the inbox also skips `check_food`

**File:** `app/src/inbox.rs:158-167` (`json_to_food`), consumed at `desktop/src-tauri/src/importing.rs:306-313`
**Issue:** `nutrient`/`num` accept text through `s.trim().parse::<f64>()`, and Rust parses `"nan"`, `"inf"` and `"infinity"`. A JSON number such as `1e39` is also cast with `as f32` to infinity. The only guard is `serving_g <= 0.0`, which is false for NaN, so NaN passes. `serving_g` and `serving_ml` are plain `f32`, not `Option`.

`serde_json` writes a non-finite `f32` as `null`. The next load fails with "expected f32" on that field, so `library.json` is treated as damaged. Recovery uses `.bak`, which loses the change that was just made. The Option-based nutrients survive this (they come back as `None`). The two plain floats do not.

The same path also bypasses `foods::check_food`. The command (`save_my_food`) and the form both run it, but the inbox calls `nutrition::save_my_food` directly. So an inbox food can be saved with no calories, with negative values, or with a non-finite weight. The form refuses all of these.

**Fix:** Run the same gate on inbox foods, and make `num` reject non-finite values.
```rust
let finite = |x: f64| x.is_finite().then_some(x as f32).filter(|v| v.is_finite());
let nutrient = |k: &str| v.get(k).and_then(|x| x.as_f64().or_else(|| x.as_str().and_then(|s| s.trim().parse().ok()))).and_then(finite);
// importing.rs, InboxItem::Food: refuse before mutate()
if let Err(p) = recipe_box::foods::check_food(&f) { out.notes.push(format!("{food}: {}", p.message)); continue; }
```
Also consider a round-trip check in `Store::save` (parse the text before the atomic write) so no other non-finite field can produce an unreadable library.

## Warnings

### WR-01: `Retry-After` from the server is trusted without a bound (overflow, mutex poisoning, multi-year lockout)

**File:** `app/src/foods/off.rs:65`, `app/src/foods/off.rs:198-200`, `desktop/src-tauri/src/foods.rs:102-105`
**Issue:** The header is parsed as a `u64` with no ceiling and passed to `Limiter::block`, which does `now + secs`.
- In a debug build, a value near `u64::MAX` overflows and panics while `off.0` is locked (inside `finish`). That poisons the mutex. Every later `search_foods`, `food_detail` and `off_search` call goes through `online_foods`, which does `.lock().unwrap()`, so the Foods page stops working for the session.
- In a release build the addition wraps, and the stop is silently ignored.
- A large but valid value such as 10^9 blocks Search Online until restart, and the page shows "ready in 1000000000 s".

This is untrusted network input crossing into shared state.

**Fix:**
```rust
Err(ureq::Error::Status(429 | 503, r)) => return OffAnswer::Limited(
    r.header("Retry-After").and_then(|s| s.trim().parse::<u64>().ok()).unwrap_or(60).clamp(1, 3600)),
// and in Limiter::block
self.blocked_until = now.saturating_add(secs);
```

### WR-02: Online products with negative or absurd values are accepted as "ready to save"

**File:** `app/src/foods/off.rs:88-91`, `157-169`, `284`
**Issue:** `num()` filters only non-finite values. A hit with `energy-kcal_100g: -40` or `fat_100g: 1e9` parses. `is_suspect` flags a macro over 100 g and a calorie/macro mismatch. It does not flag negative values, a calorie figure with no macros, or a calorie figure above about 900 kcal per 100 g. `as_my_food` returns `ready = true` when calories are present and `!suspect`, so `FoodsPage.saveOnline` saves it straight to My Foods with no review. The form's own rule ("Nutrition numbers can't be negative") is the standard that `check_food` already sets. `sodium_100g * 1000` also has no range check.

**Fix:** In `parse_hits`, drop a value that is negative (treat it as unknown), and have `is_suspect` return true for any value that is negative, any calorie figure over 900, or sodium over a sane limit (about 40000 mg per 100 g). Reuse the `bad` closure from `check_food` so the two stay in step.

### WR-03: Latent, a non-finite `f32` in a diary entry makes the whole month file unreadable, and `save_dirty` never checks that what it wrote can be read back

**File:** `app/src/tracker/journal.rs:54` (`amount: f32`), `245-287` (`save_dirty`, `save_key`)
**Issue:** `DiaryEntry.amount` is a plain `f32`. Phase 3's commands will fill it from a food amount. If it is ever NaN or infinite (CR-02's path can produce infinity from a huge amount), `to_string_pretty` writes `null`. On the next load `read_file::<JournalMonth>` returns `Bad`, and the file is quarantined and locked. `.bak` then holds the version from before the last change. `save_key` classifies the file on disk before the write but does not verify the text it is about to write. That is the same hazard as CR-03, in the new store.

**Fix:** In `save_dirty`, before `write_atomic`, check `serde_json::from_str::<JournalMonth>(&text).is_ok()` and refuse the save with a clear message (so the change stays pending in memory). Reject non-finite values where an entry is built.

### WR-04: A restore can replace the diary and then fail to save the library, leaving a half-restored state

**File:** `desktop/src-tauri/src/settings.rs:283-297`, `desktop/src-tauri/src/lib.rs:353-366` (`replace_library`)
**Issue:** Inside the `replace_library` closure, `journal::restore_bundle` runs first and replaces the month files. The library's own write (`st.store.save`) happens after the closure returns. If that save fails (disk full, file locked), `replace_library` returns `Err`. The diary has already been replaced, the in-memory library is already the backup's, and `library.json` on disk is the old one. The person sees an error that does not say the diary was changed. The verified copy in `history/restore-*` makes this recoverable, but nothing tells them so.

**Fix:** Run `restore_bundle` after the library save succeeds (return the bundle from the closure and apply it afterwards), or catch the failure and include the `restore-*` folder path in the error. Either way, state which half was applied.

### WR-05: A race in `FoodDetail.load` can leave the nutrition panel empty after a Metric/US toggle

**File:** `desktop/src/lib/FoodDetail.svelte:37-58`
**Issue:** `load` sets `loadedKey = k` and then awaits `api.foodAmount`. If `us` changes while that call is in flight, the effect starts a second `load`. That bumps `loadSeq`, so the first call's `if (mine === loadSeq) result = a` is skipped. The second call sees `loadedKey === k` and does not fetch an amount. `result` stays `null`, and `live` is null, so every figure shows "– not reported" until the person edits the amount. The window is small but real: the page remembers `foodUnits` and the toggle sits next to the list.

**Fix:** Give the amount its own sequence number, or fetch the amount in every `load` and rely on `amountSeq`.
```ts
if (loadedKey !== k) { loadedKey = k; unit = d.unit; amount = d.amount; }
const my = ++amountSeq;
const a = await api.foodAmount(k, amount, unit);
if (my === amountSeq) result = a;
```

## Info

### IN-01: `build_foods.py` states that each archive is SHA-256 checked, but the script does not check anything

**File:** `app/tools/build_foods.py:3-16`, `54-59`
**Issue:** The docstring says "Each archive is checked against its SHA-256 before it is extracted". The script takes already-extracted folders and never imports `hashlib`. The hashes are only copied into the `#` header lines of `foods.tsv`. A reader (or a licence audit) would take them as verified.
**Fix:** Either add the check (a small `verify(zip_path, sha)` step in a wrapper) or reword the docstring to say the hashes are documented, not verified.

### IN-02: `in_estimator` and `parse_row` guard only part of what their comments claim

**File:** `app/src/nutrition.rs:96-110`, `146-148`
**Issue:** `in_estimator` requires bits 1-3 (protein, fat, carbs) but not bit 0 (calories). Today every row has calories (I checked all 18,387 rows, and the build refuses a row without energy), so this is not a live bug. It is a one-bit gap if the build ever changes. `parse_row` also treats `"nan"` and `"inf"` as known values, because `f32::from_str` accepts them.
**Fix:** Use `0b1111` as the mask, and add `.filter(|x| x.is_finite())` in `parse_row`.

### IN-03: Hits and the cache identify a product by different keys, so a product can be listed twice

**File:** `desktop/src-tauri/src/foods.rs:28-34`, `app/src/foods/off.rs:224-226`
**Issue:** `online_foods` removes cached products that are in the hits by exact `code`. `OffCache::remember` and `parse_hits` treat codes as equal when leading zeros are stripped. If a product comes back as `0123` in one search and was cached as `123`, both rows appear in the list.
**Fix:** Compare with the same `code_key` in `online_foods` (make `code_key` `pub(crate)` and use it).

### IN-04: Smaller points on the journal, the contact address and the update path

**File:** `app/src/tracker/journal.rs:400-407`, `app/src/foods/off.rs:20-21`, `app/src/storage.rs:337-347`
**Issue:**
- `restore_bundle` writes months with `keep_bak = false` but leaves the existing `.bak` of every month that is in the bundle. `Journal::load` falls back to a `.bak` when the main file is missing or damaged. If that happens before the next save rotates the restored file into `.bak`, the pre-restore diary comes back. Delete or overwrite the `.bak` of every restored key, as is already done for the keys that are removed.
- `OFF_CONTACT` is a real personal email committed to the repository and sent by both the search and the barcode lookup. It is a tracked shortcut with owner approval, but nothing enforces the "before the final release" gate. The unit test asserts the literal address, so it would pass in a release. Consider a `#[cfg(not(debug_assertions))]` compile-time check, or a release checklist item.
- When the update snapshot fails, `after_load` leaves `format` and `app_version` at the old values, and the next ordinary save still writes `format: 1` with the new "key omitted" layout. This is harmless today, and it is a deliberate choice, but the comment should say so.

---

_Reviewed: 2026-11-15_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_
