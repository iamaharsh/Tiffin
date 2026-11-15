---
phase: "02"
slug: "tracker-data-and-food-database"
status: verified
# threats_open = count of OPEN threats at or above workflow.security_block_on severity (the blocking gate)
threats_open: 0
asvs_level: 1
block_on: high
created: "2026-11-15"
---

# Phase 02 — Security

> Per-phase security contract: threat register, accepted risks, and audit trail.

The register comes from the `<threat_model>` blocks of plans 02-01 to 02-08 (written at plan time). The check is ASVS L1 (grep level): each mitigation's code or named test was found in the tree, and the test suites pass (app 137, desktop 32, 2026-11-15).

---

## Trust Boundaries

| Boundary | Description | Data Crossing |
|----------|-------------|---------------|
| Disk: journal and library files | Month files, profile.json and library.json can be damaged, newer-format or hand-edited | Diary, body and recipe data (personal, health) |
| Backups and the sync folder | Backup files come from anywhere on restore; the sync folder leaves this PC | Recipe library; diary and profile (must stay on this PC) |
| Webview to Tauri commands | The page sends restore choices, My Food values and search text | Untrusted values into crate rules |
| Network: Open Food Facts | Outbound search and barcode lookups; contributor-written responses | Search text, User-Agent contact address; product names and nutrition |
| Imported web pages | JSON-LD nutrition from recipe pages | Untrusted numbers |
| Build time: food source archives | USDA and Health Canada downloads run through `build_foods.py` | The shipped `foods.tsv` |
| Older app builds | A build that predates the format guard may re-save the library | Unknown values rewritten as 0 |

---

## Threat Register

| Threat ID | Category | Component | Severity | Disposition | Mitigation | Status |
|-----------|----------|-----------|----------|-------------|------------|--------|
| T-02-01 | Tampering | `Journal::save_dirty` over a damaged month file | high | mitigate | quarantine copy before write, never rotated into .bak; tests `damaged_month_is_quarantined_not_rotated`, `damage_found_at_save_is_copied_first` (journal.rs) | closed |
| T-02-02 | Tampering | newer-format month/profile re-saved | high | mitigate | `newer_than` check, file locked; test `newer_month_is_not_rewritten` | closed |
| T-02-03 | Tampering | older build re-saving library.json | high | mitigate | `LIBRARY_FORMAT = 2` so Phase 1 guard opens it read-only; tests `format1_library_loads_as_format2` (storage.rs), `older_backup_is_saved_in_this_format` (lib.rs) | closed |
| T-02-04 | Tampering | month key used as a file name | medium | mitigate | `is_month_key` checked in `month`/`month_mut` before any path join (journal.rs:204); test `parse_day_rejects_bad_dates` | closed |
| T-02-05 | Information disclosure | sync-folder backup carrying diary | high | mitigate | `backup_into` passes `journal: None` for sync; test `sync_folder_backup_has_no_journal` | closed |
| T-02-06 | Tampering | hostile month key in a backup on restore | high | mitigate | `check_bundle` rejects bad keys before the swap; test `bad_diary_in_backup_changes_nothing` | closed |
| T-02-07 | Tampering | restore "everything" overwriting the diary | high | mitigate | journal copied to `journal\history\restore-<stamp>\` first; test `restore_everything_copies_journal_first` | closed |
| T-02-08 | Tampering | newer-format diary in a backup | medium | mitigate | refused with `NEWER_BACKUP` (settings.rs tests 549, 780) | closed |
| T-02-09 | Tampering | restore `scope` from the webview | low | mitigate | only `recipes`/`everything`/absent; else "Unknown restore choice." (settings.rs:237, test 711) | closed |
| T-02-10 | Tampering | downloaded source archives | high | mitigate | SHA-256 checked by hand at download, separate empty folders, `python -I` (02-03 SUMMARY lines 50, 55, 122). Note: the `build_foods.py` docstring claims the script checks hashes; it does not (review IN-01, open) | closed |
| T-02-11 | Tampering | wrong numbers in foods.tsv | medium | mitigate | per-source minimum counts, blank-is-unknown parse test; counts 18,387 rows verified in 02-VERIFICATION.md | closed |
| T-02-12 | Repudiation | licence and provenance of food data | low | mitigate | each release, hash and licence in the TSV header (build_foods.py:55-58) | closed |
| T-02-13 | Denial of service | slow search from odd queries | low | mitigate | 50-result cap; test `search_is_fast` | closed |
| T-02-14 | Tampering | negative / NaN / infinite amount | low | mitigate | test `zero_or_empty_amount_is_all_unknown_and_negative_is_refused` | closed |
| T-02-15 | Information disclosure | data sent to Open Food Facts | medium | mitigate | fixed https host; `user_agent()` used only for Open Food Facts (off.rs:62 search, labels.rs:242 barcode lookup) | closed |
| T-02-16 | Denial of service | request flood, IP ban | high | mitigate | `Limiter` inside `off_search`; test `online_search_respects_the_limit_and_keeps_local_results` | closed |
| T-02-17 | Denial of service | oversized or malformed response | medium | mitigate | 8 s timeout, no redirects, 2 MB read cap (off.rs:59, 80) | closed |
| T-02-18 | Tampering | wrong contributor nutrition saved to My Foods | medium | mitigate | `is_suspect` flag, draft not ready (off.rs:156, 163) | closed |
| T-02-19 | Information disclosure | health queries in logs | medium | mitigate | no `println!`/`eprintln!`/`dbg!` in off.rs or foods.rs (grep: none) | closed |
| T-02-20 | Denial of service | UI freeze on slow network | low | mitigate | `spawn_blocking` (foods.rs:163) | closed |
| T-02-21 | Information disclosure | search text sent while typing | medium | mitigate | `api.offSearch` called only in `searchOnline()` (FoodSearch.svelte:97) | closed |
| T-02-22 | Tampering | product names rendered as markup | low | mitigate | no `{@html}` anywhere in desktop/src (grep: none) | closed |
| T-02-23 | Tampering | invalid My Food values | medium | mitigate | `check_food` before `mutate` (settings.rs:420); test `my_food_check_names_the_field` | closed |
| T-02-24 | Tampering | blank box saved as 0 | medium | mitigate | no `calories: 0` seeding in Svelte (grep: none) | closed |
| T-02-25 | Tampering | review fixes weakening a locked rule | low | mitigate | conflicting findings listed, not applied (02-REVIEW-DISPOSITION.md) | closed |
| T-02-26 | Tampering | format upgrade when its snapshot fails | medium | mitigate | upgrade only after snapshot Ok; test `failed_update_snapshot_blocks_the_format_upgrade`; remainder accepted (AR-02) | closed |
| T-02-27 | Tampering | Settings editor saving untouched boxes as 0 | medium | mitigate | blank nutrients; the editor moved to FoodForm in 02-07 (no zero seeding) | closed |
| T-02-28 | Tampering | estimate rewrite without a snapshot | medium | mitigate | rewrite only after snapshot Ok; test `failed_snapshot_keeps_the_old_estimates` | closed |
| T-02-29 | Tampering | ESTIMATOR_VERSION 4 rewrite | medium | mitigate | same snapshot gate, hand-typed recipes skipped; test `failed_snapshot_keeps_the_old_estimates` | closed |
| T-02-30 | Tampering | stored recipe nutrition reinterpreted on load | high | mitigate | tests `old_plain_recipe_nutrition_loads_as_known` (model.rs), `old_library_nutrition_loads_and_hand_typed_stays` (lib.rs) | closed |
| T-02-31 | Tampering | page JSON-LD nutrition values | low | mitigate | test `page_nutrition_leaves_missing_values_unknown` (importer.rs). Review 08-IN-03 (thousands separator, no upper bound) is a correctness note, open | closed |
| T-02-32 | Tampering | pre-02-08 build re-saving a 02-08 library | medium | mitigate | owner precondition: uninstall or repoint the pre-Phase-1 exe before any 02-08 build opens `%APPDATA%\RecipeBox` (STATE.md lines 117, 121, 129). Not done yet; the real library is still format 1 and all runs use `--data-dir` copies | open — below high threshold (non-blocking) |
| T-02-SC | Tampering | package installs (02-01 to 02-08) | low (high for `strsim` in 02-04) | accept / mitigate | only `strsim 0.11.1` from crates.io added (app/Cargo.lock:955, checksum present); 02-08 added `serde_json` as a desktop dev-dependency, already in the lockfile | closed |

*Status: open · closed · open — below high threshold (non-blocking)*
*Severity: critical > high > medium > low — only open threats at or above workflow.security_block_on count toward threats_open*
*Disposition: mitigate (implementation required) · accept (documented risk) · transfer (third-party)*

---

## Accepted Risks Log

| Risk ID | Threat Ref | Rationale | Accepted By | Date |
|---------|------------|-----------|-------------|------|
| AR-01 | T-02-SC | No new package except `strsim` (audited in 02-RESEARCH) and an existing `serde_json` as a dev-dependency | plan threat models 02-01 to 02-08 | 2026-11-15 |
| AR-02 | T-02-26 | In the one session where the upgrade snapshot fails, the file stays format 1, so a My Food saved with blanks reads as 0 in an older build. Needs a failing history folder and an older build together | plan 02-01 threat model | 2026-11-15 |

*Accepted risks do not resurface in future audit runs.*

---

## Security Audit Trail

| Audit Date | Threats Total | Closed | Open | Run By |
|------------|---------------|--------|------|--------|
| 2026-11-15 | 33 | 32 | 1 (T-02-32, medium, non-blocking) | /gsd-secure-phase 2 (orchestrator, ASVS L1 grep check) |

---

## Sign-Off

- [x] All threats have a disposition (mitigate / accept / transfer)
- [x] Accepted risks documented in Accepted Risks Log
- [x] `threats_open: 0` confirmed
- [x] `status: verified` set in frontmatter

**Approval:** verified 2026-11-15. T-02-32 stays open until the owner retires the pre-Phase-1 exe.
