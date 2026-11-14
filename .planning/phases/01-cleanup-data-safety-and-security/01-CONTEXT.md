# Phase 1: Cleanup, Data Safety and Security - Context

**Gathered:** 2026-11-13
**Status:** Ready for planning

<domain>
## Phase Boundary

The Tauri desktop app becomes the only front end (egui app, `main.rs`, `ui/`, eframe/rfd deleted). The library is never overwritten by sample data, by a damaged-file rotation, or by an older build re-saving a newer file. Imported URLs can only be http/https web addresses and cannot reach local files, local networks, or act as curl options. Requirements: CLEAN-01..05, SAFE-01..05, SEC-01..03. Plan order is fixed by ROADMAP.md (01-01 load states, 01-02 newer-version guard, 01-03 download function + OCR, 01-04 to 01-06 egui removal after 01-01 to 01-03, 01-07 skill, docs and UI review).

</domain>

<decisions>
## Implementation Decisions

### Damaged library (SAFE-01..03)
- **D-01:** If `library.json` and `library.json.bak` are both unreadable, set the damaged file aside under a dated name (e.g. `library-damaged-<date>.json`), then show a notice with its location and three choices: restore the newest saved version from `history/`, restore a backup file, or start an empty library. **Nothing is saved until the user picks one.** Reuse the existing `snapshots` / `restore_backup` commands.
- **D-02:** A true first run (no `library.json`) still creates the sample library, as today. The sample library is only ever used for the Missing state, never for Damaged.
- **D-03:** Main file damaged but `.bak` good → load from `.bak`, keep the damaged file under a dated name, and show a **one-time dismissable dialog**: main file was damaged, kept as `<name>`, loaded from backup, recent changes may be missing. A damaged file is never rotated into `.bak` (`write_atomic` currently copies whatever is at `path` into `.bak`; fix this).

### Newer-version library (SAFE-04)
- **D-04:** The app opens normally in read-only mode with a **permanent banner** ("saved by a newer version x.y; you can look but not change anything; update to edit"). Browsing, cooking view and timers work. The banner can take the layout spot of the removed "classic window open" banner.
- **D-05:** Edit actions stay visible and are **refused with the read-only message**. Reuse the error path that `CLASSIC_OPEN` uses today in `mutate` (a new constant replaces it). No per-screen disabling. — **Reversibility:** reversible
- **D-06:** While read-only, inbox files and `--import` drops are **left in the inbox untouched** and picked up after the update. Nothing is deleted or consumed.
- **D-07:** The existing `format` field (every library already stores `"format": 1`) decides "too new", not `app_version` string equality and not a new `schema_version` field. A file with `format` greater than this build's is opened read-only. Bump `format` only for changes an older build would lose. An older file still triggers the existing pre-update snapshot. **User chose this on 2026-11-14, so the plan needs no checkpoint for it.** — **Reversibility:** one-way. Once shipped, every later build must keep reading `format` with this meaning.
- **D-16:** library.json missing and library.json.bak readable: restore from `.bak` and show the one-time recovered notice (D-03). Samples are used only when neither file exists. SAFE-01 in REQUIREMENTS.md is reworded to match (user approved 2026-11-14).
- **D-17:** In a newer-version library, items this build can't parse are hidden. The banner says some items can't be shown, and the file on disk is never touched. No placeholders (user accepted 2026-11-14).
- **D-18:** The damaged-library notice has four buttons: restore the newest saved version, restore the newest backup, choose a backup file, start empty. This extends D-01 (user approved 2026-11-14).

### Classic-app leftovers (CLEAN-01..03)
- **D-08:** On start, the desktop app finds Desktop and Start-menu "Recipe Box" shortcuts that point at the old `recipe_box.exe` and **repoints them at itself** (reuse `shortcut::shortcut_places`). Leave shortcuts that point elsewhere alone.
- **D-09:** Add a `--self-test` flag to the desktop exe that runs `selftest::run_all`, prints the results and exits with code 1 on any failure. The Settings button stays.
- **D-10:** Drop `--screenshot` with the egui window. No replacement this phase.
- **D-19:** Drop the classic `--view` and `--create-shortcut` flags with `main.rs`. Recipe Box no longer creates desktop shortcuts itself; the installer does (D-08 repointing stays) (user approved 2026-11-14).

### Import refusals and limits (SEC-01..02)
- **D-11:** Allow `http` and `https`; refuse every other scheme (file, ftp, data, and so on). A bare domain still gets `https://` added, as today.
- **D-12:** Refuse hosts on the user's machine or home network: localhost, loopback, private ranges (10/8, 172.16/12, 192.168/16), link-local, and the IPv6 equivalents. Check the target of every redirect too, not just the first URL. LAN imports (Mealie/Tandoor at home) are knowingly given up.
- **D-13:** Page download cap is **10 MB**. Pictures keep their 15 MB cap.
- **D-14:** Refusal messages are full sentences that say why, e.g. "Tiffin only imports from web pages (http or https). This link starts with file://." The style matches `storage.rs`; shared strings are constants.
- **D-15:** All checks live in the one shared download function in `importer` that both `fetch` and `fetch_bytes` go through, including the curl fallback (`--proto =http,https`, `--proto-redir =http,https`, `--` before the URL, redirect and size limits).

### Claude's Discretion
- The redirect count limit, the exact banner and dialog wording and layout, and the damaged-file name format.
- Whether the user-facing name in messages is "Tiffin" or the current in-app name. Follow whatever name the app shows today.
- How the OCR helper passes the image path (an argument or an environment variable, never text inside the script) (SEC-03).

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Scope and requirements
- `.planning/ROADMAP.md` (Phase 1): goal, success criteria, the plan breakdown and the plan order
- `.planning/REQUIREMENTS.md`: CLEAN-01..05, SAFE-01..05, SEC-01..03
- `.planning/PROJECT.md`: the Key Decisions table (delete egui, Tiffin naming) and the constraints (data safety, security)

### Research
- `.planning/research/SUMMARY.md`, `.planning/research/PITFALLS.md`, `.planning/research/ARCHITECTURE.md`: the code-level egui removal order and the load-state design

### Codebase maps
- `.planning/codebase/CONCERNS.md`: known data-safety and security holes
- `.planning/codebase/ARCHITECTURE.md`, `.planning/codebase/CONVENTIONS.md`: the `mutate` pattern, error strings and the duplicate module declarations

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- `Store::load` / `write_atomic` (`app/src/storage.rs:55-92`): load currently returns `Option` and falls back to `.bak` silently. It becomes the four-state load. `write_atomic` copies to `.bak` without checking.
- `load_state` (`desktop/src-tauri/src/lib.rs:555`): swaps in `sample_library` on any `None`. This is the overwrite bug.
- `snapshots`, `restore_backup` commands (`desktop/src/lib/api.ts:142-144`): the recovery choices in D-01.
- `CLASSIC_OPEN` and the `mutate` refusal (`desktop/src-tauri/src/lib.rs:28, 333`): the template for the read-only refusal in D-05.
- `settings::self_tests` (`desktop/src-tauri/src/lib.rs:705`) and `selftest::run_all`: used for D-09.
- `shortcut::shortcut_places` / `create_desktop_shortcut` (`app/src/shortcut.rs`): used for D-08.
- Desktop `--import` handling already exists (`desktop/src-tauri/src/lib.rs:583`).

### Established Patterns
- `Result<T, String>` with full-sentence messages; shared message strings are constants.
- Writes go only through `mutate`; user-data writes go only through `write_atomic`.

### Integration Points
- `importer::fetch`, `fetch_bytes`, `fetch_with_system_curl`, `fetch_direct` (`app/src/importer.rs:88-140`): merge them behind one validated download function.
- `instance::is_running()` call sites: `importing.rs:278`, `lib.rs:235, 333, 553`, `settings.rs:128`. Remove all of them (CLEAN-02).

</code_context>

<specifics>
## Specific Ideas

- Example refusal: "Tiffin only imports from web pages (http or https). This link starts with file://."
- Read-only banner idea: "This library was saved by a newer version (x.y). You can look but not change anything here. Update the app to edit."

</specifics>

<deferred>
## Deferred Ideas

- A command-line or automated screenshot of the Tauri window (it replaced `--screenshot`). Do it later with WebView or Playwright if needed.
- Opt-in LAN import for self-hosted recipe servers. It is refused for now (D-12).

</deferred>

---

*Phase: 01-cleanup-data-safety-and-security*
*Context gathered: 2026-11-13*
