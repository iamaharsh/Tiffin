---
phase: "04"
slug: "targets-exercise-and-body"
status: verified
# threats_open = count of OPEN threats at or above workflow.security_block_on severity (the blocking gate)
threats_open: 0
asvs_level: 1
block_on: high
created: "2026-11-30"
written: after the phase
---

# Phase 04 — Security

> Per-phase security contract: threat register, accepted risks, and audit trail.

Written on 2026-11-30, ten days after the phase closed, against the code as it is now (0.5.4 plus the
uncommitted number and matching fixes, which touch none of the files below). The register comes from the
threat tables of plans 04-01 to 04-10. The check is ASVS L1 (grep level): each mitigation's code or named
test was found in the tree.

Suites on 2026-11-30: crate 384 passed (2 ignored), portable build 369, desktop commands 67,
`npm run check` 0 errors over 185 files, `npm run check:ui` all passed, desktop shell 27 passed. Doc tests cannot run on this toolchain.

---

## Trust Boundaries

| Boundary | Description | Data Crossing |
|----------|-------------|---------------|
| Page → command | Targets, exercise and body commands take numbers, days, ids and names from the web view | User-entered values (untrusted) |
| Command → journal and profile files | Writes land in month files and `profile.json` | Health data (data-safety critical) |
| Backup and sync | Backups carry the tracker; the sync folder must not | Health data leaving the data folder |
| Downloaded PDF → `mets.tsv` | The Compendium table is built offline | Third-party content |

---

## Threat Register

| Threat ID | Category | Component | Severity | Disposition | Evidence found | Status |
|-----------|----------|-----------|----------|-------------|----------------|--------|
| T-04-01 | Tampering | target and body inputs | high | mitigate | height 50 to 272 cm (`tracker/goals.rs:395`), kcal 1 to 10,000 (`goals.rs:288`), mass and length limits (`body.rs:51`), future days refused (`body.rs:253`, test `log_refuses_impossible_and_future`) | closed |
| T-04-02 | Tampering | journal 3 / profile 2 formats | high | mitigate | tests `format_2_month_gains_exercise_and_body_after_a_history_copy`, `profile_read_never_dirties_it` | closed |
| T-04-03 | Tampering | bad `effective_from` in a restored file | medium | mitigate | records failing `Day::parse` are skipped (`goals.rs:771-773`) | closed |
| T-04-04 | Denial of service | templates | low | mitigate | `MAX_TEMPLATES` 20, `MAX_TEMPLATE_NAME` 40 (`goals.rs:552`) | closed |
| T-04-05 | Tampering | targets draft | high | mitigate | `targets::save` refuses when the preview has a problem (`targets.rs:637`); add-back 0 to 100 (`targets.rs:414`) | closed |
| T-04-06 | Information disclosure | sync-folder backup | high | mitigate | sync copy passes no journal (`src-tauri/src/settings.rs:81`); test `sync_folder_backup_has_no_journal` | closed |
| T-04-07 | Tampering | restoring a newer format | high | mitigate | `check_bundle` (`tracker/journal.rs:619`); test asserts a newer profile is refused (`commands/src/settings.rs:781-789`) | closed |
| T-04-08 | Tampering | target moved without consent | medium | mitigate | tests `drift_is_offered_never_applied`, `accept_update_dates_a_new_target` | closed |
| T-04-09 | Script injection | TargetsPage, MacroEditor, TemplateDialog | medium | mitigate | no `{@html}` anywhere in `desktop/src` | closed |
| T-04-10 | Data loss | unsaved Targets draft at update | medium | mitigate | `holdsUnsaved(targetsDirty)` (`App.svelte:325`) | closed |
| T-04-11 | Tampering | `build_mets.py` over the PDF | medium | mitigate | PDF SHA-256 in the header, temp file checked before `os.replace` (`tools/build_mets.py:255-282`) | closed |
| T-04-12 | Tampering | exercise inputs | high | mitigate | minutes 1,440, kcal 10,000, MET 30, 3,000 kcal/hour (`tracker/exercise.rs:18-21`); `Day::parse` before writes | closed |
| T-04-13 | Denial of service | custom activities | low | mitigate | 60-character names, 200 activities (`exercise.rs:22-23`) | closed |
| T-04-14 | Licence integrity | MET values | medium | mitigate | test `table_and_spot_checks`; header says values are unaltered | closed |
| T-04-15 | Script injection | DiaryPage and exercise dialogs | medium | mitigate | no `{@html}` | closed |
| T-04-16 | Tampering | typed minutes and kcal | low | transfer | validated in the crate (T-04-12) | closed |
| T-04-17 | Tampering | body inputs | high | mitigate | limits (`body.rs:51-53`), `Day::parse` and `FUTURE_DAY` (`body.rs:252-254`) | closed |
| T-04-18 | Denial of service | custom measures | low | mitigate | 40-character names, 30 measures, duplicates refused with `NAME_TAKEN` (`body.rs:349-448`) | closed |
| T-04-19 | Information disclosure | body values in logs | low | mitigate | no `println!`, `eprintln!` or `log::` in `app/src/tracker` | closed |
| T-04-20 | Script injection | BodyPage, LogMeasurementDialog, LineChart | medium | mitigate | no `{@html}` | closed |
| T-04-21 | Tampering | typed body values | low | transfer | validated in the crate (T-04-17) | closed |
| T-04-22 | Script injection | weight and measure dialogs | medium | mitigate | no `{@html}` | closed |
| T-04-23 | Tampering | stray target change from Log Weight | medium | mitigate | `acceptTargetUpdate` is called only by the two Update Target buttons (`LogWeightDialog.svelte:159`, `TargetsPage.svelte:495`) | closed |
| T-04-24 | Licence disclosure | `mets.tsv` in the public repo | medium | accept | the plan kept it private until the maintainers replied; the owner chose on 2026-11-29 to publish without a reply (AR-04-01) | closed |
| T-04-25 | Tampering | `contrast-check.mjs` | low | accept | dev-time tool over repository files | closed |
| T-04-SC | Tampering | package installs | low / high | accept / mitigate | only `d3-scale` 4.0.3 and `@types/d3-scale` 4.0.9, exact versions, owner approved 2026-11-20; only `scaleLinear` is imported | closed |

*Status: open · closed*
*Disposition: mitigate (implementation required) · accept (documented risk) · transfer (handled elsewhere)*

---

## Accepted Risks Log

| Risk ID | Threat Ref | Rationale | Accepted By | Date |
|---------|------------|-----------|-------------|------|
| AR-04-01 | T-04-24 | The 2024 Compendium table is published without written permission, credited and marked as outside the MIT licence. The licence asks that values not be altered; they are not. The permission email in 04-09-PLAN.md is unsent and still says the public app leaves the table out | owner | 2026-11-29 |
| AR-04-02 | T-04-25 | Dev-time tool only | plan 04-10 | 2026-11-20 |
| AR-04-03 | T-04-SC | No other dependency added | plans 04-01..10 | 2026-11-20 |

---

## Audit Trail

| Date | Threats | Closed | Open | By |
|------|---------|--------|------|----|
| 2026-11-30 | 26 ids | 26 | 0 | Claude (grep-level check, no independent auditor) |
