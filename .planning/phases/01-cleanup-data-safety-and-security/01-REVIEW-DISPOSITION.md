---
phase: 01
review: 01-REVIEW.md
titles: json
findings:
  - id: CR-01
    severity: critical
    disposition: open
    title: "Restoring a backup or snapshot from a newer build strips its newer data, then locks the library read-only on the next start"
  - id: WR-01
    severity: warning
    disposition: open
    title: "`start_empty` can wipe a healthy library with no snapshot"
  - id: WR-02
    severity: warning
    disposition: open
    title: "A refused save over a newer file never sets the lock, so the app keeps accepting edits that cannot be saved"
  - id: WR-03
    severity: warning
    disposition: open
    title: "An unreadable shared sync file is treated as absent and overwritten"
  - id: WR-04
    severity: warning
    disposition: open
    title: "Release builds print nothing for `--self-test` or `--import`, which the README promises"
  - id: WR-05
    severity: warning
    disposition: open
    title: "The shortcut repoint follows whatever exe is running, including dev builds, and runs on every start"
  - id: WR-06
    severity: warning
    disposition: open
    title: "The estimator refresh overwrites saved nutrition even when its safety snapshot failed"
  - id: IN-01
    severity: info
    disposition: open
    title: "A data folder with history but no `library.json` or `.bak` loads the sample library"
  - id: IN-02
    severity: info
    disposition: open
    title: "Restore from a picked file uses a fixed temp file name and never deletes it"
  - id: IN-03
    severity: info
    disposition: open
    title: "`is_local` does not cover address forms that embed IPv4"
  - id: IN-04
    severity: info
    disposition: open
    title: "Leftovers"
open: 11
total: 11
recorded: 2026-11-14T17:07:38.623Z
---

# Phase 01: Code Review Disposition

| Finding | Severity | Disposition | Source |
|---------|----------|-------------|--------|
| CR-01 | critical | open | - |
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

Dispositions: `open` (recorded, not yet triaged), `fixed`, `skipped`, `deferred`.
Set `deferred` by hand and put the reason in the Source cell; both are preserved. A `|` in the reason is kept as prose and escaped on the next run.
Re-running the gate keeps every row it can. A row the current review no longer reports is kept and its Source cell flagged, so a finding does not leave this record silently. ONE exception: when a finding id is REUSED by a different finding, the earlier decision cannot keep a row — the id is taken — and it is dropped. A RECORDED decision (anything but `open`) is named on the console when that happens; a row still at `open` is replaced silently, because `open` records no decision to lose.
