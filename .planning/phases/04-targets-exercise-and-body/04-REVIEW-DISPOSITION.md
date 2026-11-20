---
phase: 04
review: 04-REVIEW.md
titles: json
findings:
  - id: CR-01
    severity: critical
    disposition: open
    title: "The Targets page shows a recomputed calorie target, not the one in force, and any save silently re-bases it"
  - id: WR-01
    severity: warning
    disposition: open
    title: "A Maintain or Gain target below the floor shows one number on Targets and another on the Diary"
  - id: WR-02
    severity: warning
    disposition: open
    title: "Log Measurement keeps \"Save Anyway\" when the date or measure changes after the confirm question"
  - id: WR-03
    severity: warning
    disposition: open
    title: "The Body page's \"today\" is fixed at mount and goes stale past midnight"
  - id: WR-04
    severity: warning
    disposition: open
    title: "Clearing the weekly rate box is ignored without any message"
  - id: IN-01
    severity: info
    disposition: open
    title: "Diary \"Remaining\" prints no thousands separator while the formula line and Targets do"
  - id: IN-02
    severity: info
    disposition: open
    title: "Body table header renders \"WEIGHTkg\""
  - id: IN-03
    severity: info
    disposition: open
    title: "The macro-mode select clips \"Percent of calories\" at 1180 px"
  - id: IN-04
    severity: info
    disposition: open
    title: "`accept_update` has an unused `_now` parameter"
  - id: IN-05
    severity: info
    disposition: open
    title: "The scripted checks are not wired into `npm run check`, and a types package sits in `dependencies`"
  - id: IN-06
    severity: info
    disposition: open
    title: "The full Compendium table is committed while permission to embed is still \"reply pending\""
  - id: IN-07
    severity: info
    disposition: open
    title: "`goals.rs` is about 1,430 lines of production code in one file"
  - id: IN-08
    severity: info
    disposition: open
    title: "Edit Exercise refuses durations under one minute that the crate accepts"
  - id: IN-09
    severity: info
    disposition: open
    title: "The forecast says \"Not enough data yet.\" when the trend is moving away from the goal"
open: 14
total: 14
recorded: 2026-11-20T11:18:47.628Z
---

# Phase 04: Code Review Disposition

| Finding | Severity | Disposition | Source |
|---------|----------|-------------|--------|
| CR-01 | critical | open | - |
| WR-01 | warning | open | - |
| WR-02 | warning | open | - |
| WR-03 | warning | open | - |
| WR-04 | warning | open | - |
| IN-01 | info | open | - |
| IN-02 | info | open | - |
| IN-03 | info | open | - |
| IN-04 | info | open | - |
| IN-05 | info | open | - |
| IN-06 | info | open | - |
| IN-07 | info | open | - |
| IN-08 | info | open | - |
| IN-09 | info | open | - |

Dispositions: `open` (recorded, not yet triaged), `fixed`, `skipped`, `deferred`.
Set `deferred` by hand and put the reason in the Source cell; both are preserved. A `|` in the reason is kept as prose and escaped on the next run.
Re-running the gate keeps every row it can. A row the current review no longer reports is kept and its Source cell flagged, so a finding does not leave this record silently. ONE exception: when a finding id is REUSED by a different finding, the earlier decision cannot keep a row — the id is taken — and it is dropped. A RECORDED decision (anything but `open`) is named on the console when that happens; a row still at `open` is replaced silently, because `open` records no decision to lose.
