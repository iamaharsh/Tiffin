---
phase: 04-targets-exercise-and-body
plan: 09
subsystem: exercise-data
tags: [python, compendium, met, tsv, offline-build, pdftotext]
status: complete

requires:
  - phase: 02-food-database
    provides: the build_foods.py offline-build pattern (sources and SHA-256 in the docstring, asserts before writing)
provides:
  - app/data/mets.tsv, 1,111 rows of the 2024 Adult Compendium with a cited header (id, code, heading, met, description, shown)
  - app/tools/build_mets.py with build, --check (works without the PDF) and --stand-in
  - the header-only stand-in that public release snapshots ship until the maintainers reply
affects: [04-04 compiles mets.tsv in and builds the picker, every public release until permission arrives]

actuals:
  tokens: 26900
  tasks: 2
  commits: 2
plan_head_before: b1ad1a4f7ba0c6878f37854ba92ee7a4c5767df7
plan_head_after: 6ed9a5c14d926e7801660eb8eeb05ee56c3e8cb5

tech-stack:
  added: []
  patterns:
    - offline data builder that writes to a temporary name, runs its own --check, then renames
    - a data file that carries its own check, so it can be re-verified later without the source PDF

key-files:
  created:
    - app/tools/build_mets.py
    - app/data/mets.tsv

key-decisions:
  - "Every placeable row ships with a shown flag: 130 common, 17 hidden (all Inactivity), the rest search"
  - "A repeated code gets id CODE-2 in PDF order; five codes repeat in the PDF (03050 as well as the four RESEARCH listed)"
  - "The table is committed locally only; public release snapshots ship the stand-in until the maintainers reply"
  - "No HAND_FIXES table: the two continuation shapes cover every irregular row, so an empty table would be dead code"

requirements-completed: [EXER-01]

coverage:
  - id: D1
    description: "mets.tsv holds the Compendium rows with MET values and descriptions unaltered, unique ids, a cited header and shown flags"
    requirement: EXER-01
    verification:
      - kind: other
        ref: "python -I app/tools/build_mets.py --check app/data/mets.tsv (prints OK: full table, 1111 rows)"
        status: pass
    human_judgment: false
  - id: D2
    description: "--stand-in writes the header-only public file and --check accepts it"
    requirement: EXER-01
    verification:
      - kind: other
        ref: "python -I app/tools/build_mets.py --stand-in app/data/mets.tsv <tmp>, then --check <tmp> (prints OK: stand-in, 0 rows)"
        status: pass
    human_judgment: false
  - id: D3
    description: "The 130 common rows are a sensible everyday list (D-15 discretion)"
    verification: []
    human_judgment: true
    rationale: "Which activities people expect before typing is a judgment; the count is asserted (100 to 140) but the choice is not"

duration: 25min
completed: 2026-11-20
---

# Phase 4 Plan 09: Compendium MET table Summary

**The 2024 Adult Compendium PDF becomes a cited, unaltered `app/data/mets.tsv` (1,111 rows, 130 common, 17 hidden) built by an offline script that checks its own output, with a header-only stand-in for public snapshots.**

## Performance

- **Duration:** about 25 min
- **Completed:** 2026-11-20
- **Tasks:** 2
- **Files modified:** 2 (both new)

## Accomplishments

- `build_mets.py` parses `pdftotext -raw -enc UTF-8` output: complete lines, the 15 rows whose description wraps onto the next one or two lines, and the 5 code-first rows after a heading-only line.
- Placed **1,111 of 1,114 stated**. The raw text holds no other `CODE MET` pair, so the header reads "Not placed: the remaining codes do not appear in the PDF text." Three activities are missing from the PDF text (or the stated figure is off); nothing was padded or guessed.
- `--check` re-reads a file with no PDF: header lines, six fields a row, unique ids, MET 1.0 to 23.0 as printed, shown values, Inactivity hidden, the 22-row spot list, 100 to 140 common, and the header's row count against the file. It also accepts CRLF, which Git's `autocrlf` will give a Windows checkout.
- The build writes to a temporary name, runs the same check, and only then renames, so a failing file never replaces the table.
- `--stand-in <tsv> <out>` refuses a source that fails `--check`, then writes the same `#` header lines, the stand-in marker and the column line, with no rows.

## Task Commits

1. **Task 1: tracer, PDF to a cited mets.tsv that its own check accepts** - `ea88878` (feat)
2. **Task 2: common list, count report, stand-in** - `6ed9a5c` (feat)

TDD note for Task 2: RED was run against the Task 1 output before any change (0 common rows, the `# Rows:` header lacking "Not placed:", `--stand-in` crashing with a file-not-found), then the code went in as one GREEN commit. There is no separate test commit because the plan names no test file; its acceptance commands and `--check` are the tests.

## Numbers to carry forward

- **Placed:** 1,111 of 1,114 stated. **Not placed:** none can be found in the text.
- **Common:** 130. **Hidden:** 17 (every Inactivity row). **Search:** 964.
- **Repeated codes** (ids `CODE` and `CODE-2`): 03050, 12355, 15450, 17350, 18202.
- **PDF SHA-256:** `5319ed1ff07a1e005173b7fa0f9c5c32ae6369d70e788ac8ff99f475b81bffa8` (375,459 bytes, retrieved 2026-11-19).
- **Exact stand-in marker line:** `# Stand-in: the cited Compendium rows are left out of public builds until the maintainers reply. Custom activities still work.`

## Release step (every public release until the maintainers allow embedding)

In the publish worktree, after copying the source tree in and before the release commit:

```
python -I app/tools/build_mets.py --stand-in "$SRC/app/data/mets.tsv" "$W/app/data/mets.tsv"
python -I app/tools/build_mets.py --check "$W/app/data/mets.tsv"     # must print: OK: stand-in, 0 rows
```

Then run the crate tests in the worktree before pushing. 04-04 must make the crate and its tests accept the empty table.

## Decisions Made

- `shown` is `common` for 130 hand-picked ids across running paces, walking and hiking, cycling, swimming, strength, yoga, HIIT, rowing, dancing, housework, a few sports, gardening and skiing; the list is the `COMMON` set in the script.
- The five repeated ids follow the plan's `-2` rule; the second use keeps its own row and MET.
- The first `03050` in PDF order is Afro-Cuban salsa, which sits out of code order at the top of the Dancing block; it looks like a mis-coded row in the source and is kept as printed.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Form feeds and carriage returns in the pdftotext output**
- **Found during:** Task 1
- **Issue:** `pdftotext` on Windows writes CRLF and starts each page with a form feed, which would have stuck to the first heading on every page.
- **Fix:** `parse` strips `\r` and `\x0c` before matching.
- **Files modified:** app/tools/build_mets.py
- **Commit:** ea88878

**2. [Rule 2 - Missing critical] --check tolerates CRLF**
- **Found during:** after Task 1 (Git warns that autocrlf will rewrite the working copy)
- **Issue:** a Windows checkout would give `shown` a trailing carriage return and fail the check.
- **Fix:** `check_text` normalises CRLF first.
- **Commit:** 6ed9a5c

### Departures from the plan text

- **Five repeated codes, not four.** RESEARCH listed 12355, 15450, 17350 and 18202; the PDF also repeats 03050. The id rule handles it; the spot list covers all five.
- **No replacement characters.** RESEARCH expected U+FFFD in "Brukin's" and similar; the file holds proper Unicode (U+2019, en dashes, a trademark sign and so on). The build lists the 14 non-ASCII rows, and each was compared with the raw text. A U+FFFD would still be listed.
- **No HAND_FIXES table.** No row needed one, so none was added. A row that cannot be placed verbatim would be reported, not guessed.
- **Missing codes unlocated.** The 3 codes between 1,111 and 1,114 are not in the PDF text; the owner's email to the maintainers (Excel copy) is the way to settle it.

**Total deviations:** 2 auto-fixed, 4 departures noted. **Impact:** none on the plan's goal; the table is complete for what the PDF text holds.

## Known Stubs

None. The 3 unplaced activities are recorded in the header, not stubbed.

## Threat Flags

None. T-04-11: the PDF was downloaded into its own empty scratchpad folder, handled with `python -I` and paths as arguments, hashed into the header, and the output passes `--check` before replacing the table. T-04-24: nothing was pushed; the header says permission is pending and the stand-in is the public file.

## Issues Encountered

None.

## User Setup Required

The permission email (plan section "Permission email draft") is for the owner to send from their own address to compendiumpa@gmail.com; keep the reply. When it allows embedding, update the header's "reply pending" line and stop shipping the stand-in.

## Next Phase Readiness

04-04 can compile `app/data/mets.tsv` in with `include_str!` and build the picker. It must accept the header-only stand-in (zero rows), because public snapshots will ship it. Blocker carried to STATE.md: **public release snapshots must ship the stand-in until the Compendium maintainers reply (see Release step).**

## Self-Check: PASSED

- `app/tools/build_mets.py` and `app/data/mets.tsv` exist; `--check` prints "OK: full table, 1111 rows".
- Stand-in written to a temporary folder passes `--check` as "OK: stand-in, 0 rows".
- Commits `ea88878` and `6ed9a5c` are in HEAD's history; no `git push` was run.
- Every acceptance criterion of both tasks was run and met (130 common, 1111 rows, one `# Rows:` line in the required form).
