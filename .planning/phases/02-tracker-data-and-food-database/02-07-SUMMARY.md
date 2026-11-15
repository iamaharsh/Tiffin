---
phase: 02-tracker-data-and-food-database
plan: 07
subsystem: foods-ui
tags: [svelte, my-foods, food-form, validation, ui-review]
requires: [02-04, 02-05, 02-06]
provides:
  - FoodForm.svelte (the My Food form on the Foods page)
  - save_my_food runs the crate's foods::check_food before mutate
  - Save to My Foods and Edit Food actions, Add a Food in the empty and no-match states
  - Settings without My Foods
affects: [02-08, Phase 3 diary add-food dialog]
tech-stack:
  added: []
  patterns:
    - the form shows the crate's answer (api.foodPreview: problem, per-100 g, two warnings) and keeps no copy of the rules
    - a blank number box is a missing key in the JSON, never 0
key-files:
  created:
    - desktop/src/lib/FoodForm.svelte
  modified:
    - desktop/src/lib/FoodsPage.svelte
    - desktop/src/lib/FoodSearch.svelte
    - desktop/src/lib/api.ts
    - desktop/src-tauri/src/settings.rs
    - desktop/src/lib/SettingsPage.svelte
    - desktop/src/App.svelte
    - desktop/README.md
key-decisions:
  - "save_my_food runs recipe_box::foods::check_food first and returns its sentence, so the command refuses what the form would; the shell holds no rule."
  - "Save to My Foods saves at once only when the draft is ready and no My Food already has that name; otherwise the prefilled form opens, because nutrition::save_my_food replaces a same-name food."
  - "FoodsPage takes an onchanged prop (App passes refresh) because saving or deleting a food re-estimates recipes."
metrics:
  duration: 18 min
  completed: 2026-11-15
status: complete
actuals:
  tokens: 9900   # chars/4 over the desktop diff
  tasks: 3
  commits: 3
plan_head_before: e61675da105b821fb4ccae574da87c006e47be7c
plan_head_after: df4d2ccc56dee04a513c374e9e9dd0497790ba86
requirements-completed: [FOOD-05, FOOD-02, TRK-03]
coverage:
  - id: D1
    description: "A custom food is added on the Foods page with blanks kept unknown and found afterwards in search as a My Food"
    requirement: FOOD-05
    verification:
      - kind: command
        ref: "cargo test foods::tests::my_food_check_names_the_field (crate rules); npm --prefix desktop run check (0 errors, 0 warnings)"
        status: pass
    human_judgment: true
    rationale: "Typing a food and finding it again in the running app was not done (app not launched)."
  - id: D2
    description: "save_my_food refuses what foods::check_food refuses; no copy of the rules in the shell or the form"
    requirement: FOOD-05
    verification:
      - kind: grep
        ref: "check_food runs before mutate in save_my_food; 0 'fn check_food' in settings.rs; 0 section 6 sentences in FoodForm"
        status: pass
    human_judgment: false
  - id: D3
    description: "Settings has no My Foods tab, pane, editor or state"
    requirement: FOOD-05
    verification:
      - kind: grep
        ref: "0 matches for editFood|blankFood|nFields|My Foods in SettingsPage.svelte; 'foods' gone from App settingsTab"
        status: pass
    human_judgment: false
  - id: D4
    description: "Online result saved to My Foods directly or through the prefilled form; Edit Food; Delete Food confirm; Discard changes question"
    requirement: FOOD-02
    verification:
      - kind: grep
        ref: "onlineFoodDraft in FoodsPage; 'Discard changes?' and \"This can't be undone.\" in FoodForm"
        status: pass
    human_judgment: true
    rationale: "Focus movement, dialog stacking and the toast action are visual; listed under Not checked."
  - id: D5
    description: "Unknown stays unknown: blank boxes are absent keys, existing 0 stays 0, no box seeded with 0"
    requirement: TRK-03
    verification:
      - kind: grep
        ref: "0 'calories: 0|protein_g: 0' in FoodForm; payload() keeps only typeof number"
        status: pass
    human_judgment: false
  - id: D6
    description: "Finishing UI review by both reviewers, merged, serious and accessibility findings fixed"
    verification:
      - kind: command
        ref: "impeccable detect on the five files: no findings; web-design-guidelines read against the source; npm run check and build clean; both crates' tests pass"
        status: pass
    human_judgment: true
    rationale: "Keyboard flow, focus and contrast in the running webview are what the fixes change; not run."
---

# Phase 2 Plan 07: My Foods on the Foods page Summary

The My Food form moved from Settings to the Foods page and was extended (blanks stay unknown, optional piece, the crate's required-field answer shown under the box it names, live per-100 g line, two non-blocking warnings, discard and delete questions). The save command runs the same crate check, online results can be saved as My Foods, and Settings no longer has My Foods.

## What was built

- **Form (`FoodForm.svelte`).** A `Dialog wide` with the moved "Fill in from a product link or barcode" and "Read a Label Photo…" block, name and other names, serving name, serving weight (required), volume, piece name and weight, then the seven nutrient boxes (Calories required). Draft numbers are `number | null | undefined` and are never seeded with 0; `payload()` leaves a blank box out of the JSON. Save Food is always enabled: it asks `api.foodPreview` first, and when the crate names a problem it keeps the form open, focuses that box (inputs carry the crate's field ids as `name`), and sets `aria-invalid` and `aria-describedby` to a `--warn` line under it. After the first press each later preview answer updates or clears that message. The page holds no section 6 sentence and no required-field test.
- **Preview.** Every input sends the same payload to `api.foodPreview` behind a `seq` guard; the line "Works out to {kcal} kcal per 100 g · P · C · F" (or the fallback line) and the two warnings come from the crate. No rounding or arithmetic in the page.
- **Command.** `save_my_food` runs `recipe_box::foods::check_food(&food)` before `mutate` and returns its message; the old name-only check is gone.
- **Close and delete.** Esc or the backdrop with changes asks "Discard changes?" (Keep Editing first, so it has default focus); Discard Changes in the form closes at once. In edit mode, Delete Food opens the section 4 confirmation (Keep Food, Delete Food danger).
- **Foods page.** `FoodsPage` hosts the form. Empty search: "Look up any food" with an Add a Food primary button, or the My Foods heading with its count and the button in the heading row. No matches: ghost action Add “{query}” as a Food opens the form with the name filled in. Detail actions: Save to My Foods on online results, Edit Food on My Foods. After a save or delete the search is refreshed, the open detail is read again (`gen` key) or closed, and `onchanged` reloads the rest of the app.
- **Settings.** The tab, pane, editor dialog, state, helpers and their styles are gone; `'foods'` is out of `settingsTab`. README updated.

## Verification

- `cargo test foods::tests::my_food_check_names_the_field`: ok.
- `cargo test -j 2 --all-targets` in `app/` (127 passed, 2 ignored) and `desktop/src-tauri/` (30 passed): ok, run after the last commit.
- `npm --prefix desktop run check`: 123 files, 0 errors, 0 warnings. `npm --prefix desktop run build`: succeeds.
- Acceptance greps all met: check_food before mutate (1), `fn check_food` in the shell (0), section 6 sentences in the form (0), settings My Foods leftovers (0), `calories: 0` (0), hex colours in the four Food components (0), `offSearch` in an `$effect` (0), `Math.round|toFixed|*100|>900` in the form (0), and every string the criteria name present.

## Deviations from Plan

**1. [Rule 2 - Data safety] Save to My Foods does not overwrite a same-name food**
- **Found during:** Task 2
- **Issue:** `nutrition::save_my_food` replaces a My Food with the same name, so a direct save of an online product could silently overwrite the person's own food.
- **Fix:** `saveOnline` lists My Foods first; if the name is taken it opens the prefilled form instead of saving directly.
- **Files:** desktop/src/lib/FoodsPage.svelte. **Commit:** 2b26c47

**2. [Rule 3 - Blocking] `FoodsPage` gets an `onchanged` prop; `blankFood` lives in api.ts**
- Saving or deleting a food re-estimates recipes, so App must reload (Settings did this through `onchanged`). The blank food factory is in `api.ts` because the host and the form both need it. App.svelte passes `onchanged={refresh}`. **Commit:** 5f0a19d

**3. [Rule 3 - Structure] `FoodSearch.refresh(closeDetail?)` re-reads the open food**
- After an edit the open detail would have shown the old numbers, and after a delete it pointed at a food that is gone. **Commit:** 2b26c47

**4. [Rule 2 - Accessibility] Review fixes** (see table): form fields scroll with the buttons pinned, the invalid ring no longer hides the focus ring, restore buttons are named by row, number boxes have `autocomplete="off"`. **Commit:** df4d2cc

**5. [Process] The inline review.** `/impeccable critique` asks for two isolated sub-agents; no sub-agent tool was available, so the critique half was done inline by me from the source and the web-design-guidelines rules were applied by reading the fetched rule list. The detector found nothing. Nothing was seen in a running window.

**Total deviations:** 5 (2 Rule 2, 2 Rule 3, 1 process). **Impact:** none on scope.

## UI review

Reviewers: web-design-guidelines (WDG), Impeccable audit and critique (IMP). Scope: the Foods page, search, detail and form, and the Settings restore dialog, diary label, Backup and History copy and Sync note. The Impeccable detector returned no findings.

| # | Finding | file:line | Severity | Reviewer | Result |
|---|---------|-----------|----------|----------|--------|
| 1 | Form is 13 fields in a dialog that scrolls as a whole; on a short window (520 px minimum) Save Food scrolls out of view | FoodForm.svelte:142, 255 | High | IMP (critique) | fixed: fields scroll in `.scroll`, buttons stay pinned |
| 2 | The warn ring on an invalid box could replace the focus ring on the box that was just focused | FoodForm.svelte:256 | High (a11y) | both | fixed: `:not(:focus)` |
| 3 | Every Restore / Roll Back button reads the same to a screen reader | SettingsPage.svelte:258 | Medium (a11y) | both | fixed: `aria-label` with the row's date |
| 4 | Number boxes lacked `autocomplete="off"` | FoodForm.svelte:169-199 | Low | WDG | fixed |
| 5 | Validation message is not a live region; a message that moves to another box after the first press is not announced | FoodForm.svelte:137 | Medium | WDG | listed |
| 6 | After saving from the empty-state Add a Food button the button is removed, so focus falls to the page | FoodSearch.svelte:220 | Medium | IMP | listed |
| 7 | `--focus` (45% teal) is under 3:1 against light surfaces | app.css:34 | Medium | IMP | listed (global token, not a line this phase changed) |
| 8 | Search Online button has a 212 px minimum width; may crowd the bar at 720 px | FoodSearch.svelte:310 | Medium | IMP | listed (needs the running app) |
| 9 | Save Food shows no progress while the request runs | FoodForm.svelte:80 | Low | WDG | listed (local call, fast) |
| 10 | Buttons are 34 px tall, under 44 px | FoodSearch.svelte:219, FoodsPage `.act`, Dialog | Low | both | listed (pointer-first desktop app, matches every other button) |
| 11 | Hard-coded `#fff` in `.tab.sel`, `.btn.primary`, `.done .n` | SettingsPage.svelte:303, 305, 339, 355 | Low | IMP | listed (older lines) |
| 12 | Repeated inline `style="margin:0;color:var(--ink)"` in the restore dialog | SettingsPage.svelte:271, 278, 282 | Low | IMP | listed |
| 13 | Placeholder `–` does not end with an ellipsis or give an example | FoodForm.svelte:199 | Low | WDG | rejected for UI-SPEC section 6 and TRK-03 (unknown is shown as the dash) |
| 14 | The "Everything" restore button is teal, not red, though it replaces the diary | SettingsPage.svelte:268-285 | Medium | IMP (critique) | rejected for UI-SPEC section 7 (reversible through the kept diary copy) |

No finding touched D-01, D-14, D-15 or the no-typing-online rule.

## Not checked

The app was not launched (low-memory machine). For the end-of-phase check, keyboard only (Tab, arrows, Enter, Esc), light and dark, at 720 px and 1180 px:

- Foods, empty box, press Add a Food, press Save Food with nothing typed: focus lands on Name and "Give this food a name." shows under it. Fill Name "Test whey", Serving weight 31, Calories 120, leave the rest blank, Save Food: it shows in search tagged My Food with "–" for every blank nutrient. Do this on a copy of the data folder (`--data-dir`).
- Open it, Edit Food, type in Protein, press Esc: "Discard changes?" opens with Keep Editing focused. Discard Changes in the form closes without asking. Delete Food shows the confirmation text.
- Search a branded product, Search Online, open an online result, Save to My Foods: toast with an Edit action, or the prefilled form when calories are missing or a My Food has that name.
- Type "zzqx": the ghost action Add “zzqx” as a Food opens the form with that name.
- The form at the shortest window height (520 px): fields scroll, Save Food and Discard Changes stay visible, focus rings are not clipped at the edge of the scroll area.
- Settings has no My Foods tab; the restore dialog and the Restore buttons read correctly in a screen reader.
- The listed review findings 5-12 above.

## Known Stubs

None.

## Threat Flags

None. `save_my_food` now enforces the crate's rule for every caller (T-02-23); blank boxes are absent keys, never 0 (T-02-24); no review fix touched a locked rule (T-02-25).

## Self-Check: PASSED

- desktop/src/lib/FoodForm.svelte: found
- commits 5f0a19d, 2b26c47, df4d2cc: in history
