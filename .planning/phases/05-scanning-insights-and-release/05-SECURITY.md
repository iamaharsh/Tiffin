---
phase: "05"
slug: "scanning-insights-and-release"
status: verified
threats_open: 0
asvs_level: 1
block_on: high
created: "2026-11-30"
written: after the phase; no register was written at plan time
---

# Phase 05 — Security

> Per-phase security contract: threat register, accepted risks, and audit trail.

Phase 5 was built without plan files, so no risk list was written beforehand. This one was written on
2026-11-30 from the phase's success criteria and the code as it is now. It is a check of the promises the
phase made, not a fresh penetration test, and nobody independent reviewed it.

---

## Trust Boundaries

| Boundary | Description | Data Crossing |
|----------|-------------|---------------|
| Photo → decoder and OCR | A chosen or dropped picture is untrusted input | Image bytes, a file path |
| App → Open Food Facts | The only outgoing request this phase adds | Barcode or search text, contact e-mail |
| Delete All Health Data → disk | Removes the journal and the diary part of backups | Health data (data-safety critical) |

---

## Threat Register

| Threat ID | Category | Component | Severity | Disposition | Evidence found | Status |
|-----------|----------|-----------|----------|-------------|----------------|--------|
| T-05-01 | Denial of service | a huge or hostile picture | medium | mitigate | decoder memory is reserved against the `image` crate's default limits (`labels.rs:568`) | closed |
| T-05-02 | Elevation of privilege | picture path reaching PowerShell OCR | high | mitigate | the path travels in `RECIPEBOX_OCR_IMAGE`, never in the script (`labels.rs:596,627`); test at `labels.rs:1035` | closed |
| T-05-03 | Tampering | a misread or typed barcode | medium | mitigate | check digit verified before any lookup (`foods/off.rs:111,156`) | closed |
| T-05-04 | Tampering | wrong online or OCR values saved unseen | medium | mitigate | label and online values open as an editable draft, with values to check marked (commits 28d1f90, 8e6f769); nothing is saved without Save | closed |
| T-05-05 | Information disclosure | online lookups sending more than needed | high | mitigate | tests `a_search_sends_only_the_text_and_the_contact`, `a_barcode_lookup_sends_only_the_code_and_the_contact` (`foods/off.rs:415,473`) | closed |
| T-05-06 | Information disclosure | contact e-mail in the User-Agent | low | accept | Open Food Facts asks for one; each person types their own and nothing is sent without a valid one (AR-05-01) | closed |
| T-05-07 | Information disclosure | health data in logs | medium | mitigate | no logging call in `app/src/tracker`; the shell's prints are the self-test and `--import` messages | closed |
| T-05-08 | Information disclosure | health data left after "delete all" | high | mitigate | `journal::delete_all` (`tracker/journal.rs:678`); tests `delete_all_removes_the_journal_and_the_diary_in_backups_only`, `settings_info_delete_health_and_self_tests_work_portably` | closed |
| T-05-09 | Data loss | "delete all" taking recipes with it | high | mitigate | same tests: recipes, photos, My Foods and settings stay; a file that can't be read is named and left | closed |
| T-05-10 | Data loss | library format 3 (saved barcodes) | high | mitigate | snapshot before the upgrade; an older build opens it read-only (commit 3d8ec12) | closed |

---

## Accepted Risks Log

| Risk ID | Threat Ref | Rationale | Accepted By | Date |
|---------|------------|-----------|-------------|------|
| AR-05-01 | T-05-06 | Required by Open Food Facts; the owner's own address is never in the code | owner | 2026-11-16 |

---

## Not covered

- Deleted files are removed, not overwritten, so disk recovery tools may still find them.
- Copies the person made themselves (exports to a tracker folder, files copied elsewhere) are not deleted.
- The web version's helper server belongs to Milestone 2 and is not reviewed here.

## Audit Trail

| Date | Threats | Closed | Open | By |
|------|---------|--------|------|----|
| 2026-11-30 | 10 | 10 | 0 | Claude (grep-level check, no independent auditor) |
