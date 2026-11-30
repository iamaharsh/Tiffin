---
status: partial
phase: 05-scanning-insights-and-release
source: [05-VERIFICATION.md]
started: 2026-11-29T00:00:00Z
updated: 2026-11-30T20:41:00Z
---

## How these were run

Tests 1 to 5: driven by Claude with Playwright against the live web version (Tiffin 0.5.4) in a throwaway
profile on 2026-11-30. Tests 6 and 7: the owner's 15 real photos run through the crate's
`labels::barcode_from_photo` and `labels::from_photo` on 2026-11-29, not through the app's screens.
**Nothing was run in the desktop window.**

## Current Test

Test 8 needs a person at the desktop app.

## Tests

### 1. Home dashboard and Reports tab
expected: Home shows today, planned meals, recent activity, macro goals met, streak, energy chart and weight change; Reports shows eaten, burned, remaining, macros and all nutrients.
result: pass
note: "All Home sections and Reports sections were present. Reports covered finished days only and said so. The figures in the charts were not checked by hand."

### 2. Suggestions that fit what is left
expected: Foods and the person's own recipes that fit today's remaining protein, carbs and fat.
result: pass
note: "Four foods and several recipes, each with its protein, net carbs, fat and kcal."

### 3. Sidebar order and launch page (owner request)
expected: A tab menu with Make Launch Page and a keyboard way to move; the choice survives a restart.
result: pass
note: "Menu: Make Launch Page, Move Up, Move Down, Reset Order. After a reload Tiffin opened on Diary and the moved order held. Long-press drag was not tried."

### 4. Delete All Health Data
expected: A confirmation, then diary, exercise, body and profile gone; recipes, photos, My Foods and settings stay.
result: pass
note: "Focus started on Cancel. Afterwards Body and Diary were empty; a sample recipe and a food saved during the test remained."

### 5. Data sources credits
expected: USDA, Health Canada, Open Food Facts and the Compendium are credited.
result: pass

### 6. Real barcode photos
expected: A photo of a UPC/EAN barcode is read.
result: issue
severity: major
reported: "Two photos (064642021915, 625273052862) were not read at any size or crop; cause not found."
note: "The number read from the other photos was not recorded."

### 7. Real nutrition-label photos
expected: A label photo becomes a correct draft food.
result: issue
severity: major
reported: "Fixed and released in 0.5.4: borrowed numbers, O read as zero, pink salt, percentages taken as amounts, salt read as sodium, page data, garbled accents. Still open: a ghee label reads as garbage; a bread serving (2 slices, 75 g) is lost; one serving name is junk; Windows reads some accents wrongly."

### 8. Scanning in the running app
expected: Pick or drop a barcode or label photo; look up; choose an amount; add to a meal; the not-found chain (database, barcode, label photo, manual); a product scanned before works offline.
result: pending

## Summary

total: 8
passed: 5
issues: 2
pending: 1
skipped: 0
blocked: 0
