---
phase: 02-tracker-data-and-food-database
plan: 06
subsystem: foods-ui
tags: [svelte, foods-page, food-search, open-food-facts, amount-picker]
requires: [02-04, 02-05]
provides:
  - Foods sidebar row, route, --tile-foods token, global .sr, foodUnits preference
  - FoodsPage.svelte (header, Metric / US switch), FoodSearch.svelte (the one food search), FoodDetail.svelte (amount and unit picker, nutrition, actions snippet), SourceTag.svelte
affects: [02-07, Phase 3 diary add-food dialog]
tech-stack:
  added: []
  patterns:
    - one search component hosted by a thin page; the detail takes an actions snippet for later plans
    - every number shown comes rounded from the crate; the page does no unit arithmetic
    - online search lives in one function called only by the button and Ctrl+Enter
key-files:
  created:
    - desktop/src/lib/FoodsPage.svelte
    - desktop/src/lib/FoodSearch.svelte
    - desktop/src/lib/FoodDetail.svelte
    - desktop/src/lib/SourceTag.svelte
  modified:
    - desktop/src/lib/api.ts
    - desktop/src/lib/Sidebar.svelte
    - desktop/src/App.svelte
    - desktop/src/app.css
    - DESIGN.md
key-decisions:
  - "Search Online is the only caller of api.offSearch (searchOnline, from the button and Ctrl+Enter); no $effect calls it, so typing never reaches the network."
  - "Whether Search Online is enabled comes from online_ready on the latest searchFoods answer; the page counts no letters."
  - "A unit change sends the old unit as from and shows the crate's converted, rounded amount; the page has no Math.round or toFixed."
  - "The cooldown button and the not-ready button both use aria-disabled with a click guard, so focus is never lost."
metrics:
  duration: about 25 min (most of it Rust builds on a low-memory machine)
  completed: 2026-11-15
status: complete
actuals:
  tokens: 6500   # chars/4 over the added code
  tasks: 2
  commits: 1
plan_head_before: d7903812653e0a8c48954599df8a369fd5877f3a
plan_head_after: a8b5c56549480ebbff2ade6e082223107f54af12
requirements-completed: [FOOD-01, FOOD-02, FOOD-04, TRK-03]
coverage:
  - id: D1
    description: "Foods is a sidebar row with its tile and a page with a sticky header, Foods-tinted title and a remembered Metric / US switch"
    requirement: FOOD-01
    verification:
      - kind: command
        ref: "npm --prefix desktop run check (0 errors, 0 warnings); npm --prefix desktop run build"
        status: pass
    human_judgment: true
    rationale: "Look of the tile, header and tint is visual; not seen in the running app."
  - id: D2
    description: "Local search on every keystroke with a stale-answer guard; Search Online only from the button or Ctrl+Enter, never from typing or an effect"
    requirement: FOOD-02
    verification:
      - kind: grep
        ref: "no offSearch inside any $effect block; api.offSearch appears once, in searchOnline()"
        status: pass
    human_judgment: false
  - id: D3
    description: "Detail panel: amount and unit, weight line with Use grams, nutrition with the dash for unknown, conversion and rounding from the crate"
    requirement: FOOD-04
    verification:
      - kind: grep
        ref: "no Math.round, toFixed or grams arithmetic in FoodSearch or FoodDetail; 'not reported' present in both"
        status: pass
    human_judgment: true
    rationale: "Behaviour against real foods (typing, unit switches, focus) was not run in the app."
  - id: D4
    description: "Online states (running, cooldown, offline, slow, throttled, nothing found), no-match, load error with Retry Search, 50-row line, keyboard use, narrow-window dialog"
    requirement: FOOD-02
    verification: []
    human_judgment: true
    rationale: "Live network states, timing, focus and the responsive layout need the running app; listed under Not checked."
---

# Phase 2 Plan 06: Foods page Summary

The Foods page: a sidebar row and route, a search that answers from the bundled foods on every key, Search Online on demand with its states and countdown, and a detail panel (or sheet below 1100 px) with the amount and unit picker and the calories and macros, "–" for anything unknown.

## What was built

- **Wiring.** `Section` gains `'foods'`; the sidebar row `['foods', 'Foods', 'flame']` sits after Pantry; `--tile-foods: #6a9a1f` is in `app.css` and `DESIGN.md`; `.sr` moved from App.svelte to a global rule in `app.css`; `foodUnits` is remembered with the existing `remember` helper and bound into `<FoodsPage>`.
- **FoodsPage.** Sticky header (64 px, `--toolbar`), "Foods" in the Foods tint, Segmented "Units" Metric / US.
- **FoodSearch.** 48 px search bar with the only card shadow, focused on open. `search()` runs on every input and for the empty box, guarded by a counter. `searchOnline()` is the single online call (button, Ctrl+Enter); it shows "Searching…", merges the crate's rows, sets the status line from `r.status` and starts the countdown from `retry_in`. The cooldown label ticks once a second from an interval effect and the button is `aria-disabled`, not `disabled`. Also: "Getting the food list ready…" after 300 ms, the load-error block with Retry Search, the no-match and "Look up any food" states, My Foods heading with count on an empty box, the 50-row line, and the keyboard map from UI-SPEC section 2. Opening an online row calls `offOpen` and ignores its failure.
- **FoodDetail.** Header (name clamped to two lines, tag, online caution), Amount and Unit fields, "= N g" with Use grams, kcal in 26 px `.num`, Protein / Carbs / Fat with dots, then Fiber / Sugar / Sodium; an `actions` snippet at the bottom for plan 02-07; `focusAmount()` selects the text.
- **SourceTag.** Small shared tag (My Food, USDA, Canada, Open Food Facts with the globe) used by the rows and the detail.

## Verification

- `npm --prefix desktop run check`: 122 files, 0 errors, 0 warnings.
- `npm --prefix desktop run build`: succeeds with no warnings.
- `cargo build -j 2` in `desktop/src-tauri`: finished. The one warning is the linker's "corrupt .drectve" message from this machine's toolchain, not from this plan. No Rust changed, so the test suites from 02-05 were not re-run.
- All acceptance greps met: Sidebar row 1, `tile-foods` in app.css and DESIGN.md, global `.sr` present and gone from App.svelte, `foodUnits` in App.svelte, "not reported" in both components, placeholder text, 0 hex colours in the new components, 0 `Math.round` / `toFixed` / gram arithmetic, 0 `offSearch` inside effects, every Task 2 string present, no minimum-length rule in the page, 0 `{@html}`.

## Deviations from Plan

**1. [Rule 3 - Structure] Added `SourceTag.svelte`**
- **Found during:** Task 1
- **Issue:** The source tag (neutral chip, globe for online) is needed by both the result rows and the detail header; copying its markup and CSS into two files would let them drift.
- **Fix:** One 25-line component. Not in the plan's file list.
- **Commit:** a8b5c56

**2. [Layout] Card surface lives in FoodSearch's panel, not in FoodDetail**
- The plan puts the card look on FoodDetail's container. In the narrow dialog the sheet already is the card, so the surface (14 px radius, hairline, 24 px padding) is on the side `<aside>` and FoodDetail is surface-free. FoodDetail also takes a `named` prop so the dialog, which already titles itself with the food name, does not repeat it.

**3. [Layout] Results column uses `minmax(0, 1fr)`, not a 440 px minimum**
- 440 + 24 + 360 plus the 244 px sidebar and 64 px padding needs a 1132 px window, but the plan and UI-SPEC switch to two columns at 1100 px. With a hard 440 px minimum the page would overflow between 1100 and 1132 px. Rows already ellipsise, so the column may shrink to about 392 px there.

**4. [Process] One commit for both tasks**
- Task 2 builds on the same two files as Task 1 and both were written in one pass, so they were committed together (a8b5c56) rather than per task. The plan is `type: execute`; no TDD gate applies.

**5. [Copy] "Added 1 online result"** uses the singular for one result; the plan's text has only the plural.

**Total deviations:** 5 (1 structure, 2 layout, 1 process, 1 copy). **Impact:** none on scope; all behaviour in the plan is present.

## Not checked

The app was not launched (low-memory machine, per the orchestrator). For the end-of-phase human check:

- Open Foods, type "chiken brest", press Enter, type 150: plain chicken breast opens, Amount is focused and selected, kcal and macros show; unknown values show "–".
- No network traffic while typing; press Search Online and Ctrl+Enter with "greek yogurt": online rows join with the Open Food Facts tag and the status says how many were added. This is also the first live check of the Open Food Facts response shape (02-05 D5).
- Press Search Online nine times in a minute: the ninth shows "Online search ready in N s" counting down, the button keeps keyboard focus, and the countdown is not read out each second.
- Turn the network off and press Search Online: the amber "Online results unavailable" line shows and local results stay.
- Change the unit from g to oz or cup: the weight stays the same and the amount is the crate's rounded value; Use grams returns to g; the Metric / US switch only reorders the unit list.
- Widths 720, 900 and 1180 px, light and dark: below 1100 px the detail opens as a dialog with a Close button and focus returns to the row; at 1180 px it is the side panel; check the Search Online button width (212 px minimum, set by eye) against the narrow search bar at 720 px, the Foods green tint contrast, and the sticky panel position under the header.
- Escape clears the search box; Escape in the side panel returns focus to the open row; ArrowDown / ArrowUp move through results.
- The "Getting the food list ready…" line (needs a slow first search) and the load-error block with Retry Search were not exercised.

## Known Stubs

None. The Add a Food and "Add “…” as a Food" actions in the empty and no-match states belong to plan 02-07 (the My Food form) and are not shown yet.

## Threat Flags

None. `searchOnline()` is the only online call (T-02-21), and names and brands are rendered only as text (T-02-22; no `{@html}`).

## Self-Check: PASSED

- desktop/src/lib/FoodsPage.svelte, FoodSearch.svelte, FoodDetail.svelte, SourceTag.svelte: found
- commit a8b5c56: found in history
