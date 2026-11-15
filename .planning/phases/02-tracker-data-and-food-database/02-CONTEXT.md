# Phase 2: Tracker Data and Food Database - Context

**Gathered:** 2026-11-14
**Status:** Ready for planning

<domain>
## Phase Boundary

The tracker gets its own safe storage (journal month files + `profile.json`) and an offline food database the user can search, with on-demand Open Food Facts results, unit-aware portions and hand-made custom foods. Backups include the tracker; restore can choose recipes only or everything. No screen writes diary entries yet (that is Phase 3). Requirements: TRK-01, TRK-02, TRK-03, TRK-05, FOOD-01, FOOD-02, FOOD-04, FOOD-05, PRIV-01.

</domain>

<decisions>
## Implementation Decisions

### Carried forward (already locked in ROADMAP.md / STATE.md; do not re-open)
- Tracker data lives in `journal\YYYY-MM.json` month files plus `journal\profile.json`, not in `library.json`; atomic save, `.bak`, damaged file set aside under a dated name, same format guard as the library.
- Diary days are local `YYYY-MM-DD` strings. Nutrients are `Option` (unknown is never 0), seven fields, serde defaults kept for future columns.
- A custom food is a My Food (one list, stays in `library.json`).
- Food search is one component: a standalone page now, the diary's add-food dialog in Phase 3.
- Open Food Facts only on an explicit "Search online" press, never as-you-type; designed for about 8 searches a minute; offline shows "online results unavailable" and local search still works.
- Restore offers "recipes only" or "everything"; a backup without a journal section never touches the diary; older backups still restore.
- Diary and body data are excluded from folder sync this milestone, and the sync settings say so.

### Food search page
- **D-01:** A new **Foods** entry in the sidebar (`Section` gains `'foods'`). The page has a search box on top and results below. The My Foods list and editor **move here from Settings** (Settings keeps no copy).
- **D-02:** Each result row shows name, a small source tag (My Food / USDA / Canada / Open Food Facts), and kcal plus P/C/F per 100 g (for My Foods: per serving, labelled).
- **D-03:** All sources are in **one ranked list** with source tags, not sections. My Foods win ties against the database.
- **D-04:** Opening a result shows a detail panel: pick amount + unit, calories and macros update live, unknown nutrients show "–". Online results get a **Save to My Foods** button. No logging yet (Phase 3).

### Custom food form
- **D-05:** Numbers are typed **per serving as printed on the label**: serving name ("1 scoop") + serving grams (+ optional ml) + nutrients for one serving. This is today's My Foods editor, moved and extended; the app derives per-100 g itself.
- **D-06:** Required: **name, serving grams, calories**. Every other nutrient box is optional; a blank box is saved as unknown and shows "–", never 0.
- **D-07:** The form shows the seven nutrients only: calories, protein, carbs, fat, fiber, sugar, sodium.
- **D-08:** Optional **piece** field: a piece name + grams ("1 slice = 28 g") so the food can be measured in pieces. Stored on `MyFood` with serde defaults so older libraries load unchanged. — **Reversibility:** costly — `MyFood` is in `library.json` and synced; removing the field later needs the serde default to stay forever. Changing `per_serving` from `f32` to `Option` fields must keep reading old files (old 0 values stay as 0, they are not reinterpreted as unknown).

### Online search (Open Food Facts)
- **D-09 (amended 2026-11-14, after discussion):** The User-Agent is `Tiffin/<version> (<contact>)`, built by one constant in the crate that the existing `labels::open_food_facts` barcode call uses too. The owner later gave the contact address and approved it for this header (STATE.md, commit e0cef18), so the address is a constant in the crate and is used only for Open Food Facts requests. This replaces the earlier wording (read from `TIFFIN_OFF_CONTACT` at build time, never written into the repo). **2026-11-15 owner decision:** the constant is for testing only; before the final release the contact must come from Settings or a user account (release blocker in STATE.md).
- **D-10:** Opened online products go to a local cache (`cache\off-products.json`, capped, least recently used dropped; re-fetchable, not backed up) so they show in later offline searches. **Save to My Foods** makes one permanent and editable.
- **D-11:** If "Search online" is pressed faster than the limit allows, the button says when it will be ready ("Online search ready in 12 s") and stays disabled until then; offline results stay visible. No queueing.
- **D-12:** Online lookups send only the search text or barcode (PRIV-02 direction).

### Units and portions
- **D-13:** The first amount picked is the food's own serving if it has one (My Foods, foods with a serving size), otherwise **100 g**.
- **D-14:** Units the food can't convert correctly are **hidden**, not greyed out: cups and tablespoons appear only with density data, pieces only with a piece weight, servings only with a serving weight.
- **D-15:** I decided: the app has no global units setting (the Metric/US switch lives on the recipe page only). So the Foods page gets the same `Segmented` Metric/US switch, remembered per viewer in `localStorage` like other UI preferences. Metric lists g/ml units first; US lists oz/cups first. Amounts round to 1 decimal, kcal to whole numbers.

- **D-16 (added 2026-11-14, Claude's decision under the owner's "Claude decides" preference, STATE.md):** Plan 02-01 bumps `LIBRARY_FORMAT` to 2. A build from Phase 1 onward opens a format-2 library read-only (`ensure_not_newer`) and never re-saves it, and the bump only happens after its snapshot succeeds. A build from before Phase 1 has no such guard and could re-save the library without the new fields; the snapshot keeps a copy either way. No `checkpoint:decision` is added. Open owner question (non-blocking): does a Recipe Box exe built before Phase 1 still run against the same data or sync folder? If yes, update or retire it before running Phase 2. **2026-11-15 owner answer: yes, one still runs somewhere**, so it must be updated or retired before a format-2 build touches the real data or sync folder.

### Claude's Discretion
- Ranking details, the typo-tolerance method (roadmap suggests `strsim`), index layout and the 50 ms per keystroke target.
- Wording of the restore choice dialog and the sync-settings privacy note.
- Exact layout of the detail panel and form, within `DESIGN.md`.
- Journal snapshot cadence and retention (research suggests 6 h windows, about 28 per month).

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Planning
- `.planning/ROADMAP.md` §Phase 2 — goal, success criteria, research questions, plan split 02-01..02-03
- `.planning/REQUIREMENTS.md` — TRK-01..05, FOOD-01..05, PRIV-01, PRIV-02
- `.planning/STATE.md` §Decisions, §Blockers — Phase 2 decisions and the OFF contact blocker (handled by D-09)
- `.planning/phases/01-cleanup-data-safety-and-security/01-CONTEXT.md` — damaged/newer-file handling (D-01..D-07, D-16..D-18) the journal must reuse

### Research
- `.planning/research/ARCHITECTURE.md` — journal layout, `mutate_journal`, backup/restore extension, OFF limits and cache, `foods/` and `tracker/` module boundaries, no new global state
- `.planning/research/PITFALLS.md` — known traps (dates, unknown nutrients, licences)
- `.planning/research/STACK.md`, `.planning/research/FEATURES.md`, `.planning/research/SUMMARY.md`

### Design
- `DESIGN.md` — the app's design system (follow this, not Cronometer's look)
- `referenceImages/cronometer/` — reference screenshots for food search and detail panels

### Codebase map
- `.planning/codebase/ARCHITECTURE.md`, `.planning/codebase/CONVENTIONS.md`, `.planning/codebase/CONCERNS.md`

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- `app/src/nutrition.rs`: bundled DB (`DbFood`, `by_token` index, `OnceLock` DB, `food_count`, `save_my_food`); the parsed DB and its `counts` (piece weights) and `ml=` density feed `foods::portions`.
- `app/data/foods.tsv` (about 12.8k rows today, per 100 g with `ml=`/piece columns) and `app/tools/build_foods.py`: extend to FNDDS + CNF 2026 (run with `python -I`).
- `app/src/model.rs` `MyFood` (serving, serving_g, serving_ml, per_serving, source) and `Nutrition` (seven `f32` fields today).
- `app/src/labels.rs` `open_food_facts` / `off_product`: existing OFF product parsing to reuse for online search results.
- `app/src/storage.rs`: `write_atomic` (line 235), `Problem` (line 70), `check_unlocked`, `snapshot_unless_recent`, `BackupFile` (line 524), `read_backup`; journal reuses these.
- `desktop/src/lib/SettingsPage.svelte`: current My Foods list and editor (`blankFood`, `nFields`, `saveFood`, `deleteFood`); move to the new Foods page.
- `desktop/src/lib/Segmented.svelte`, `Dialog.svelte`, `Icon.svelte`, `Sidebar.svelte`: building blocks for the Foods page.

### Established Patterns
- Writes go through `mutate` / `mutate_keeping_undo` (`desktop/src-tauri/src/lib.rs:332,360`); add `mutate_journal` for journal writes, without reloading the library.
- Commands return `Result<T, String>` with full-sentence messages; typed one-line wrappers in `desktop/src/lib/api.ts`.
- Never hold the state lock across a network call (clone, `spawn_blocking`, re-lock).
- `localStorage` per-viewer preferences wrapped in try/catch (`remembered` / `remember` in `App.svelte`).

### Integration Points
- `Section` type in `desktop/src/lib/api.ts:49` and `Sidebar.svelte` for the new Foods page.
- `invoke_handler` in `desktop/src-tauri/src/lib.rs` for new food/journal commands.
- Backup/restore commands and the Settings sync section for the tracker extension and privacy note.

</code_context>

<specifics>
## Specific Ideas

- Typo example that must work: "chiken brest" finds chicken breast near the top.
- Result row example: "Chicken breast, roasted · USDA · 165 kcal · P 31 C 0 F 3.6 per 100 g".
- The owner tracks macros by weighing food (high-protein bowls, seitan, protein powder), so grams must always be one click away.

</specifics>

<deferred>
## Deferred Ideas

None. The discussion stayed within the phase scope.

</deferred>

---

*Phase: 02-tracker-data-and-food-database*
*Context gathered: 2026-11-14*
