# Phase 02 — UI Review

**Audited:** 2026-11-15
**Baseline:** 02-UI-SPEC.md (approved 2026-11-14)
**Screenshots:** not captured (code-only audit; app and dev server deliberately not launched, low-RAM machine)
**Interaction captures:** off (workflow.ui_interaction_capture is false). All interaction findings are code-derived.

Known findings from the 02-07 SUMMARY review table (#1-#14) are not repeated. They are cited by number where relevant.

---

## Pillar Scores

| Pillar | Score | Key Finding |
|--------|-------|-------------|
| 1. Copywriting | 3/4 | Contract strings match almost verbatim; "Showing the best 50" misfires on My Foods, Close and toast copy deviate |
| 2. Visuals | 3/4 | Anchor/hierarchy per contract; two-column breakpoint ignores the 244px sidebar so the results column drops below its 440px minimum |
| 3. Color | 3/4 | Tokens used throughout; `white` and `rgba(0,0,0,.15)` hard-coded in two duplicated primary-button rules; disabled countdown dimmed to 0.55 |
| 4. Typography | 2/4 | Nine distinct font sizes and an undeclared weight 500 versus the contract's four sizes and two weights |
| 5. Spacing | 2/4 | Contract says new work uses only the 4-multiple scale; 12, 10, 5, 6, 14 px and 9px radii appear in all new files |
| 6. Experience Design | 3/4 | Keyboard map, live status, stale-answer guards and dirty-form handling are solid; a few gaps below |

**Overall: 16/24**

---

## Top 3 Priority Fixes

1. **Two-column breakpoint uses viewport width, not content width** (WARNING) — at a 1100-1180 px window the content area is 1100 - 244 (sidebar) - 64 (page padding) = 792 px, less than 440 + 24 + 360 = 824 px, so the results column is squeezed to about 408 px and the macro line wraps. The contract's 440 px minimum is never enforced (`minmax(0, 1fr)`). Fix: change the media query to `min-width: 1180px`, or use a container query on `.foods`, or set `minmax(440px, 1fr)` and raise the breakpoint to 1132 px plus sidebar. `FoodSearch.svelte:32,330-331`.
2. **Typography drift from the declared four sizes / two weights** (WARNING) — see Pillar 4. Collapse 12.5/13.5/14/15/16 px to 13 or 14.5, and 500 to 600 or 400. `FoodSearch.svelte:300,317,364`, `FoodsPage.svelte:109`, `FoodForm.svelte:250`, `FoodDetail.svelte:190,193`.
3. **Duplicate, hard-coded primary and secondary buttons** (WARNING) — `.add.primary` (`FoodSearch.svelte:365`), `.act.primary` (`FoodsPage.svelte:111`), `.online` and `.act` all re-implement the shared `.btn` look with a literal `white` and `rgba(0,0,0,0.15)`, against the project rule "do not hard-code colours" and the spec's "Dialog already styles `.btn`". Fix: use `.btn` / `.btn.primary` (move them to `app.css` if they are only scoped in Dialog), drop the four rules.

Further fixes (4-8) are listed under each pillar.

---

## Detailed Findings

### Pillar 1: Copywriting (3/4)

Matches the contract: "Look up any food", the empty body, "No foods match", all six status-line texts, "Online search ready in {n} s", "Pick a food to see its amounts.", "Discard changes?", delete confirm, restore choice, Sync "Stays on this PC" note, Backup lead and "diary included" tag. No generic "Submit/OK/Click Here" labels were found in the Phase 2 files.

- WARNING `FoodSearch.svelte:257`: "Showing the best 50. Type more to narrow it down." appears whenever `rows.length >= 50`, including the empty-query My Foods list (50 or more custom foods). That list is complete, not truncated, so the line is false there. Gate it on `trimmed`.
- WARNING `FoodSearch.svelte:276`: the narrow-window detail dialog's footer has a "Close" button not in the Copywriting Contract. Minor, but it is a one-off label in a Title Case app that elsewhere uses "Keep ..." / "Discard ..." pairs.
- WARNING `FoodsPage.svelte:28`: delete toast "Removed {name}" differs from the contract's "Delete" verb ("Delete Food" buttons, "Delete “{name}”?"). Use "Deleted {name}."
- WARNING `FoodsPage.svelte:22`: "Saved {name}. Recipes that use it are re-estimated." is the contract's kept copy, but it is shown even when no recipe uses the food. Accepted by spec, flagged only as noise.
- WARNING `FoodSearch.svelte:206`: error copy says "Press Retry Search" but the button is a quiet well button that appears beside a warn-wash notice; fine in content, but the sentence repeats the button label instead of letting the button speak. Low.

### Pillar 2: Visuals (3/4)

- The search bar is the only element with `--shadow-card` (`FoodSearch.svelte:297`), autofocuses on open (`:66`), and the selected row uses `--accent-wash`. This is the contract's focal-point hierarchy.
- WARNING (fix 1) breakpoint arithmetic, see above. `matchMedia` measures the viewport, the layout lives beside a 244 px sidebar (`Sidebar.svelte:143`).
- WARNING `FoodSearch.svelte:310`: `min-width: 212px` is reserved for the longest label ("Online search ready in 60 s" at 13.5px is about 190 px plus icon and padding). Cooldown values above 99 s, or localisation, would shift the bar. Already noted for 720 px as #8; the arithmetic above is the same root cause at 1100 px.
- WARNING `FoodSearch.svelte:243`: the brand is concatenated into the same ellipsised `.title` span as the name, so a long brand pushes the name off-screen before the brand truncates. The contract says brand follows the name in a weight-400 colour; truncating the name first loses the more important text. Give `.title` the name and let `.brand` shrink first (`flex: 0 1 auto; min-width: 0`).
- WARNING `FoodSearch.svelte:383`: `.panel.idle` is `text-align:center` but not vertically centred; the placeholder sits at the top of a short box. Contract says centred in the box. Low.
- Icon-only controls: none new in Phase 2. The search icon is decorative and the input has `aria-label`. Pass.
- `FoodSearch.svelte:361-363`: empty-state heading is an `h2` while the page title is `h1` and the detail title is `h3`; the "My Foods" list heading is also `h2`. Heading order is sound.

### Pillar 3: Color (3/4)

Counts (Phase 2 Food files): 0 hex colours in `FoodSearch`, `FoodDetail`, `FoodForm`, `FoodsPage`, `SourceTag`. `FoodArt.svelte` has hex values (8), but it is illustration art for older recipe code, not the contract's UI colour. `--tile-foods` is defined (`app.css:49`) and used for the page title and empty heading only. Accent usage is limited to the contract's list: primary buttons, selected row wash, ghost actions, focus ring. Source tags are neutral. Pass on distribution (approx 60/30/10 holds: page, card/well, accent).

- WARNING `FoodSearch.svelte:365`, `FoodsPage.svelte:111`: `color: white` and `rgba(0, 0, 0, 0.15)` literals. The #11 finding covers `#fff` in Settings; these two are new and not listed.
- WARNING `FoodSearch.svelte:322`: `.online[aria-disabled='true'] { opacity: 0.55 }` is also applied during the cooldown, when the button text is the only place the countdown is shown. At 0.55 opacity `--ink` on `--well` falls under 4.5:1 in light mode (estimated, not measured). Keep the text at full contrast and dim only the icon or fill.
- WARNING `FoodForm.svelte:256`: invalid state is `--warn` ring plus a message; the message is `--warn` on the dialog sheet (contrast not checked against the sheet colour, `--warn-wash` is only the notice background). Spec-sanctioned, listed as unverified.
- Heading tint `color-mix(var(--tile-foods), var(--ink) 35%)` is as the contract states (about 5:1 claimed, not measured here).

### Pillar 4: Typography (2/4)

Contract: four sizes (14.5, 13, 21, 26), two weights (400, 600). Found in the Phase 2 Food files:

| Size | Where | Contract |
|------|-------|----------|
| 12.5px | `FoodForm.svelte:250` | none (spec says old 12.5 becomes 13) |
| 13px | fine, tags, labels | yes |
| 13.5px | `FoodSearch.svelte:317` Search Online | none |
| 14px | `FoodSearch.svelte:364`, `FoodsPage.svelte:109` buttons | none |
| 14.5px | body | yes |
| 15px | `FoodSearch.svelte:300` search input | none |
| 16px | `FoodDetail.svelte:193` amount input | none |
| 21px / 26px | heading / kcal | yes |

That is 9 sizes against 4 declared. Weight 500 (`FoodSearch.svelte:318,364`, `FoodsPage.svelte:109`) is not a declared weight; 700 is only the inherited h1.

- WARNING: `FoodDetail.svelte:193` sets the amount to 16px in `var(--font-label)` without a `font-weight`, so it inherits the input default 400 while `.num` elsewhere is 600; figures jump in weight between the amount box and the panel's kcal and macros.
- WARNING `FoodDetail.svelte:98` and `FoodSearch.svelte:164`: the `val` snippet is duplicated; `.sr` rule exists globally (`app.css:162`), fine.
- Pass: unknown glyph is the en dash with `.sr` "not reported"; `.num` tabular figures used on every changing number.

### Pillar 5: Spacing (2/4)

Contract: new spacing uses only the 4/8/16/24/32/48/64 scale; non-token sizes are multiples of 4.

Off-scale values in new code:

- 12px: `FoodSearch.svelte:326` (status margin), `:350` gap, `:357`, `:370`; `FoodForm.svelte:245`, `:255`; `FoodDetail.svelte:200,207`.
- 10px: `FoodForm.svelte:252,253` grid gaps; `FoodDetail.svelte:183` input padding.
- 14px: `FoodForm.svelte:246` (matches the inherited Dialog gap, but the Food form is new).
- 5px: `FoodForm.svelte:249`; 6px: `FoodSearch.svelte:309,326`, `FoodDetail.svelte:174,201`, `FoodForm.svelte:246`; 2px `FoodSearch.svelte:338`; 9px radii at `FoodSearch.svelte:313,364`, `FoodDetail.svelte:185`; `margin: -4px 0 0` at `FoodDetail.svelte:196`.
- Hard heights: `calc(100vh - 210px)` (`FoodForm.svelte:255`) and `top: 80px; max-height: calc(100vh - 96px)` (`FoodSearch.svelte:375-376`) are magic numbers tied to header and dialog chrome that is not measured here. The form's 210px depends on the Dialog's title and actions heights; a larger title or two-line action row hides the pinned buttons (related to #1, which it fixed only for the default chrome).
- Pass: row min-height 56, bar 48, panel 360 / padding 24, amount 96, result gap 24, page padding 32 and cap 980 as specified.

### Pillar 6: Experience Design (3/4)

State coverage in the Food files:

- Loading: `preparing` (300 ms "Getting the food list ready…"), `searching` with `aria-busy`, `saving` guard on Save to My Foods and Save Food. FoodDetail has no loading state while `foodDetail` resolves (`FoodDetail.svelte:101`): the panel renders empty (header, amount and nutrition all absent) until the call returns, so an online or large-food open shows a blank card. WARNING.
- Error: crate failure notice with Retry Search; `onerror` toast for each await; every handler wrapped in try/catch.
- Empty: three variants (no My Foods, no matches, idle panel).
- Race safety: `seq` guards in search, preview, detail load and amount.
- Destructive: delete confirm and discard confirm with safe default; restore choice preselects Recipes only; Everything button stays teal per spec (#14 known).
- Keyboard: ArrowDown/Up between rows, Enter opens and focuses Amount, Ctrl+Enter online, Esc clears. 

Gaps not in the known table:

- WARNING `FoodSearch.svelte:135-140`: Escape in the search field clears text but also swallows Escape when the text is already empty only after `q` is truthy; fine. However `windowKeys` (`:152`) handles Escape only when focus is in the wide panel, so in the narrow dialog Escape closes via Dialog and returns focus to the row through `closeDetail`, but the wide panel never gets a close affordance for pointer users once a food is open (no way to deselect; the row stays highlighted). Low.
- WARNING `FoodSearch.svelte:183`: the Search Online button uses `aria-disabled` and ignores clicks silently when too short (`:91` returns with no message). A user pressing it with a one-letter query sees nothing, because the status line only says the privacy sentence. Give a short hint ("Type at least 2 letters to search online.") or keep the button visibly disabled.
- WARNING `FoodForm.svelte:143-152`: the "Fill in" `<form>` sits above and outside the main form; pressing Enter inside its input submits the lookup, correct, but the lookup status uses `role="status"` plus `.fine`, and no `aria-busy` on the field while `busy` (the Look Up button is disabled, losing focus). Low.
- WARNING `FoodForm.svelte:80-102`: Save Food button has no `aria-busy` or disabled state while a save is running (#9 listed), and the `saving` guard is a plain `let`, so there is no visual feedback if the preview call is slow on a cold index.
- WARNING `FoodsPage.svelte:34-42`: `edit()` rereads the whole My Foods list to find one food for each Edit Food press; with a large library this is O(n) over IPC per click. Not user-visible at current sizes.
- Reduced motion: no animation was added in these files; `app.css:180` handles global motion. Pass.

---

## Registry Safety

Registry audit skipped: no `components.json` (shadcn not initialised), no third-party registries.

---

## Files Audited

- desktop/src/lib/FoodSearch.svelte
- desktop/src/lib/FoodDetail.svelte
- desktop/src/lib/FoodForm.svelte
- desktop/src/lib/FoodsPage.svelte
- desktop/src/lib/SourceTag.svelte
- desktop/src/lib/SettingsPage.svelte (Sync note, Backup lead, restore dialog strings only, via grep)
- desktop/src/lib/Sidebar.svelte (section row and width only)
- desktop/src/app.css (tokens, `.sr`, `.num`, focus)
- Planning: 02-UI-SPEC.md, 02-07-SUMMARY.md
