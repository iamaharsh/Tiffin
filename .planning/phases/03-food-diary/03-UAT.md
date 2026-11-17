---
status: testing
phase: 03-food-diary
source: [03-VERIFICATION.md]
started: 2026-11-17T00:00:00Z
updated: 2026-11-17T00:00:00Z
---

## Current Test

number: 1
name: Planner Today versus Diary date west of UTC after UTC midnight (CR-01 closure)
expected: |
  The Meals Today column shows the same date as the Diary date button. The new meal is listed and lands in today's diary under its slot. Earlier planned meals still sit under the dates they showed before. Expected one-time consequence, not a failure: a meal saved on the old UTC 'Today' before the fix shows one column after the new Today and is not listed today; it stays on the Meals page and can be moved.
awaiting: user response

## Tests

### 1. Planner Today versus Diary date west of UTC after UTC midnight (CR-01 closure)
On a --data-dir copy (never %APPDATA%\RecipeBox), set Windows to US Eastern, after 19:00 local. Open Meals, note Today; add a recipe on Today; Diary > More > Log Today's Planned Meals; log it; check a meal planned earlier on a dated column.
expected: The Meals Today column shows the same date as the Diary date button. The new meal is listed and lands in today's diary under its slot. Earlier planned meals still sit under the dates they showed before. Expected one-time consequence, not a failure: a meal saved on the old UTC 'Today' before the fix shows one column after the new Today and is not listed today; it stays on the Meals page and can be moved.
result: [pending]

### 2. Midnight rollover (WR-06)
Leave the app open across local midnight, switch away and back, compare the Diary date with the Meals Today column, and add a recipe to the plan on Today.
expected: Owner decision: whether Meals Today lagging the Diary until the next refresh is acceptable, or WR-06 should be fixed before ship. If it lags, Log Today's Planned Meals will not list the new meal.
result: [pending]

### 3. Add Food loop
Open Diary, Add Food to Lunch, search a database food, a My Food and a recipe, log each; dialog stays open, search clears and refocuses, totals behind update, Done Adding returns focus to that meal's button.
expected: Status line 'Added {name} to Lunch'; sticky bar and meal subtotal update at once; recipe opens at 1 serving; a recipe with no estimate shows the warning and logs with '-'.
result: [pending]

### 4. Delete, Undo and Ctrl+Z
Delete on a focused row, use the toast Undo, repeat with Ctrl+Z, then try Ctrl+Z while typing in a field and with a dialog open. Also: delete, then add a food, then Ctrl+Z (undo slot ends on add).
expected: Same entry returns with the same values; Ctrl+Z is ignored in text fields and while a dialog is open; after an add the Undo toast is replaced by 'Added {name}', Ctrl+Z does nothing and the deleted entry stays deleted.
result: [pending]

### 5. Edit Entry
Change amount, unit and meal on a weighed food, a weightless recipe and a quick add; then change the underlying My Food and recipe nutrition and reopen.
expected: Figures follow the entry's own frozen basis; quick add moved to another meal keeps its portions; changed foods do not change the day.
result: [pending]

### 6. Copy Yesterday, Copy {Meal} to Today, Mark Day Complete
expected: Copies are added beside existing entries; completion check shows beside the date.
result: [pending]

### 7. Light and dark at 720, 900 and 1180 px window widths
expected: Head collapses below a 640 px column with only the totals sticking in a 3 x 2 grid; Add Food dialog stacks below a 680 px body; summary figures never wrap; at 720x520 the dialog body scrolls and the footer stays pinned.
result: [pending]

### 8. An 11:30 pm log in a non-UTC time zone and across a year end
expected: The entry shows on the local calendar day, and the date button never shows the neighbouring day.
result: [pending]

## Summary

total: 8
passed: 0
issues: 0
pending: 8
skipped: 0
blocked: 0

## Gaps
