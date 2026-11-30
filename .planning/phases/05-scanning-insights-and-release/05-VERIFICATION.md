---
phase: 05-scanning-insights-and-release
verified: 2026-11-30T00:00:00Z
status: gaps_found
score: 3/5 must-haves verified
written: after the phase; there are no 05 plan or summary files
---

# Phase 5: Scanning, Insights and Release Verification Report

Written on 2026-11-30, a week after the phase closed (2026-11-23, Tiffin 0.4.0). The phase was built without
plan or summary files, so this report is built from the ROADMAP success criteria, the commits and the code as
it is now. No independent verifier ran.

## What was built (from the commits)

| Slice | Commits |
|-------|---------|
| 05-01 barcode and label capture | 058af53, c602164, 7b2ae8f, 28d1f90, 8e6f769, 64e36b8, fbd2920, 3d8ec12, dd18db0, c0c31e4, a9403ac, 419529a |
| 05-02 Home, Reports, suggestions, sidebar | caa5b0e, 45b0838, 2161dbb, 6dc681f, 48bd4fe, 4b34ba0, 59d6a7b, 539c975, b55d057, 5d5a97e, b4d3977, a853348 |
| 05-03 privacy and release | a0d9551 |

## Goal Achievement

| # | Success criterion (short) | Status | Evidence |
|---|---------------------------|--------|----------|
| 1 | Barcode photo to a logged product, offline once scanned | PARTIAL | code and tests in `foods/off.rs` (20) and `labels.rs` (33); two of the owner's barcode photos are not read; not run in the app |
| 2 | Label photo to a reviewed draft food, flags, not-found chain | PARTIAL | draft form and flags built; real photos still miss some labels (05-UAT test 7); not run in the app |
| 3 | Home dashboard and Reports | VERIFIED | tests in `tracker/trends.rs` (6), `reports.rs` (7), `home.rs` (8); web check 05-UAT test 1 |
| 4 | Suggestions that fit what is left | VERIFIED | tests in `tracker/fit.rs` (10); web check test 2 |
| 5 | Credits, delete all health data, no health data in logs, lookups send only code or text | VERIFIED | web checks tests 4 and 5; `05-SECURITY.md` |

Owner request (sidebar order and launch page): VERIFIED (web check test 3; `npm run check:ui` sidebar check).

Lookups also send the person's own contact e-mail in the User-Agent, which Open Food Facts asks for.

## Test Runs (2026-11-30)

Crate 384 passed (2 ignored), portable build 369, desktop commands 67, desktop shell 27,
`npm run check` 0 errors, `npm run check:ui` all passed. Doc tests cannot run on this toolchain.
The working tree held uncommitted number and food-matching fixes at the time.

## Requirements

REQUIREMENTS.md marks SCAN-01..06, BODY-04..07 and PRIV-02..04 Complete. SCAN-01 and SCAN-02 are complete as
built but fall short on some real photos (above).

## Gaps

1. Two real barcodes are not read; the cause is unknown.
2. Some real labels are not read well (ghee, a serving line, a serving name).
3. Scanning has not been tried end to end in the desktop app with the owner at the screen.
