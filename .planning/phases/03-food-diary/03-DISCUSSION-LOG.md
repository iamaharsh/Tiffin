# Phase 3: Food Diary - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-11-15
**Phase:** 03-food-diary
**Areas discussed:** Diary page & day nav, Adding food flow, Recipes & planned meals, Edit, undo, copy, complete

---

## Diary page & day nav

| Option | Description | Selected |
|--------|-------------|----------|
| All four stacked | Breakfast to Snacks on one scrolling page | ✓ |
| One meal at a time | Tabs per meal | |
| You decide | | |

| Option | Description | Selected |
|--------|-------------|----------|
| Day bar on top + meal subtotals | Sticky summary bar; subtotal per meal header | ✓ |
| Day totals at the bottom | Receipt-style total row | |
| You decide | | |

| Option | Description | Selected |
|--------|-------------|----------|
| Arrows + Today + calendar | Prev/next, Today button, click date for calendar, Alt+Left/Right | ✓ |
| Week strip | Seven-day row with dots | |
| You decide | | |

**User's choice:** Recommended options for all three.

---

## Adding food flow

| Option | Description | Selected |
|--------|-------------|----------|
| Search dialog | Dialog over the diary reusing Foods search and detail | ✓ |
| Switch to Foods page | Foods page in an "adding to" mode | |
| You decide | | |

| Option | Description | Selected |
|--------|-------------|----------|
| Recent, then frequent | My Foods and recipes mixed in; typing = one ranked search | ✓ |
| Tabs | Recent / Frequent / My Foods / Recipes | |
| You decide | | |

| Option | Description | Selected |
|--------|-------------|----------|
| Stays open | Search cleared, confirmation line, Done/Esc closes | ✓ |
| Closes | Back to the diary after each add | |
| You decide | | |

| Option | Description | Selected |
|--------|-------------|----------|
| Button in the dialog | Calories required, optional P/C/F and label | ✓ |
| Inline row per meal | Quick-add row in each meal | |
| You decide | | |

**User's choice:** Recommended options for all four.

---

## Recipes & planned meals

| Option | Description | Selected |
|--------|-------------|----------|
| Servings, grams when known | Default 1 serving; grams only with known total weight | ✓ |
| Servings only | | |
| You decide | | |

| Option | Description | Selected |
|--------|-------------|----------|
| Log it, show – | Unknown values stay unknown | ✓ |
| Ask to calculate first | Block logging until estimated | |
| You decide | | |

| Option | Description | Selected |
|--------|-------------|----------|
| Review list, then log | Checkbox + servings per planned meal; name-only meals off | ✓ |
| One click, no review | Log all at 1 serving | |
| You decide | | |

**User's choice:** Recommended options for all three.

---

## Edit, undo, copy, complete

| Option | Description | Selected |
|--------|-------------|----------|
| Click opens a small dialog | Amount, unit, meal, Delete | ✓ |
| Inline + drag | | |
| You decide | | |

| Option | Description | Selected |
|--------|-------------|----------|
| Undo bar after each change | About 10 s, Ctrl+Z, batches undo as one | ✓ |
| Undo delete only | | |
| You decide | | |

| Option | Description | Selected |
|--------|-------------|----------|
| Copy adds; complete is a toggle | Copies never replace; complete stays editable | ✓ |
| Copy replaces empty days only | | |
| You decide | | |

| Option | Description | Selected |
|--------|-------------|----------|
| – (unknown) | Unknown fiber makes net carbs unknown (recommended) | |
| Carbs minus known fiber | Missing fiber treated as 0 for net carbs | |
| You decide | | |

**User's choice:** First three recommended. Net carbs: first answered "– (unknown)", then changed at the wrap-up question: "For net carbs calculate even if fiber is unknown."
**Notes:** Recorded as D-16, a deliberate exception to TRK-03 for the net-carbs figure only.

---

## Claude's Discretion

Net-carbs hint when fiber is unknown, recents/frequents count and window, undo window and toast copy, calendar control, where Copy yesterday lives, recipe total-weight derivation, My Food reference by name vs uid.

## Deferred Ideas

None.
