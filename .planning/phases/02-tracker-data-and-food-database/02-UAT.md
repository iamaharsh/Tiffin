---
status: resolved
phase: 02-tracker-data-and-food-database
source: [02-VERIFICATION.md]
started: 2026-11-15T14:45:21Z
updated: 2026-11-17T08:13:56Z
---

## Current Test

[testing complete]

## Tests

### 1. 02-08 recipe page, on a --data-dir copy: open a recipe with 'chicken breast' (fiber and sugar blank in the database)
expected: Fiber and Sugar show a dash (screen reader hears 'not reported') with no unit after it; Calories, Protein, Carbs, Fat, Sodium show numbers; the macro bar is drawn when protein, carbs and fat are all known and left out when one is unknown. Then Edit, clear Fiber, Save: Fiber shows a dash (saved as unknown, not 0). Use Calculated restores the estimate
result: pass

### 2. Foods page, live search: type 'chiken brest', press Enter, type 150
expected: Plain chicken breast opens, Amount is focused and selected, kcal and macros show, unknown values show a dash
result: pass

### 3. Search Online with 'greek yogurt' (button and Ctrl+Enter), with no network traffic while typing
expected: Open Food Facts rows join with the Open Food Facts tag and the status says how many were added. First live check of the response shape and of the 8 per minute limit
result: pass

### 4. Press Search Online nine times in a minute, then turn the network off and press it again
expected: Ninth press shows 'Online search ready in N s' counting down, keeps focus and is not read out each second. Offline shows the amber 'Online results unavailable' line and local results stay
result: pass

### 5. Change the unit from g to oz and cup, press Use grams, flip Metric / US
expected: Weight stays the same, the amount is the crate's rounded value, and the switch only reorders the list (includes the WR-05 fix)
result: pass

### 6. Windows 720, 900 and 1180 px, light and dark
expected: Below 1100 px the detail opens as a dialog and focus returns to the row. At 1180 px it is the side panel. The Search Online button and results column are not squeezed (UI review flagged the 1100 px breakpoint ignoring the 244 px sidebar)
result: pass

### 7. Foods, empty box, Add a Food, Save Food with nothing typed; then Name 'Test whey', serving 31 g, Calories 120, save
expected: Focus lands on Name with 'Give this food a name.'; the saved food appears in search tagged My Food with a dash for every blank nutrient. Use --data-dir on a copy
result: pass

### 8. Edit a My Food, type in Protein, press Esc; Delete Food; save a second food with the same name
expected: 'Discard changes?' opens with Keep Editing focused; delete confirmation text shows; a second food with an existing name is refused (CR-01 fix)
result: issue
reported: "have it give a warning that can't add the same type of food that already exists"
severity: minor

### 9. Open a food, change the amount to a long decimal and check kcal against the typed amount
expected: Calories come from the amount as typed, not the rounded amount (CR-02 fix)
result: pass

### 10. Settings: Back Up Now with a diary month present, then Restore the backup and an older backup without a diary, on a copy of the data folder
expected: Restore dialog shows Recipes only (preselected) and Everything only for a backup with a diary; an older backup shows the single confirm with the 'made before the food diary existed' line; rows show 'diary included'; the sync tab says 'Stays on this PC'. After Everything, journal\\history\\restore-<stamp> holds the old files. A failed library save leaves the diary alone (WR-04 fix)
result: pass

### 11. 'Getting the food list ready...' line (needs a slow first search) and the Retry Search error block
expected: Both show as the contract says; these two plan truths are tagged verification: backstop, so they need a human
result: issue
reported: "everytime the app is opening it is transparent as it loads"
severity: cosmetic

### 12. Install and shortcut (STATE.md pending todo, T-02-32): uninstall the old Tauri build, build and install the new one, repoint the shortcut before the new build opens the real data folder
expected: No pre-Phase-1 exe can open the real format-2 library (CONTEXT D-16). The pre-Phase-1 exe has no newer-format guard and would re-save the library with every unknown recipe and My Food value written as 0. The real library.json is still format 1 today
result: pass

## Summary

total: 12
passed: 10
issues: 2
pending: 0
skipped: 0
blocked: 0

## Gaps

- truth: "Saving a second My Food with a name that already exists is refused with a visible warning in the form, next to Name"
  status: resolved
  resolved_by: 02.1-01-PLAN.md (phase 02.1, FIX-01/FIX-02)
  resolved_at: 2026-11-17
  reason: "User reported: have it give a warning that can't add the same type of food that already exists"
  severity: minor
  test: 8
  root_cause: "The same-name refusal is real (nutrition::check_my_food_name, run inside mutate in save_my_food) but it comes back as a rejected saveMyFood call; FoodForm.svelte save() sends it to onerror (page notice) instead of showing it under Name like the crate's other problems, and foodPreview does not check names, so the form gives no in-place warning"
  artifacts:
    - path: "desktop/src/lib/FoodForm.svelte"
      issue: "save() catch sends the duplicate-name error to onerror, not to the Name field"
    - path: "app/src/nutrition.rs"
      issue: "check_my_food_name (line 1028) is only called from save_my_food, not from the preview"
  missing:
    - "Show the duplicate-name message under Name (aria-invalid, focus Name) when Save Food is pressed, e.g. run check_my_food_name in the food_preview command and return it as a name problem"
  debug_session: ""

- gap_id: G-02-11
  truth: "The window shows an opaque background from the first frame while the app loads (no see-through window on launch)"
  status: resolved
  resolved_by: 02.1-01-PLAN.md (phase 02.1, FIX-01/FIX-02)
  resolved_at: 2026-11-17
  reason: "User reported: everytime the app is opening it is transparent as it loads"
  severity: cosmetic
  test: 11
  root_cause: "tauri.conf.json makes the main window transparent (for Mica) and visible at once; Mica is only applied when main.ts calls the mica command after the page script loads, so until then the window has no backdrop and no painted page"
  artifacts:
    - path: "desktop/src-tauri/tauri.conf.json"
      issue: "window is transparent: true with no visible: false, so it shows before anything is drawn"
    - path: "desktop/src/main.ts"
      issue: "mica is applied from the page, after load"
  missing:
    - "Create the window hidden (visible: false), apply Mica in Rust setup, and show the window once the page has mounted (main.ts calls show after mount, with a fallback show so a page error never leaves it hidden)"
  debug_session: ""
