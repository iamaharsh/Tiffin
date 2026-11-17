---
phase: "03"
slug: "food-diary"
status: verified
# threats_open = count of OPEN threats at or above workflow.security_block_on severity (the blocking gate)
threats_open: 0
asvs_level: 1
block_on: high
created: "2026-11-17"
---

# Phase 03 — Security

> Per-phase security contract: threat register, accepted risks, and audit trail.

The register comes from the `<threat_model>` blocks of plans 03-01 to 03-04, which were written at plan time. The check is ASVS L1 (grep level): each mitigation's code or named test was found in the tree. The suites pass: app 189, desktop 54, `npm run check` 0 errors (2026-11-17). No SUMMARY raised a threat flag.

---

## Trust Boundaries

| Boundary | Description | Data Crossing |
|----------|-------------|---------------|
| Page → Tauri command | Diary commands take day strings, food keys, amounts, units, uids and quick-add text from the web view | User-entered text and numbers (untrusted) |
| Command → journal files | Diary writes land in the journal month files, never in library.json | The user's food diary (data-safety critical) |
| Older build ↔ newer month file | An older Tiffin build can open month files a newer one wrote | Diary entries and complete flags |

---

## Threat Register

| Threat ID | Category | Component | Severity | Disposition | Mitigation | Status |
|-----------|----------|-----------|----------|-------------|------------|--------|
| T-03-01 | Tampering | `log_food` / `quick_add` inputs | medium | mitigate | `Day::parse`, finite > 0 amounts (`tracker/diary.rs:46`), test `amounts_and_bad_days_are_refused` | closed |
| T-03-02 | Tampering | diary writes reaching library.json | high | mitigate | no library write helper in `src-tauri/src/diary.rs`; tests `logging_a_food_writes_only_the_journal`, `quick_add_writes_only_the_journal` | closed |
| T-03-03 | Tampering | history rewritten by later edits | high | mitigate | frozen basis; tests `logged_values_stay_frozen`, `logging_a_recipe_freezes_its_serving` | closed |
| T-03-04 | Denial of service | quick-add label and figures | low | mitigate | label cut to 80 chars (`tracker/diary.rs:77`), non-finite/negative refused (`:74`) | closed |
| T-03-05 | Spoofing | entry uid collisions | low | mitigate | 128-bit hasher ids with `shortcut:` note (`tracker/diary.rs:28`) | closed |
| T-03-06 | Information disclosure | diary search text | low | accept | no network call in either diary.rs | closed |
| T-03-07 | Tampering | failed save left in memory | high | mitigate | `discard_unsaved` in `mutate_journal`; tests `failed_change_is_not_kept_in_memory`, `failed_write_leaves_the_day_as_saved` | closed |
| T-03-08 | Tampering | stale undo after restore | high | mitigate | undo slot on `Journal`; test `undo_slot_follows_the_last_good_save`; the `AppState.undo` field is the existing grocery/pantry slot, not a diary one | closed |
| T-03-09 | Tampering | edit rewriting history from live food | high | mitigate | tests `edit_keeps_the_frozen_basis`, `entry_key_measures_against_the_frozen_basis` | closed |
| T-03-10 | Tampering | `entry:<day>:<uid>` keys from the page | medium | mitigate | day parsed and routed via `Day::month()`; uid matched in-day only | closed |
| T-03-11 | Tampering | older build re-saving format-2 months | medium | mitigate | `JOURNAL_FORMAT = 2` (`tracker/journal.rs:18`); test `format_1_month_loads_and_is_written_as_format_2` | closed |
| T-03-12 | Denial of service | `log_planned` picks | low | mitigate | test `log_planned_refuses_bad_picks` | closed |
| T-03-13 | Spoofing | planned meal → wrong recipe | low | mitigate | resolved to recipe uid at log time; test `log_planned_is_one_undo_step` | closed |
| T-03-14 | Tampering | names rendered in diary pages | medium | mitigate | no raw HTML tag in DiaryPage, AddFoodDialog, QuickAddDialog | closed |
| T-03-15 | Information disclosure | Add Food search text | low | mitigate | one `offSearch(` caller in the UI | closed |
| T-03-16 | Tampering | food logged on the UTC day | medium | mitigate | no `toISOString`/`Date.parse` in DiaryPage | closed |
| T-03-17 | Tampering | page showing an unsaved change | medium | mitigate | `role="alert"` inline errors in DiaryPage, AddFoodDialog, QuickAddDialog + day reload | closed |
| T-03-18 | Tampering | accidental Ctrl+Z undo | medium | mitigate | gated key handler (`DiaryPage.svelte:188`); server `NO_UNDO` refusal | closed |
| T-03-19 | Tampering | same planned meal logged twice | low | accept | by design (UI-SPEC R-13); one undoable batch | closed |
| T-03-20 | Denial of service | double presses on save/log | low | mitigate | `busy` flag in EditEntryDialog and PlannedMealsDialog | closed |
| T-03-21 | Tampering | names in EditEntryDialog, PlannedMealsDialog | low | mitigate | no raw HTML tag in either file | closed |
| T-03-SC | Tampering | npm/pip/cargo installs | low | accept | no package added in any 03 plan | closed |

*Status: open · closed · open — below high threshold (non-blocking)*
*Severity: critical > high > medium > low — only open threats at or above workflow.security_block_on count toward threats_open*
*Disposition: mitigate (implementation required) · accept (documented risk) · transfer (third-party)*

---

## Accepted Risks Log

| Risk ID | Threat Ref | Rationale | Accepted By | Date |
|---------|------------|-----------|-------------|------|
| AR-03-01 | T-03-06 | Diary search is local; Open Food Facts only on the existing user-pressed search | plan 03-01 | 2026-11-17 |
| AR-03-02 | T-03-19 | Logging a planned meal twice is allowed by design and undoable | plan 03-04 | 2026-11-17 |
| AR-03-03 | T-03-SC | No dependency added | plans 03-01..04 | 2026-11-17 |

*Accepted risks do not resurface in future audit runs.*

---

## Security Audit Trail

| Audit Date | Threats Total | Closed | Open | Run By |
|------------|---------------|--------|------|--------|
| 2026-11-17 | 22 | 22 | 0 | gsd-secure-phase (orchestrator, L1 grep) |

---

## Sign-Off

- [x] All threats have a disposition (mitigate / accept / transfer)
- [x] Accepted risks documented in Accepted Risks Log
- [x] `threats_open: 0` confirmed
- [x] `status: verified` set in frontmatter

**Approval:** verified 2026-11-17
