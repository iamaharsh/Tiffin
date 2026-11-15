---
status: testing
phase: 02-tracker-data-and-food-database
source: [02-VERIFICATION.md]
started: 2026-11-15T14:45:21Z
updated: 2026-11-15T14:45:21Z
---

## Current Test

number: 1
name: 02-08 recipe page, on a --data-dir copy: open a recipe with 'chicken breast' (fiber and sugar blank in the database)
expected: |
  Fiber and Sugar show a dash (screen reader hears 'not reported') with no unit after it; Calories, Protein, Carbs, Fat, Sodium show numbers; the macro bar is drawn when protein, carbs and fat are all known and left out when one is unknown. Then Edit, clear Fiber, Save: Fiber shows a dash (saved as unknown, not 0). Use Calculated restores the estimate
awaiting: user response

## Tests

### 1. 02-08 recipe page, on a --data-dir copy: open a recipe with 'chicken breast' (fiber and sugar blank in the database)
expected: Fiber and Sugar show a dash (screen reader hears 'not reported') with no unit after it; Calories, Protein, Carbs, Fat, Sodium show numbers; the macro bar is drawn when protein, carbs and fat are all known and left out when one is unknown. Then Edit, clear Fiber, Save: Fiber shows a dash (saved as unknown, not 0). Use Calculated restores the estimate
result: [pending]

### 2. Foods page, live search: type 'chiken brest', press Enter, type 150
expected: Plain chicken breast opens, Amount is focused and selected, kcal and macros show, unknown values show a dash
result: [pending]

### 3. Search Online with 'greek yogurt' (button and Ctrl+Enter), with no network traffic while typing
expected: Open Food Facts rows join with the Open Food Facts tag and the status says how many were added. First live check of the response shape and of the 8 per minute limit
result: [pending]

### 4. Press Search Online nine times in a minute, then turn the network off and press it again
expected: Ninth press shows 'Online search ready in N s' counting down, keeps focus and is not read out each second. Offline shows the amber 'Online results unavailable' line and local results stay
result: [pending]

### 5. Change the unit from g to oz and cup, press Use grams, flip Metric / US
expected: Weight stays the same, the amount is the crate's rounded value, and the switch only reorders the list (includes the WR-05 fix)
result: [pending]

### 6. Windows 720, 900 and 1180 px, light and dark
expected: Below 1100 px the detail opens as a dialog and focus returns to the row. At 1180 px it is the side panel. The Search Online button and results column are not squeezed (UI review flagged the 1100 px breakpoint ignoring the 244 px sidebar)
result: [pending]

### 7. Foods, empty box, Add a Food, Save Food with nothing typed; then Name 'Test whey', serving 31 g, Calories 120, save
expected: Focus lands on Name with 'Give this food a name.'; the saved food appears in search tagged My Food with a dash for every blank nutrient. Use --data-dir on a copy
result: [pending]

### 8. Edit a My Food, type in Protein, press Esc; Delete Food; save a second food with the same name
expected: 'Discard changes?' opens with Keep Editing focused; delete confirmation text shows; a second food with an existing name is refused (CR-01 fix)
result: [pending]

### 9. Open a food, change the amount to a long decimal and check kcal against the typed amount
expected: Calories come from the amount as typed, not the rounded amount (CR-02 fix)
result: [pending]

### 10. Settings: Back Up Now with a diary month present, then Restore the backup and an older backup without a diary, on a copy of the data folder
expected: Restore dialog shows Recipes only (preselected) and Everything only for a backup with a diary; an older backup shows the single confirm with the 'made before the food diary existed' line; rows show 'diary included'; the sync tab says 'Stays on this PC'. After Everything, journal\\history\\restore-<stamp> holds the old files. A failed library save leaves the diary alone (WR-04 fix)
result: [pending]

### 11. 'Getting the food list ready...' line (needs a slow first search) and the Retry Search error block
expected: Both show as the contract says; these two plan truths are tagged verification: backstop, so they need a human
result: [pending]

### 12. Install and shortcut (STATE.md pending todo, T-02-32): uninstall the old Tauri build, build and install the new one, repoint the shortcut before the new build opens the real data folder
expected: No pre-Phase-1 exe can open the real format-2 library (CONTEXT D-16). The pre-Phase-1 exe has no newer-format guard and would re-save the library with every unknown recipe and My Food value written as 0. The real library.json is still format 1 today
result: [pending]

## Summary

total: 12
passed: 0
issues: 0
pending: 12
skipped: 0
blocked: 0

## Gaps
