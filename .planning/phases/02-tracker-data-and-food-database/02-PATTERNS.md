# Phase 2: Tracker Data and Food Database - Pattern Map

**Mapped:** 2026-11-14
**Files analyzed:** 25 (new and modified)
**Analogs found:** 23 / 25 (all analog paths verified git-tracked)

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality |
|---|---|---|---|---|
| `app/src/tracker/journal.rs` (new) | service/storage | file-I/O, CRUD | `app/src/storage.rs` (`read_library`, `quarantine`, `Store::save`) | exact (generalize, do not copy) |
| `app/src/tracker/day.rs` (new) | utility | transform | `app/src/model.rs` `days_from_civil` / `civil_from_days` | role-match |
| `app/src/tracker/mod.rs` (new) | config | - | `app/src/lib.rs` module list | exact |
| `app/src/storage.rs` (modify: `quarantine`, `BackupFile.journal`, backup/restore scope) | service | file-I/O | itself | exact |
| `app/src/model.rs` (modify: `Nutrients`, `MyFood`, `LIBRARY_FORMAT = 2`) | model | CRUD | `Nutrition`, `MyFood` in same file | exact |
| `app/src/nutrition.rs` loader (modify in place: `parse_row`, `known` mask, `DbFood::nutrients`, `db_foods()`; plans 02-03 and 02-04, no separate `foods/db.rs`) | service | transform | `app/src/nutrition.rs` `DbFood` + parse (lines 26, 84-95) | exact |
| `app/src/foods/mod.rs` (`search`, `detail`, `amount`, `display`, `preview`) | service | request-response | `nutrition.rs` `search()` / `by_token` | role-match |
| `app/src/foods/portions.rs` (new) | utility | transform | `ingredients::convert`, `nutrition.rs` `grams_mine` | role-match |
| `app/src/foods/off.rs` (new) | service | request-response | `app/src/labels.rs` `open_food_facts` / `off_product` (231-294) | exact (with listed differences) |
| `app/src/labels.rs` (modify: UA, `Nutrients`) | service | request-response | itself | exact |
| `app/src/nutrition.rs`, `inbox.rs:174` (modify for `Nutrients`) | service | transform | itself | exact |
| `app/tools/build_foods.py`, `app/data/foods.tsv` (modify) | build tool | batch | existing script | exact |
| `desktop/src-tauri/src/foods.rs` (new) | controller | request-response | `desktop/src-tauri/src/settings.rs` (lookup at ~398, `my_foods` 356) and `pantry.rs` | role-match |
| `desktop/src-tauri/src/lib.rs` (modify: `AppState.journal`, `mutate_journal`, `.manage`, handler list) | controller | CRUD | `mutate_keeping_undo` (360-367) | exact |
| `desktop/src-tauri/src/settings.rs` (modify: `backup_now`, `restore_backup` scope, `list_backups`) | controller | file-I/O | itself (136-150, 212-230) | exact |
| `desktop/src/lib/api.ts` (modify) | client | request-response | existing one-line wrappers (141-162) | exact |
| `desktop/src/lib/FoodsPage.svelte` (new) | component | request-response | `SettingsPage.svelte` foods tab (219-224) + `PantryPage.svelte` | role-match |
| `desktop/src/lib/FoodSearch.svelte` (new; the one search component, reused by the Phase 3 add-food dialog) | component | request-response | `App.svelte` `seq` guard (67, 104-106) + `PantryPage.svelte` quick-add bar | role-match |
| `desktop/src/lib/FoodDetail.svelte` (new) | component | request-response | `Dialog.svelte` + `Segmented.svelte` | role-match |
| `desktop/src/lib/FoodForm.svelte` (new, moved) | component | CRUD | `SettingsPage.svelte` `food-form` (360-377) | exact |
| `desktop/src/lib/SettingsPage.svelte` (modify: remove foods tab, restore dialog, sync note) | component | CRUD | itself | exact |
| `desktop/src/lib/Sidebar.svelte`, `App.svelte`, `app.css` (modify: `foods` section, `--tile-foods`) | component | event-driven | `sections` array (Sidebar 18-25) | exact |
| Crate tests (journal, day, search golden, portions, off, limiter) | test | - | `#[cfg(test)]` modules in `storage.rs`, `labels.rs:448-517` | exact |
| OFF limiter + cache (`foods/off.rs`, Tauri `.manage`) | state | event-driven | `.manage(Mutex::new(...))` lib.rs:704 | partial |
| Search ranking (golden test) | service | transform | none | no analog |

## Pattern Assignments

### `app/src/tracker/journal.rs` (storage, file-I/O)

**Analog:** `app/src/storage.rs`. Generalize `quarantine`; reuse `write_atomic` (make `pub(crate)`).

**Header-first read, four states** (storage.rs 135-147, 192-203):
```rust
#[derive(Deserialize)]
struct Header { #[serde(default)] format: u32, #[serde(default)] app_version: String }
fn read_library(path: &Path) -> Read {
    match fs::read(path) {
        Ok(bytes) => match (serde_json::from_slice::<Library>(&bytes), too_new(&bytes)) {
            (Ok(lib), None) => Read::Ok(lib),
            (Ok(lib), Some(found)) => Read::TooNew { lib, found, partial: false },
            (Err(_), Some(found)) => Read::TooNew { lib: salvage(&bytes), found, partial: true },
            (Err(_), None) => Read::Bad,
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Read::Missing,
        Err(_) => Read::Bad,
    }
}
```
Journal copy: same shape per month file, compare against `JOURNAL_FORMAT`; a bad or too-new month locks only that month (`Journal::problems()`), never `Store.problem`.

**quarantine to generalize** (storage.rs 208-233): the two hard-coded `"library-damaged-"` strings (line 214 and 220) become a prefix from `path.file_stem()`; existing tests must stay green.

**Save gate to mirror** (storage.rs 397-431): `disk(&path)` -> `written`/`copied` stamp match -> `keep_bak`; `Read::Bad` => `quarantine` first, never rotate; `TooNew` => refuse.

**Atomic write** (storage.rs 235-254): reuse as is; temp is `with_extension("tmp")`, so month listing must ignore `.tmp`, `.json.bak`, `-damaged-`, `history\`.

**Snapshot cadence** (storage.rs 448-455): `snapshot_unless_recent(lib, reason, within)` is the model for a 6 h journal snapshot into `journal\history\`.

---

### `app/src/tracker/day.rs` (utility, transform)

**Analog:** `app/src/model.rs` lines 70-100 (`days_from_civil`, `civil_from_days`; `today()` at 98-100 is the UTC bug, do not use). Use the `Day::parse` / `local_day` code in RESEARCH "Code Examples". Tests listed in RESEARCH Pattern 4 (a)-(e).

---

### `app/src/storage.rs` backup/restore (service, file-I/O)

**BackupFile** (lines 523-533): add
```rust
#[serde(default, skip_serializing_if = "Option::is_none")]
pub journal: Option<JournalBundle>,
```
next to `#[serde(default)] pub photos: BTreeMap<String,String>`.

**Month-key validation** copies the intent of `restore_photos` (621-636):
```rust
if name.contains(['/', '\\']) || name.contains("..") { continue; }
```
For journal use the strict `^\d{4}-(0[1-9]|1[0-2])$` check and reject, not sanitize.

`backup_with_photos(lib, dir, Some(photos))` (668): add a journal parameter; the sync-folder call must pass `None`.

---

### `app/src/model.rs` (model)

**Analogs in same file:** `Nutrition` (185-193, plain `f32`, leave alone) and `MyFood` (214-229, already `#[serde(default)]`). Add `Nutrients` with `#[serde(default, skip_serializing_if = "Option::is_none")] Option<f32>` per field; `MyFood.per_serving: Nutrients`; new `piece: String`, `piece_g: f32`. `LIBRARY_FORMAT` (line 9) to 2; `Library::default()` line 497 writes it. Change fixtures `"format": 2` to 3 at `storage.rs:1167` and `desktop/src-tauri/src/lib.rs:865`.

---

### `app/src/foods/off.rs` (service, request-response)

**Analog:** `app/src/labels.rs` 231-294.

**HTTP pattern** (labels.rs 236-248):
```rust
let tls = native_tls::TlsConnector::new().map_err(|e| e.to_string())?;
let agent = ureq::AgentBuilder::new().tls_connector(std::sync::Arc::new(tls)).timeout(std::time::Duration::from_secs(20)).build();
let text = agent.get(&url)
    .set("User-Agent", "RecipeBox/0.1 (desktop recipe manager)")   // replace with foods::off::user_agent()
    .call()
    .map_err(|e| match e {
        ureq::Error::Status(404, _) => "That barcode isn't in Open Food Facts. Try a photo of the label.".to_string(),
        other => format!("Couldn't reach Open Food Facts: {}", other),
    })?
    .into_string().map_err(|e| e.to_string())?;
```
Differences to apply (do not copy `off_product` blindly): use `.query()` not `format!` URL; `brands` is an array (labels.rs:284 uses `as_str`); energy key `energy-kcal_100g` then `energy-kj_100g/4.184`; unknown stays `None` (labels.rs 268-274 fills `0.0`); cap body ~2 MB; timeout 8 s; dedupe by code with leading zeros stripped. `off_product`'s `num` closure (258) accepting number or string is worth keeping.

**Error mapping to status enum** (not `Err`) for expected states: `ok`, `empty`, `offline`, `slow`, `limited{retry_in}`.

---

### `app/src/nutrition.rs` loader / `foods/mod.rs` (service)

**Analog:** `app/src/nutrition.rs`: `DbFood` (line 26 `per100: [f32; 7]`, 27-28 `density`), TSV parse loop (92-95):
```rust
for (i, v) in c[4..11].iter().enumerate() { per100[i] = v.parse().unwrap_or(0.0); }
```
Add `known: u8` bitmask (blank cell clears bit). `include_str!` at line 84 and the `OnceLock` DB stay. Keep `N` rows out of `by_token`/`search()` used by the estimator. Existing test `every_alias_is_in_the_database` (1018) is the regression guard.

**Search code:** typo scoring snippet in RESEARCH "Typo-tolerant token match". No in-repo analog for ranking.

---

### `app/src/foods/portions.rs` (utility, transform)

**Analogs:** `ingredients::convert` and `measurement_kind` (single conversion table), `nutrition.rs` `grams_mine` (My Foods density = `serving_g / serving_ml`). Hide unsupported units per D-14.

---

### `desktop/src-tauri/src/foods.rs` (controller, request-response)

**Analog:** `settings.rs` 356-367 for My Foods commands and ~398/411 for network commands.

**Clone under lock, drop lock, network in `spawn_blocking`** (settings.rs 136-149):
```rust
#[tauri::command]
pub(crate) async fn backup_now(state: tauri::State<'_, Shared>) -> Result<String, String> {
    let (lib, photos) = { let s = state.lock().unwrap(); backup_parts(&s)? };
    tauri::async_runtime::spawn_blocking(move || { ... })
    .await
    .map_err(|e| e.to_string())?
}
```
`off_search` takes `tauri::State<OffState>` (limiter + cache, managed separately, never inside `Shared`) and re-checks the limiter itself. Module doc `//!` like `pantry.rs` line 1-2; wire structs `#[derive(Serialize)]` named for the TS types. Register in `invoke_handler` (lib.rs ~716-794) and add `.manage(OffState::new(...))` beside lib.rs:704.

---

### `desktop/src-tauri/src/lib.rs` `mutate_journal`

**Analog:** lib.rs 360-367:
```rust
pub(crate) fn mutate_keeping_undo<T>(state: &Shared, f: impl FnOnce(&mut AppState) -> Result<T, String>) -> Result<T, String> {
    let mut guard = state.lock().unwrap();
    let st = &mut *guard;
    st.store.check_unlocked()?;
    let out = f(st)?;
    st.store.save(&st.lib)?;
    Ok(out)
}
```
`mutate_journal`: same lock, no library `check_unlocked`/`save`; call `st.journal` save for touched months only. Ship with a unit test.

---

### `desktop/src-tauri/src/settings.rs` backup/restore

**Edit points:** `backup_now` 141-146 (second `backup_with_photos` into `sync_folder` must carry no journal; add sentinel test); `restore_backup` 212-230 gains `scope`; `restore_file` 233+ keeps `ensure_not_newer`; "everything" copies `journal\` to `journal\history\restore-<stamp>\` first. `my_foods` 356, `save_my_food` 362 stay (commands move pages, not modules).

---

### `desktop/src/lib/FoodForm.svelte` / `FoodsPage.svelte` / `FoodDetail.svelte`

**Analog:** `SettingsPage.svelte`.

**Form** (lines 360-377): `Dialog` + `<form id="food-form" class="ff" onsubmit=...>`, `.three` row for serving/grams/ml, `.nut` grid from `nFields` (92), footer snippet `actions` with Delete/Cancel/Save. Change: `bind:value` on blank number input gives `undefined` (leave it, never seed 0); `blankFood` (line 91) must drop the seven `0` defaults; type `number | null | undefined`; add piece name + grams fields.

**Handlers** (96-110): `saveFood`/`deleteFood` use `try { await api.x } catch (e) { fail(String(e)); }`.

**Metric/US switch:** `Segmented.svelte` props `{ options, value, onchange, label, item }`; persist with App.svelte 28-29:
```ts
const remembered = (k: string) => { try { return localStorage.getItem(k); } catch { return null; } };
const remember = (k: string, v: string) => { try { localStorage.setItem(k, v); } catch { /* private mode */ } };
```
Key `foodUnits`. Out-of-order guard: `const mine = ++seq;` (App.svelte).

**api.ts** (141-162): types `type MyFood = {...}` and one-liners:
```ts
export const saveMyFood = (food: MyFood) => invoke<void>('save_my_food', { food });
```
`per_serving` fields become `number | null | undefined`; `Section` (line 49) gains `'foods'`.

---

### `Sidebar.svelte` / `App.svelte` / `app.css`

**Analog:** Sidebar 18-25 tuple list `['pantry', 'Pantry', 'jar']`; tile colour is `style:background="var(--tile-{id})"` (line 45), so add `--tile-foods: #6A9A1F` to `app.css` and pick an existing `Icon` name (or add one to `Icon.svelte`). App.svelte routes by `section` (line 32); `settingsTab` includes `'foods'` (line 31), remove it.

---

## Shared Patterns

### Atomic writes and quarantine
**Source:** `app/src/storage.rs` 208-254. **Apply to:** journal months, profile, OFF cache (cache: parse failure deletes and restarts, no quarantine).

### Errors
`Result<T, String>`, full-sentence messages, no `unwrap()` on user/file/network data; locks use `.lock().unwrap()`.

### Never hold `Shared` across the network
**Source:** `settings.rs` 136-149 (clone, `spawn_blocking`, re-lock).

### Unknown nutrients
`Option<f32>` in `Nutrients`, omitted (never `null`) on save; TSV blanks; `DbFood.known` mask; sums with an unknown part are unknown.

### User-Agent
One function `foods::off::user_agent()` built only from the in-crate `OFF_CONTACT` constant (amended D-09; no build-time override), used by `off.rs` and `labels::open_food_facts` (labels.rs:241).

### Svelte
Runes, `onclick` syntax, native `Dialog.svelte`, CSS variables only, visually hidden labels on icon-only buttons.

## No Analog Found

| File | Role | Data Flow | Reason |
|---|---|---|---|
| search ranking in `foods/mod.rs` | service | transform | No fuzzy/ranked search exists; use RESEARCH Pattern 8 and a golden-query test |
| OFF rate limiter | state | event-driven | No limiter in repo; sliding window of 8 per 60 s (RESEARCH Pattern 7) |

## Metadata

**Analog search scope:** `app/src`, `desktop/src-tauri/src`, `desktop/src/lib`
**Files scanned:** about 45 (tracked list via `git ls-files`), 8 read in detail
**Pattern extraction date:** 2026-11-14
