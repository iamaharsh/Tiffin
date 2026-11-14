---
phase: "01"
slug: "cleanup-data-safety-and-security"
status: verified
# threats_open = count of OPEN threats at or above workflow.security_block_on severity (the blocking gate)
threats_open: 0
asvs_level: 1
created: "2026-11-14"
---

# Phase 01 — Security

> Per-phase security contract: threat register, accepted risks, and audit trail.
> Register taken from the `<threat_model>` blocks of 01-01..01-08 PLAN.md; every SUMMARY reports no new threat flags.

---

## Trust Boundaries

| Boundary | Description | Data Crossing |
|----------|-------------|---------------|
| disk → crate | library.json, .bak, history/, backups and the sync file may be truncated, locked, from a newer build or changed mid-write | the user's whole library (high) |
| webview → Tauri commands | recovery commands (rollback, restore_backup, start_empty) are callable by any script in the window | library-replacing actions (high) |
| web page → importer → curl / network | links, og:image, JSON-LD images, DNS answers and redirects are attacker-controlled | URLs, downloaded bodies (medium) |
| filesystem paths → PowerShell | OCR image paths and shortcut/exe paths cross into a script interpreter | file paths that may hold quotes (medium) |
| other programs → inbox / command line | Claude, scripts and "Open with" drop files and pass `--import` | recipe drafts (low) |
| working tree → git | the first source commit decides what could leave the machine | local logs, build output (medium) |
| skill text → Claude → shell | the recipe-box skill command runs on the user's computer | a command line (low) |

---

## Threat Register

| Threat ID | Category | Component | Severity | Disposition | Mitigation | Status |
|-----------|----------|-----------|----------|-------------|------------|--------|
| T-01-01 | Tampering | Store::load / save, load_state | high | mitigate | damaged file copied aside and verified; NO_SAFETY_COPY lock (app/src/storage.rs, tests load_damaged_keeps_the_file_and_locks, uncopyable_damage_stays_locked) | closed |
| T-01-02 | Tampering | .bak rotation in Store::save | high | mitigate | rotation only from a file this process wrote or a good re-read (storage.rs damaged_main_never_becomes_the_bak, damage_found_later_never_reaches_the_bak; lib.rs mutate_after_outside_damage_keeps_the_bak) | closed |
| T-01-03 | Tampering | older build re-saving a newer library / .bak / sync file | high | mitigate | TooNew read-only (storage.rs newer_library_opens_read_only_and_is_not_rewritten, missing_main_with_newer_bak_stays_read_only, newer_sync_file_is_not_merged; lib.rs newer_library_refuses_every_change) | closed |
| T-01-04 | Denial of service | save interrupted by power cut | medium | mitigate | sync_all before rename in write_atomic (storage.rs) | closed |
| T-01-05 | Information disclosure | baseline git commit | medium | mitigate | .gitignore has target/, node_modules/, dist/, *.log, usage.json, /referenceImages/; git ls-files shows none tracked | closed |
| T-01-06 | Tampering | rollback, restore_backup, start_empty | low | mitigate | known-list path checks; replace_library through can_replace (storage.rs, lib.rs) | closed |
| T-01-07 | Denial of service | take_inbox while locked | low | mitigate | early return when store.problem is set (desktop/src-tauri/src/importing.rs take_inbox) | closed |
| T-01-08 | Elevation of privilege | curl_hop arguments | high | mitigate | DASH_LINK refusal, -q, `--` before URL (importer.rs curl_reads_the_link_as_a_link) | closed |
| T-01-09 | Information disclosure | file:// and other schemes | high | mitigate | http/https only, --proto-redir, redirect re-check (importer.rs refuses_non_web_links, redirect_targets_are_checked) | closed |
| T-01-10 | Information disclosure | SSRF to localhost / home network | high | mitigate | vet_host every hop, pinned address, --noproxy (importer.rs local_and_private_hosts_are_refused) | closed |
| T-01-11 | Denial of service | huge bodies, slow servers, redirect loops | medium | mitigate | size caps, --max-filesize, timeouts, MAX_REDIRECTS (importer.rs) | closed |
| T-01-12 | Spoofing | user:password@host links | low | mitigate | USER_IN_LINK refusal (importer.rs) | closed |
| T-01-13 | Tampering | OCR script / path in temp folder | medium | mitigate | -EncodedCommand, path via RECIPEBOX_OCR_IMAGE (labels.rs ocr_path_never_enters_the_script) | closed |
| T-01-14 | Elevation of privilege | planted curl.exe on PATH | low | mitigate | prefer %SystemRoot%\System32\curl.exe (importer.rs) | closed |
| T-01-15 | Information disclosure | labels::open_food_facts own ureq call | low | accept | see Accepted Risks | closed |
| T-01-16 | Tampering | instance guard removed while classic exe exists | medium | mitigate | shortcuts repointed; tauri_plugin_single_instance (lib.rs); classic target and exe removed | closed |
| T-01-17 | Tampering | shortcut.rs PowerShell scripts | medium | mitigate | values via env vars only (shortcut.rs powershell_values_never_become_script) | closed |
| T-01-18 | Repudiation | behaviour living only in app/src/ui/ | medium | mitigate | inventory ported; app/src/ui/ and main.rs removed | closed |
| T-01-19 | Denial of service | Claude --import pointing at deleted exe | low | mitigate | inbox README names recipe-box-desktop (inbox.rs); UAT test 5 passed | closed |
| T-01-20 | Information disclosure | --self-test output | low | accept | see Accepted Risks | closed |
| T-01-21 | Tampering | backup_now, add_photo, send_all_to_tracker while damaged | high | mitigate | check_unlocked before writes (settings.rs damaged_library_is_never_backed_up; storage.rs read_only_store_never_syncs) | closed |
| T-01-22 | Tampering | review fixes in App.svelte / Sidebar.svelte | low | mitigate | lock enforced in Rust (check_unlocked, can_replace); UAT tests 1–2 passed | closed |
| T-01-23 | Denial of service | synced recipe-box skill reverting | low | mitigate | skill points at the README rewritten on every start | closed |
| T-01-24 | Information disclosure | absolute user paths in skill and docs | low | accept | see Accepted Risks | closed |
| T-01-25 | Repudiation | grocery tests only in classic binary | medium | mitigate | tests moved into app/src/groceries.rs (6 #[test]) | closed |
| T-01-26 | Tampering | pre-built classic exe in app/target | medium | mitigate | no recipe_box.exe under app/target; format guard; UAT test 3 passed | closed |
| T-01-27 | Tampering | stale classic exe after instance check removed | medium | mitigate | cargo clean; exe absent; shortcuts repointed (UAT test 3) | closed |
| T-01-28 | Denial of service | --import / inbox route broken by deletion | low | mitigate | verified after cargo clean (UAT test 5 passed) | closed |
| T-01-29 | Tampering | restore/rollback of a newer-build backup or snapshot | high | mitigate | ensure_not_newer before replace_library (settings.rs newer_backup_or_snapshot_is_refused_and_nothing_changes) | closed |
| T-01-30 | Tampering | save over a library.json replaced by a newer file | medium | mitigate | TooNew arm in save sets read_only (storage.rs newer_file_appearing_behind_our_back_is_not_overwritten); UAT test 2 passed | closed |
| T-01-31 | Tampering | start_empty on a healthy library | medium | mitigate | refused unless Problem::Damaged (settings.rs start_empty_only_unlocks_a_damaged_library) | closed |
| T-01-32 | Tampering | sync over an unreadable shared sync file | high | mitigate | only NotFound counts as first sync (storage.rs unreadable_sync_file_is_not_overwritten) | closed |
| T-01-33 | Denial of service | damaged dialog offering a newer backup, now refused | low | accept | see Accepted Risks | closed |
| T-01-SC1..SC8 | Tampering | npm/cargo installs (8 plans) | low | accept | see Accepted Risks | closed |

*Status: open · closed · open — below high threshold (non-blocking)*
*Severity: critical > high > medium > low — only open threats at or above workflow.security_block_on count toward threats_open*
*Disposition: mitigate (implementation required) · accept (documented risk) · transfer (third-party)*

---

## Accepted Risks Log

| Risk ID | Threat Ref | Rationale | Accepted By | Date |
|---------|------------|-----------|-------------|------|
| AR-01 | T-01-15 | fixed https host, path of 8–14 digits checked by is_barcode; no user URL reaches it; moves onto the shared download function in Phase 5 (05-01) | plan 01-03 | 2026-11-14 |
| AR-02 | T-01-20 | self-test runs on the built-in sample library and prints no user data | plan 01-04 | 2026-11-14 |
| AR-03 | T-01-24 | skill is outside the repo and already held these paths; repo docs use relative paths | plan 01-07 | 2026-11-14 |
| AR-04 | T-01-33 | refusal tells the user to update; the dialog's other choices remain and nothing changes | plan 01-08 | 2026-11-14 |
| AR-05 | T-01-SC1..SC8 | no crate or npm package added in this phase; existing lockfiles only (eframe/rfd removed) | plans 01-01..01-08 | 2026-11-14 |

*Accepted risks do not resurface in future audit runs.*

---

## Security Audit Trail

| Audit Date | Threats Total | Closed | Open | Run By |
|------------|---------------|--------|------|--------|
| 2026-11-14 | 41 | 41 | 0 | /gsd-secure-phase (L1 grep-depth, orchestrator; auditor skipped per short-circuit) |

---

## Sign-Off

- [x] All threats have a disposition (mitigate / accept / transfer)
- [x] Accepted risks documented in Accepted Risks Log
- [x] `threats_open: 0` confirmed
- [x] `status: verified` set in frontmatter

**Approval:** verified 2026-11-14
