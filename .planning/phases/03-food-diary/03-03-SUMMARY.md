---
phase: 03-food-diary
plan: 03
subsystem: desktop-ui
tags: [svelte, tauri, diary, add-food, quick-add, ui]
status: complete

requires:
  - phase: 03-food-diary
    provides: 03-01 diary commands (diary_day, log_food, quick_add, quick_add_check, diary_foods) and wire shapes
provides:
  - Diary page (sidebar row, route, sticky summary bar, four meals, day navigation)
  - Add Food dialog (recent and frequent foods, two panes or stacked, keyboard loop) and Quick Add dialog
  - shared global button styles and tokens in app.css
affects: [03-04]

actuals:
  tokens: 14000
  tasks: 3
  commits: 3
plan_head_before: 8d90b49e468d9fc662859f7ce0c0f0f52ca470cb
plan_head_after: 23fbf01517a3c52808ce928e6c8e69a6563400bf

tech-stack:
  added: []
  patterns:
    - "Layout thresholds are container widths: .diary at 640 px (container query), the Add Food body at 680 px (ResizeObserver), never the window"
    - "A dialog that hosts FoodSearch drives it through exported clear(), confirm(text), escape()"

key-files:
  created:
    - desktop/src/lib/DiaryPage.svelte
    - desktop/src/lib/AddFoodDialog.svelte
    - desktop/src/lib/QuickAddDialog.svelte
  modified:
    - desktop/src/App.svelte
    - desktop/src/app.css
    - desktop/src/lib/Sidebar.svelte
    - desktop/src/lib/Dialog.svelte
    - desktop/src/lib/FoodSearch.svelte
    - desktop/src/lib/FoodDetail.svelte
    - desktop/src/lib/api.ts
    - DESIGN.md

key-decisions:
  - "The Esc key and a click outside are separate in Dialog (new optional oncancel prop), so Esc can undo typed text first while a backdrop click closes at once"
  - "Below 640 px the head wrapper becomes display: contents so the summary bar can stay sticky against the tall column (a sticky child cannot leave its short parent)"
  - "api.reason(e) drops a crate message's final period so declared lines that wrap {reason} never end a clause with .."

requirements-completed: [DIARY-01, DIARY-02, DIARY-03, DIARY-04, DIARY-06, DIARY-07, FOOD-03]
---

# Phase 3 Plan 03: Diary page and Add Food dialog Summary

**A Diary section opens on today with four meals and a sticky six-cell summary bar, and one large dialog adds database foods, My Foods, recipes and quick adds with recent and frequent foods ready before typing.**

## What was built

- **DiaryPage.svelte**: state `today`, `day`, `view`, `busy`, `loadError`, `seq`, `adding`; `load()` runs under a `seq` guard on every `day` or `today` change and keeps the old figures (no spinner, `aria-busy`). Date `h1` holds a button that opens a hidden native `<input type="date">` with `showPicker()`; Show Today chip, Alt+Left and Alt+Right, `visibilitychange` re-reads today without moving the viewed day. Summary bar (Calories, Protein, Carbs, Fat, Fiber, Net Carbs) prints crate totals, unknown as an aria-hidden dash plus hidden text and a title. Net Carbs carries the constant hint. Container query at 640 px: only the bar sticks, as 3 x 2, and meal subtotals drop the macro letters. A failed load shows the Couldn't open this day notice with Try Again.
- **AddFoodDialog.svelte** (props `day, today, slot, label, us, onclose, onlogged, onfailed, onerror`): hosts `FoodSearch layout="dialog"`; Add to {Meal} (button and Enter in Amount) logs the chosen amount and unit, the returned view replaces the page view, the search is cleared and refocused and the status line says "Added {name} to {Meal}". A failed add shows the declared line inline with `role="alert"` and the page reloads the day. Footer: Quick Add… on the left, Done Adding on the right. Esc undoes typed text, then a stacked detail, then closes.
- **QuickAddDialog.svelte** (same props, no `us`): Calories required (empty keeps the form open with the field message), Protein, Carbs and Fat blank means unknown, optional Label, the crate's large-figure warning, Back to Search.
- **FoodSearch.svelte**: `layout`, `today`, `onenter` props; dialog layout with Recent and Frequent (kept for the life of the dialog), the no-history line plus My Foods, container-measured panes (320 px detail from a 680 px body, stacked below with Back to Results), exports `clear()`, `confirm(text)`, `escape()`. The only `offSearch` caller is still `searchOnline`. "Showing the best 50" now needs a typed query.
- **FoodDetail.svelte**: actions and Enter get the amount and unit now chosen; `name` prop and "Loading amounts…" while loading; crate `warning` and `note` lines; the Amount input is 14.5 px, weight 600.
- **Dialog.svelte**: `large` size, flex sheet with a scrolling body, optional `oncancel`; button styles moved out. **app.css**: `--tile-diary`, `--on-accent`, `--btn-edge`, global `.btn`, `.btn.primary`, `.btn.danger`, `.btn.ghost`. **api.ts**: `DiaryFoods`, `diaryFoods`, `quickAdd`, `quickAddCheck`, `reason`, `FoodDetail.warning/note`. **DESIGN.md**: `tile-diary`.

## For 03-04

- DiaryPage names to extend: `day`, `today`, `view`, `seq`, `load()`, `adding`, `loadError`. Entry rows are inert `<li class="entry">`; make each a button for Edit Entry. `onnote` is accepted and unused until undo and copy messages land.
- AddFoodDialog and QuickAddDialog props are listed above. `onlogged` replaces the page `view` and bumps `seq`.

## `.btn` users after the move to app.css

None needed a fix. Components with their own scoped `.btn` (ImportPage, RecipeEditor, ReviewPage, SettingsPage) keep it; every other `class="btn"` sits inside a Dialog actions snippet or dialog body. One visible difference: SettingsPage's "Roll Back Library?" confirm now uses SettingsPage's own local button rules (same height and radius, no 84 px min-width) because the sheet's higher-specificity rule is gone. Buttons everywhere are now weight 600 and 14.5 px, as the UI-SPEC asks. Not checked in a running window.

## Deviations from Plan

**1. [Rule 3 - Blocking] Dialog gained an optional `oncancel` prop.** Without it Esc and a backdrop click both call `onclose`, so a click outside would have cleared typed text instead of closing (plan: backdrop and Done Adding close directly). Files: `Dialog.svelte`, `AddFoodDialog.svelte`.

**2. [Rule 1 - Bug] The summary bar could not stay sticky below 640 px if it stayed inside a static wrapper** (a sticky element cannot leave its parent). The narrow layout sets the head wrapper to `display: contents` instead of `position: static`.

**3. [Rule 3 - Blocking] `api.reason` added in Task 1** (the plan lists api.ts in Task 2) because the inline write error needed it first.

**4. [Copy] "restart Tiffin" instead of "restart Recipe Box"** in the load-error notice, to match FoodSearch's existing Phase 2 line and the current app name. One word; the rest of the declared line is as written.

**5. [Spec] `.diary` max-width is 904 px** so the content column is 840 px; a plain 840 px would have made the 640 px container threshold measure 776 px.

## Verification

- `npm run check` 0 errors and 0 warnings after each task; `npm run build` succeeds. All grep gates in the three tasks print their expected counts (including the three guard mutations at 0).
- Rust was not touched, so the cargo guard was not re-run.
- The three human checks (live Add Food loop and focus return, Enter loop and container panes in light and dark at 720, 900 and 1180 px, Quick Add, date picker, time zones, midnight, failed load) were NOT run: no window was driven in this session. They are for the end-of-phase UAT, each on a `--data-dir` copy.

## Known Stubs

None. Entry rows are intentionally not interactive until 03-04.

## Threat Flags

None. Names and labels are interpolated as text, no raw HTML tag in the new files, the dialog searches through `diary_foods` (local), `searchOnline` stays the single `offSearch` caller, and every command gets `api.localDay()`.

## Self-Check: PASSED

- Files present: DiaryPage.svelte, AddFoodDialog.svelte, QuickAddDialog.svelte.
- Commits present: 7d55b11, 2850655, 23fbf01.
