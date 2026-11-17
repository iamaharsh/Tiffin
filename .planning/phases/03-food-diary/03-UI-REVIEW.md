# Phase 03 — UI Review

**Audited:** 2026-11-17
**Baseline:** 03-UI-SPEC.md (approved 2026-11-15), DESIGN.md, app.css
**Screenshots:** not captured (code-only audit; no dev server running)
**Interaction captures:** off (workflow.ui_interaction_capture is false). All interaction findings are code-derived.
**Reviewers:**
- `impeccable audit`: run in code-only mode. The detector made 2 advisory bounce-easing hits (`Sidebar.svelte:207`, `app.css:87`). Both are `--ease-spring`, which DESIGN.md says is intentional.
- `web-design-guidelines`: **not run.** WebFetch was unavailable to the auditor, so the Vercel rule set is missing from this review. It is still outstanding.

---

## Pillar Scores

| Pillar | Score | Key Finding |
|---|---|---|
| 1. Copywriting | 3/4 | The entry row omits the brand the contract asks for, and the "Added" toast drops "to {Meal}" |
| 2. Visuals | 3/4 | The summary bar is the one elevated element and the hierarchy is clear |
| 3. Color | 3/4 | `FoodSearch.svelte:487` uses literal `white` and `rgba(0,0,0,.15)` |
| 4. Typography | 2/4 | Off-contract sizes (12.5, 13.5, 14, 15px) and weight 500 in Dialog and FoodSearch |
| 5. Spacing | 3/4 | DiaryPage stays on the scale. FoodDetail and Dialog keep 6, 10, 12, 14 and -4px |
| 6. Experience Design | 3/4 | The Mark Day Complete toggle changes its name when pressed |

**Overall: 17/24.** No pillar scores 1, so nothing blocks. Impeccable health score: 15/20 (Good).

---

## Top Priority Fixes

1. **Typography (P1).** Move `Dialog.svelte:52,66` to 14.5px and `:74,75` to 13px. Move `FoodSearch.svelte:411` to 14.5px. Set `FoodSearch.svelte:428-430` and `:486` to weight 600 and 14.5px.
2. **Toggle name (P1, a11y).** `DiaryPage.svelte:241-242` swaps "Mark Day Complete" and "Day Complete" while also setting `aria-pressed`. Keep one constant label.
3. **Global `.btn` min-width side effect (P2).** `app.css:167` puts `min-width: 84px` on every `.btn`. Settings (`:423`, `.btn.small` `:430`), Import (`:255/:258`), Review (`:255`) and RecipeEditor (`:244`) pick it up. Check them at 720px, or add `min-width: 0` where a button should stay narrow. The Roll Back confirm keeps its 84px, so that known risk is resolved by code reading.
4. **Sticky-head blur (P2, perf).** `DiaryPage.svelte:388` has `backdrop-filter: blur(20px) saturate(170%)` on a sticky element.
5. **Add Food at a 520px window (P2).** The body is `min-height: 480px` (`FoodSearch.svelte:393`) and the dialog max-height is 472px. The body scrolls and the footer stays pinned. Check at 720×520.
6. **Copy (P3).** Entry rows need the brand when present: `EntryView` has no `brand` (`api.ts:206`). The toast should say "Added {name} to {Meal}" (`DiaryPage.svelte:370`).
7. **Theming (P3).** Replace the literal colours at `FoodSearch.svelte:487` with tokens.
8. **Spacing (P3).** Off-scale values in `FoodDetail.svelte:202,212,225,229,230,236` and `Dialog.svelte:50,53,59`. `Dialog.svelte:34` still has `calc(100vh - 48px)`.

---

## Notes

- **Stale UI-SPEC Color table.** It still describes the teal accent (`#1F6F66`). The code follows the newer terracotta Tiffin palette in app.css and DESIGN.md. Update the spec; the code is correct.
- **Contrast.** The `desktop/tools/contrast-check.mjs` tool passes every pair. The lowest is `--accent-text` on `--accent-wash` at 4.70.
- **Icon controls.** They are 32px: above the WCAG 2.5.8 24px floor but under 44px. This matches the contract.
- **Reduced motion.** It uses a global 1ms override (`app.css:227-232`). It passes.

## Files Audited

DiaryPage, AddFoodDialog, QuickAddDialog, EditEntryDialog, PlannedMealsDialog, FoodDetail, FoodSearch, Dialog, Sidebar (all `desktop/src/lib/*.svelte`), app.css, and the `.btn` users in SettingsPage, ImportPage, ReviewPage and RecipeEditor.
