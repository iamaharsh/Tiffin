---
phase: 04-targets-exercise-and-body
plan: 10
subsystem: ui
tags: [css-tokens, contrast, svelte, icons, design-system]
requires:
  - phase: 02-diary
    provides: tile token pattern and the contrast-check tool
provides:
  - "--tile-targets #4F5FD8 and --tile-body #139585 tokens (same in dark)"
  - "--targets-ink and --body-ink, defined once as color-mix(in srgb, tile, var(--ink) 35%)"
  - "contrast-check.mjs resolves color-mix(var, var N%) inks per theme and checks them"
  - "target and trend icons in Icon.svelte"
  - "DESIGN.md entries for both tiles and inks"
affects: [04-03 Targets page, 04-07 Body page]
actuals:
  tokens: 1500
  tasks: 2
  commits: 2
plan_head_before: 55f426f431100a9788dbb51cff3a52055e235449
plan_head_after: 8199743522edabdb950a8375e67733a6c2bab99b
tech-stack:
  added: []
  patterns:
    - "contrast-check resolves color-mix(in srgb, var(--a), var(--b) N%) tokens from the parsed hex tokens"
key-files:
  created: []
  modified:
    - desktop/src/app.css
    - desktop/tools/contrast-check.mjs
    - desktop/src/lib/Icon.svelte
    - DESIGN.md
key-decisions:
  - "Tile values from UI-SPEC passed the contrast tool unchanged, so none were tuned"
  - "Inks are defined once in the light :root block; the dark block does not repeat them because the mix is computed on the same element, so it follows the dark --ink"
requirements-completed: [GOAL-01, BODY-01]
duration: 10min
completed: 2026-11-20
status: complete
---

# Phase 4 Plan 10: Targets and Body tiles, inks and icons Summary

**Indigo Targets and teal Body section tiles with color-mix title inks, a contrast tool that resolves those mixes in both themes, and the target and trend icons**

## Performance

- **Duration:** about 10 min
- **Tasks:** 2
- **Files modified:** 4

## Accomplishments
- `--tile-targets: #4F5FD8`, `--tile-body: #139585`, `--targets-ink` and `--body-ink` added to `desktop/src/app.css`, beside the other tiles. Nothing else moved.
- `desktop/tools/contrast-check.mjs` now resolves `color-mix(in srgb, var(--a), var(--b) N%)` tokens from the parsed hex tokens for each theme, and checks both inks on `--page` at 4.5:1 and white on each tile at 3:1. A mix it cannot parse shows as "token not found" and fails, never passes.
- `target` and `trend` icons on the 20px grid at the set's 1.6 stroke.
- DESIGN.md front matter and "Section tiles" now name both tiles and inks with the measured ratios.

Final measured contrast (all PASS, 0 FAIL across the full tool output, old pairs unchanged):

| Pair | Light | Dark |
|------|-------|------|
| --targets-ink on --page | 7.49 | 5.57 |
| --body-ink on --page | 5.84 | 6.68 |
| white on --tile-targets | 5.30 | 5.30 |
| white on --tile-body | 3.71 | 3.71 |

## Task Commits

1. **Task 1: tiles, inks and contrast tool** - `ddcc279` (feat)
2. **Task 2: target and trend icons, DESIGN.md** - `8199743` (feat)

**Plan metadata:** committed with this SUMMARY (docs)

## Files Created/Modified
- `desktop/src/app.css` - four new tokens
- `desktop/tools/contrast-check.mjs` - color-mix resolver and four new pair groups
- `desktop/src/lib/Icon.svelte` - `target` and `trend` paths
- `DESIGN.md` - tile tokens and Section tiles text

## Decisions Made
- Kept the UI-SPEC tile values; the contrast tool passed them first time.
- Split the white-on-tile check into two `add` calls so each tile name is on its own line (the plan's grep criterion counts lines).

## Deviations from Plan

None - plan executed exactly as written.

## Issues Encountered
None. The icons and tokens are not used by any page yet (04-03 and 04-07 do that), so no browser check was possible or needed; `npm --prefix desktop run check` reports 0 errors and 0 warnings.

## Known Stubs
None.

## Threat Flags
None.

## User Setup Required
None - no external service configuration required.

## Next Phase Readiness
04-03 (Targets page, sidebar row) and 04-07 (Body page, empty state) can use `--tile-targets`, `--tile-body`, `--targets-ink`, `--body-ink` and the `target` and `trend` icons.

## Self-Check: PASSED
- Files exist: app.css, contrast-check.mjs, Icon.svelte, DESIGN.md.
- Commits `ddcc279` and `8199743` are ancestors of HEAD.
- Acceptance greps: app.css 4, contrast-check 2, Icon 2, DESIGN.md 2; contrast tool exit 0; svelte-check 0 errors.

---
*Phase: 04-targets-exercise-and-body*
*Completed: 2026-11-20*
