---
phase: 03-food-diary
reviewed: 2026-11-17T00:00:00Z
depth: standard
files_reviewed: 3
files_reviewed_list:
  - desktop/src-tauri/src/lib.rs
  - desktop/src-tauri/src/diary.rs
  - desktop/src/lib/api.ts
findings:
  critical: 0
  warning: 6
  info: 7
  total: 13
  necessity: 0
status: issues_found
---

# Phase 3: Code Review Report

**Reviewed:** 2026-11-17
**Depth:** standard
**Files Reviewed:** 3 (incremental re-review of gap-closure plan 03-05, diff `7de4025..HEAD`)
**Status:** issues_found

## Summary

This is an incremental re-review. The first full review covered 20 files. This run reviewed the 03-05 diff: `overview` now takes the webview's local day and sets `Overview.today` from `tracker::diary::day_number` (`desktop/src-tauri/src/lib.rs`, `desktop/src-tauri/src/diary.rs`, `desktop/src/lib/api.ts`). I also read the code the new `Overview.today` value reaches (`App.svelte`, `MealsPage.svelte`, `MealDialog.svelte`, `MenusPage.svelte`, `DiaryPage.svelte`) and the other "today" sources (`grocery.rs`, `GroceriesPage.svelte`).

**CR-01 is resolved.** The evidence:
- `desktop/src-tauri/src/lib.rs:267` now sets `today: tracker::diary::day_number(today)?`. `day_number` (`app/src/tracker/diary.rs:141`) is the same function and the same `days_from_civil` arithmetic that `planned_for`, `log_planned_in` and `planned_count` use when they compare `Meal.day`.
- `desktop/src/lib/api.ts:49` sends `localDay()` (line 226), which builds the date from local date parts. `DiaryPage` uses the same helper (`DiaryPage.svelte:198`), so the planner and the diary read the same calendar.
- `App.svelte:94` is the only caller of `api.overview()`. It is inside `refresh()`'s try/catch, so a refused day is reported to the user and nothing panics. `App.svelte:466, 476, 552` pass `ov.today` to MealsPage, MenusPage and MealDialog, so all three planner surfaces now get the local day.
- `model::today()` is no longer used for `Overview.today`. The remaining `model::today()` callers in `lib.rs` are the sample library, selftest and tests.
- The tests `planner_today_is_the_diary_local_day` (`diary.rs:426`) and `stored_meal_days_keep_their_calendar_date` (`diary.rs:466`) cover three cases: behind UTC, ahead of UTC, and year-end behind UTC. They also cover the invalid-day refusal and confirm that stored `Meal.day` values are not migrated and the library file is not written. I ran both on this branch and both pass.
- There is no data-safety risk. Stored `Meal.day` numbers are unchanged, and reading the overview writes nothing.

The fix moved one of the app's three "today" clocks. That created two new disagreements, both WARNING:
- **WR-05:** Groceries still uses the UTC day for its meal-plan ranges. Before this fix it agreed with the planner, and now it does not.
- **WR-06:** The planner's Today and the diary's today are refreshed at different times. If the window stays open past local midnight, the CR-01 symptom comes back.

Neither one loses saved data. WR-01 to WR-04 and IN-01 to IN-07 are not touched by this diff and are carried forward unchanged.

Structural findings (fallow) were not provided. No external reviewer evidence was supplied. The necessity pass on the diff found nothing. The `?` on `day_number` guards a trust boundary (IPC input that becomes a day number), and it does not guard an impossible state.

## Resolved

### CR-01 (RESOLVED in 03-05): Diary "today" is the local day, but planned meals are keyed on the UTC day, so "Log Today's Planned Meals" shows the wrong day's plan for hours every day

**File:** `desktop/src-tauri/src/lib.rs:235-268`, `desktop/src/lib/api.ts:49`, `desktop/src-tauri/src/diary.rs:426-480`

**Resolution:** `Overview.today` is now `tracker::diary::day_number(<webview local YYYY-MM-DD>)`, the number the diary compares `Meal.day` with. MealsPage, MealDialog and MenusPage all read it through `ov.today`. Regression tests cover west-of-UTC, east-of-UTC and year-end offsets, and both pass. One related problem is still open: the planner and diary refresh their day at different times across local midnight (WR-06). Meals planned during the old mismatch hours keep their stored date, as recorded in 03-05-SUMMARY "User-visible consequence".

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

### WR-05: Groceries "Add from the Meal Plan" ranges still use the UTC day, so they now disagree with the planner's Today

**File:** `desktop/src-tauri/src/grocery.rs:98`, `desktop/src/lib/GroceriesPage.svelte:139, 306-307` (caused by `desktop/src-tauri/src/lib.rs:267`)

**Issue:** Before 03-05, the planner (`Overview.today`) and Groceries (`Groceries.today`) both used `model::today()`. They agreed with each other, even though both disagreed with the diary. Now the planner uses the local day and Groceries still uses UTC. In the evening west of UTC (from 19:00 local in US Eastern), the planner shows local Nov 13 as Today. Groceries' "Next 7 Days" is `[g.today, g.today + 6]`, which is Nov 14 to Nov 20 local. A meal the user just planned for "Today" is therefore left off the grocery list, with no error. "This Week" (`wk = g.today - weekday`) also jumps to the next week on Saturday evening, while the planner still shows the current week. 03-05-PLAN line 234 says this happens "as it did before this plan". That is true in calendar terms, but the planner-to-groceries mismatch is new, and a missed grocery item shows up only at the store.

**Fix:** Give Groceries the same local day. The smallest change uses the same pattern as `overview`: take `today: String` on the grocery view command, set `today: tracker::diary::day_number(&today)?`, and send `localDay()` from `api.ts`. The pantry expiry `today` (`pantry.rs:48, 137`) can follow in the same change. Add one test with a behind-UTC offset that checks the "Next 7 Days" range includes a meal stored on the planner's Today.

### WR-06: The planner's Today and the diary's today refresh at different times, so CR-01's mismatch returns after local midnight

**File:** `desktop/src/lib/api.ts:49` with `desktop/src/App.svelte:92-94, 403`, versus `desktop/src/lib/DiaryPage.svelte:197-199, 220`

**Issue:** The diary's `today` is read again on every `visibilitychange` (`DiaryPage.svelte:198`). `ov.today` is read only when `refresh()` runs. That happens on startup and after a few specific actions, not on visibility, focus or section change. A desktop window left open overnight is a normal case. When the user comes back the next morning, the Diary shows the new day. The Meals page still highlights yesterday as Today, and `MealDialog` defaults a new plan to `ov.today`, which is yesterday. Log Today's Planned Meals then lists nothing for a meal the user just planned "Today". This is the exact CR-01 symptom, now caused by two refresh times instead of two time zones. 03-05-PLAN line 236 groups this with IN-01, but IN-01 only covers a page that never rolls over. Here one surface rolls over and the other does not, and that is how the wrong day gets stored.

**Fix:** Update `ov.today` on the same event the diary uses, in `App.svelte`. Keep it to the day only so the full `refresh()` does not run:

```svelte
<svelte:document onvisibilitychange={() => { if (document.visibilityState === 'visible' && ov) api.overview().then((o) => (ov = o), (e) => fail(String(e))); }} />
```

The alternative is to drop `Overview.today` and have App.svelte compute the day number from `api.localDay()` on the same trigger. The `MealsPage` `anchor` is initialised once (`MealsPage.svelte:28`), so it does not need to change.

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
