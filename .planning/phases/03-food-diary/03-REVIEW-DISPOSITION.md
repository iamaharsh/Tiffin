---
phase: 03
review: 03-REVIEW.md
titles: json
findings:
  - id: CR-01
    severity: critical
    disposition: fixed
    title: "Diary \"today\" is the local day, but planned meals are keyed on the UTC day, so \"Log Today's Planned Meals\" shows the wrong day's plan for hours every day"
  - id: WR-01
    severity: warning
    disposition: open
    title: "Renaming a My Food whose old name contains a comma loses its diary history"
  - id: WR-02
    severity: warning
    disposition: open
    title: "Undo applies the returned view without checking that the viewed day is still the day it was requested for"
  - id: WR-03
    severity: warning
    disposition: open
    title: "The read-back guard cannot see a non-finite `Option<f32>`, and amounts have no upper bound"
  - id: WR-04
    severity: warning
    disposition: open
    title: "A planned meal can be offered as loggable and then refuse the whole batch"
  - id: WR-05
    severity: warning
    disposition: open
    title: "Groceries \"Add from the Meal Plan\" ranges still use the UTC day, so they now disagree with the planner's Today"
  - id: WR-06
    severity: warning
    disposition: open
    title: "The planner's Today and the diary's today refresh at different times, so CR-01's mismatch returns after local midnight"
  - id: IN-01
    severity: info
    disposition: open
    title: "The page's idea of \"today\" does not roll over at midnight"
  - id: IN-02
    severity: info
    disposition: open
    title: "Recipes in the Add Food search get the My Food estimator-pick bonus"
  - id: IN-03
    severity: info
    disposition: open
    title: "Log Today's Planned Meals pre-ticks everything every time it opens"
  - id: IN-04
    severity: info
    disposition: open
    title: "A My Food diary entry is identified by name, so a later food with an old name takes over its history"
  - id: IN-05
    severity: info
    disposition: open
    title: "FoodDetail changes `unit` before the converted amount arrives"
  - id: IN-06
    severity: info
    disposition: open
    title: "After one edit, an entry cannot go back to the unit it was logged in"
  - id: IN-07
    severity: info
    disposition: open
    title: "`Logged` and `Changed` are identical structs"
open: 13
total: 14
recorded: 2026-11-17T16:36:11.662Z
---

# Phase 03: Code Review Disposition

| Finding | Severity | Disposition | Source |
|---------|----------|-------------|--------|
| CR-01 | critical | fixed | 03-05 |
| WR-01 | warning | open | - |
| WR-02 | warning | open | - |
| WR-03 | warning | open | - |
| WR-04 | warning | open | - |
| WR-05 | warning | open | - |
| WR-06 | warning | open | - |
| IN-01 | info | open | - |
| IN-02 | info | open | - |
| IN-03 | info | open | - |
| IN-04 | info | open | - |
| IN-05 | info | open | - |
| IN-06 | info | open | - |
| IN-07 | info | open | - |

Dispositions: `open` (recorded, not yet triaged), `fixed`, `skipped`, `deferred`.
Set `deferred` by hand and put the reason in the Source cell; both are preserved. A `|` in the reason is kept as prose and escaped on the next run.
Re-running the gate keeps every row it can. A row the current review no longer reports is kept and its Source cell flagged, so a finding does not leave this record silently. ONE exception: when a finding id is REUSED by a different finding, the earlier decision cannot keep a row — the id is taken — and it is dropped. A RECORDED decision (anything but `open`) is named on the console when that happens; a row still at `open` is replaced silently, because `open` records no decision to lose.
