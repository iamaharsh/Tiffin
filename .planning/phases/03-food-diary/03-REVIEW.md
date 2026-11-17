---
phase: 03-food-diary
reviewed: 2026-11-17T00:00:00Z
depth: standard
files_reviewed: 20
files_reviewed_list:
  - app/src/foods/mod.rs
  - app/src/nutrition.rs
  - app/src/tracker/diary.rs
  - app/src/tracker/journal.rs
  - app/src/tracker/mod.rs
  - desktop/src-tauri/src/diary.rs
  - desktop/src-tauri/src/foods.rs
  - desktop/src-tauri/src/lib.rs
  - desktop/src/App.svelte
  - desktop/src/app.css
  - desktop/src/lib/AddFoodDialog.svelte
  - desktop/src/lib/Dialog.svelte
  - desktop/src/lib/DiaryPage.svelte
  - desktop/src/lib/EditEntryDialog.svelte
  - desktop/src/lib/FoodDetail.svelte
  - desktop/src/lib/FoodSearch.svelte
  - desktop/src/lib/PlannedMealsDialog.svelte
  - desktop/src/lib/QuickAddDialog.svelte
  - desktop/src/lib/Sidebar.svelte
  - desktop/src/lib/api.ts
findings:
  critical: 1
  warning: 4
  info: 7
  total: 12
  necessity: 0
status: issues_found
---

# Phase 3: Code Review Report

**Reviewed:** 2026-11-17
**Depth:** standard
**Files Reviewed:** 20
**Status:** issues_found

## Summary

The journal write path is sound. I traced these and found no defect:
- The read-back guard.
- The failed-write discard, including the undo slot rollback. `saved_undo` always equals `undo` at the start of each `mutate_journal`, because every `set_undo` or `take_undo` is followed by a save in the same call.
- The format-2 migration. The history copy is made first, from the exact on-disk bytes, and a failed copy stops the write. The copy is not subject to the 6-hour window, and it cannot collide with a snapshot name.
- Path safety. `Day::parse` and `is_month_key` validate everything before it becomes a file name, including the `entry:` key.
- The soft-delete and undo round trips.

No finding below can lose a saved entry. The one BLOCKER is a day-handling inconsistency. The phase's local-day logic is correct, but the Meals planner still counts days in UTC, so "Log Today's Planned Meals" disagrees with the planner for several hours every day. The warnings are:
- A rename alias that breaks on comma names.
- A stale-view race after undo.
- A read-back guard that cannot see a non-finite `Option<f32>`.
- A planned meal that is offered as loggable and then refused.

Structural findings (fallow) were not provided. No external reviewer evidence was supplied. The necessity pass found nothing: the guards I checked all sit on trust boundaries or on real states.

## Critical Issues

### CR-01: Diary "today" is the local day, but planned meals are keyed on the UTC day, so "Log Today's Planned Meals" shows the wrong day's plan for hours every day

**File:** `desktop/src-tauri/src/diary.rs:48-55, 174-178, 187-193` (data side: `desktop/src-tauri/src/lib.rs:264`, `desktop/src/lib/MealDialog.svelte:10`)

**Issue:** The diary derives its day number from the webview's local date (`day_number(today)`). It uses that number to compare against `Meal.day` in `view()` (`planned_count`), `planned_for` and `log_planned_in`. `Meal.day` is written by the Meals planner, which takes its "today" from `Overview.today = model::today()`, the UTC day (`now_secs() / 86400`). `MealDialog` defaults a new plan to that UTC value, and `MealsPage` highlights it as "Today".

For anyone west of UTC, from local 19:00 to midnight in US Eastern, the planner's "Today" is already the next local calendar day. A meal planned for "Today" in the planner is therefore filed under local tomorrow. The diary's Log Today's Planned Meals then does one of two things:
- It reports nothing planned for today.
- It offers the meals planned for the planner's "yesterday", and logs them into the diary's today.

East of UTC the same mismatch happens in the early morning. `tracker/day.rs` states the rule ("Never use `model::today()` for tracker data") and this phase breaks it at the one place where the two clocks meet. The resulting wrong food in the diary is user-visible data corruption in the tracker's core value (correct logs), though the user can still undo it.

**Fix:** Make both sides count the same day. The minimal fix is to give the planner the local day:

```ts
// desktop/src/App.svelte: use the local day number, not ov.today
const todayNum = daysFromLocal(new Date()); // y/m/d parts -> the same epoch-day number model::today() uses
<MealsPage today={todayNum} ... />
<MealDialog today={todayNum} ... />
<MenusPage today={todayNum} ... />
```

The alternative is to change `Overview.today` to accept the local day from the shell, as the tracker commands already do. Either way, add a test with a UTC offset that puts the local day behind the UTC day. The diary tests only use the same `2026-03-10` on both sides, so they cannot catch this.

## Warnings

### WR-01: Renaming a My Food whose old name contains a comma loses its diary history

**File:** `app/src/nutrition.rs:1059-1063`, `app/src/tracker/diary.rs:447-451`

**Issue:** `save_my_food` keeps the old name as an alias so that `FoodRef::MyFood(name)` entries still resolve. Aliases are a comma-separated string (`aliases.split(',')` in both `foods::mine_score` and `diary::resolve`). My Foods are routinely named in the database style ("Chicken, roasted"), and `name.split(',')` is used elsewhere for exactly that reason. After a rename, the alias string holds the old name as two fragments, "Chicken" and "roasted". `resolve` then compares the full old name `"Chicken, roasted"` against each fragment and never matches. The renamed food drops out of Recent and Frequent. The fragments also become standalone search aliases that match unrelated queries ("roasted"). The "saving again adds nothing" guarantee holds only because the old name is gone after the first save. It is not enforced for comma names.

**Fix:** Store the alias in a form that survives `split(',')`, and match it the same way. For example, write `old.replace(',', " ")` into the alias, and normalise both sides in `resolve`:

```rust
let flat = |s: &str| s.replace(',', " ").split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
let same = |s: &str| flat(s) == flat(name);
// and in save_my_food: push flat(old) into aliases instead of the raw name
```

Add a test that renames a food named "Egg, whole" and resolves the old `FoodRef`.

### WR-02: Undo applies the returned view without checking that the viewed day is still the day it was requested for

**File:** `desktop/src/lib/DiaryPage.svelte:47-58`

**Issue:** `undo()` sends `api.undoDiary(day, today)`, then calls `show(r.view)` unconditionally. Every other write handler guards with `const at = day; ... if (day === at) show(...)`. If the user presses Next, Previous, or Alt+Arrow while the undo is in flight, the view for the old day is written into `view`. The header now shows the new `day`. `show()` also does `seq++`, which invalidates the `load()` that the day change just started. Nothing reloads, so the page shows one day's entries under another day's date until the next navigation. An Add Food then files under the header's date while the list shows other entries. The undo itself is correct and the data on disk is fine, but what is displayed is wrong. This is the same class of "food lands on the wrong date" bug the page's own comments warn about.

**Fix:**

```ts
const at = day;
...
const r = await api.undoDiary(at, today);
if (day === at) show(r.view); else load();
```

### WR-03: The read-back guard cannot see a non-finite `Option<f32>`, and amounts have no upper bound

**File:** `app/src/tracker/diary.rs:45-66` and `:235-251`, `app/src/foods/mod.rs:368-369, 482-483`, `app/src/tracker/journal.rs:341`

**Issue:** `save_key` refuses a month that does not read back, which catches `f32::INFINITY` in `amount: f32` (the tests do exactly this). `serde_json` also writes a non-finite value inside an `Option<f32>` as `null`, and `null` reads back as `None`. So an infinite value in `grams` or in a basis nutrient passes the guard, and the entry is saved with its nutrients silently unknown. This is reachable. `from_food` and `edit` accept any finite amount, such as 4e37 from the number box. `foods::amount` computes `round1(a * to.grams)`, and `round1` multiplies by 10, which overflows an f32 to infinity. `m.grams` then becomes `Some(inf)`, and the entry is stored with no grams and no error. It is contrived, but it is the exact failure the guard exists to stop, and the guard has a hole in it.

**Fix:** Reject it where the numbers are made. In `from_food` and `edit`, after `foods::amount`:

```rust
if m.grams.is_some_and(|g| !g.is_finite()) || amount > MAX_AMOUNT {
    return Err("That amount is too large.".into());
}
```

A cap on amount (for example 100000) is simpler. Also add a test with `Option<f32>` infinity, since the existing test only covers the non-optional field.

### WR-04: A planned meal can be offered as loggable and then refuse the whole batch

**File:** `desktop/src-tauri/src/diary.rs:174-178` versus `:194`

**Issue:** `planned_for` marks a meal `loggable` when its recipe exists and is not in the trash. `log_planned_in` additionally requires `!r.uid.is_empty()`. `recipe_foods` and `recipe_detail_in` carry the same non-empty-uid filter, which shows the author expects empty uids to exist. Recipes get a uid in `add_recipe`, but nothing at library load backfills one for a recipe saved before uids existed. For such a recipe the dialog shows an enabled, pre-ticked row. Pressing Log fails the whole batch with "That recipe isn't in your library any more.", which is the wrong message, and no other ticked meal is logged. The same recipe never appears in the Add Food search. It is silently excluded there.

**Fix:** Apply the same filter in `planned_for` (return `loggable: false` with a note), or backfill uids once when the library loads. Return a specific message instead of `GONE`.

## Info

### IN-01: The page's idea of "today" does not roll over at midnight

**File:** `desktop/src/lib/DiaryPage.svelte:21-22, 196-199`

**Issue:** `today` is read once on open and again only on `visibilitychange`. A window that stays visible across midnight (the person never switches away) keeps the old `today`. Add Food then keeps filing under yesterday's date. `is_today`, "Copy Yesterday" and the planned-meals entry also stay stale. The header date is visible, so this is not silent, but it is the failure the page's own comment calls out.

**Fix:** Also refresh on the window `focus` event, or schedule a timer for the next local midnight.

### IN-02: Recipes in the Add Food search get the My Food estimator-pick bonus

**File:** `app/src/foods/mod.rs:256` (via `mine_score`, line 185)

**Issue:** `mine_score(..., pick.is_some())` adds `ESTIMATOR_PICK` (1.5) to every matching row. For My Foods this is intentional, because the estimator tries them first. The recipe estimator never considers recipes. For a query that has an estimator pick ("egg"), every recipe containing the word outranks every non-picked database food. The single picked food gets the same +1.5 as every matching recipe.

**Fix:** Pass `false` for recipes: `mine_score(&qt, &r.name, "", false)`.

### IN-03: Log Today's Planned Meals pre-ticks everything every time it opens

**File:** `desktop/src/lib/PlannedMealsDialog.svelte:26`

**Issue:** Every loggable row starts ticked (`on: m.loggable`), and nothing records that a planned meal was already logged. Opening the dialog twice, or pressing Copy Yesterday and then Log Planned, makes duplicates easily. One undo step removes them, so this is recoverable.

**Fix:** Start unticked once today already has an entry with the same recipe uid and slot, or show "already logged" beside the row.

### IN-04: A My Food diary entry is identified by name, so a later food with an old name takes over its history

**File:** `app/src/tracker/diary.rs:54, 447-451`

**Issue:** `FoodRef::MyFood(String)` stores the name. `resolve` checks current names before aliases. After "Whey" is renamed to "Whey Protein", creating a new food called "Whey" makes the old entries' Recent and Frequent rows point at the new food. The logged values are frozen, so no totals change, and only the history shortcuts are affected.

**Fix:** Store the My Food id as well as its name, or document the limit with a `shortcut:` comment as the project convention requires.

### IN-05: FoodDetail changes `unit` before the converted amount arrives

**File:** `desktop/src/lib/FoodDetail.svelte:83-97`

**Issue:** `changeUnit` sets `unit = next` first and updates `amount` only when the IPC call returns. In between, `current()` and the `chosen` actions return the old number labelled with the new unit. For example, 62 would be saved as 62 oz if Save or Enter lands in that window. The window is a few milliseconds, but Edit Entry's Save is a write against the diary.

**Fix:** Hold `unit` and `amount` in a pending state, or have `current()` return `amount: 0` while a conversion is in flight (a counter on `amountSeq`).

### IN-06: After one edit, an entry cannot go back to the unit it was logged in

**File:** `app/src/tracker/diary.rs:217-232`

**Issue:** `entry_detail` offers g, oz and only the entry's current unit. Edit a "1 serving (31 g)" entry to 62 g and the "serving" unit is gone, because `unit` is now "g". The person has to delete and re-log to count servings again.

**Fix:** Keep the original logged unit on the entry (for example `logged_unit` set once), or derive the serving weight from the source when it still resolves.

### IN-07: `Logged` and `Changed` are identical structs

**File:** `desktop/src-tauri/src/diary.rs:12-23`

**Issue:** The two serialize types have the same fields. The TypeScript side already has two matching aliases (`api.ts:210-211`), so this is duplication, not a bug.

**Fix:** Keep one struct (say `Named { view, name }`) and alias the TS types to it.

---

_Reviewed: 2026-11-17_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_
