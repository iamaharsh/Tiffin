---
phase: 01-cleanup-data-safety-and-security
plan: 03
subsystem: security
tags: [rust, importer, curl, ssrf, powershell, ocr]

requires:
  - phase: 01-01
    provides: "baseline commit of the app/ source"
provides:
  - "importer::check_web_url and one download path (ureq and curl hops) behind fetch and fetch_bytes"
  - "http/https only, no leading dash, no user:password, every redirect re-checked (max 5), 10 MB page and 15 MB picture caps"
  - "is_local, vet_host and NOT_LOCAL: no download reaches this computer or the home network, and both backends connect only to the checked address"
  - "label OCR as -EncodedCommand with the image path in RECIPEBOX_OCR_IMAGE; no script file, no execution-policy override"
affects: [01-04, 01-05, 01-06, phase-05]

actuals:
  tokens: 7100
  tasks: 3
  commits: 3
plan_head_before: 120314a4e8c3dd0cb0d26c11c1770aaf487916eb
plan_head_after: a114419867cde1b43b787df13f5d78fb320b88c4

tech-stack:
  added: []
  patterns:
    - "The link is parsed once by ureq's own parser (request_url().as_url()), so the check and the request read it the same way; no new crate"
    - "curl only ever runs through curl_args: -q first, --proto/--proto-redir =http,https, --max-redirs 0, --resolve to the checked address, then -- and the link"
    - "A path crosses into PowerShell only through an environment variable, never script text or arguments"

key-files:
  created: []
  modified:
    - app/src/importer.rs
    - app/src/labels.rs
    - desktop/src-tauri/src/importing.rs

key-decisions:
  - "Redirects are followed by download(), never by ureq or curl (redirects(0), --max-redirs 0), so each target gets the scheme, userinfo and local-address checks"
  - "A name is resolved once (vet_host); ureq gets a resolver that returns only that address and curl gets --resolve, so a name cannot pass as public and then connect to a local address"
  - "The OCR script catches its own errors and writes the plain message to stderr, because an encoded command otherwise puts errors on stderr as CLIXML"

requirements-completed: [SEC-01, SEC-02, SEC-03]

coverage:
  - id: D1
    description: "file://, ftp://, data:, javascript: and other non-web links, dash-led links and user:password links are refused before any download, by fetch and fetch_bytes alike"
    requirement: SEC-01
    verification:
      - kind: unit
        ref: "app importer::tests::refuses_non_web_links"
        status: pass
    human_judgment: false
  - id: D2
    description: "A redirect target is judged like a typed link (file:// and ftp:// refused), at most 5 redirects"
    requirement: SEC-02
    verification:
      - kind: unit
        ref: "app importer::tests::redirect_targets_are_checked"
        status: pass
    human_judgment: false
  - id: D3
    description: "curl gets -q first, --proto/--proto-redir =http,https, --max-redirs 0, --resolve for a name, and the link last after --; no -L"
    requirement: SEC-02
    verification:
      - kind: unit
        ref: "app importer::tests::curl_reads_the_link_as_a_link"
        status: pass
    human_judgment: false
  - id: D4
    description: "Localhost, loopback, private, link-local, unspecified and IPv4-mapped addresses are refused, by literal and by name, with no network traffic"
    requirement: SEC-01
    verification:
      - kind: unit
        ref: "app importer::tests::local_and_private_hosts_are_refused"
        status: pass
    human_judgment: false
  - id: D5
    description: "Ordinary recipe pages and their pictures still download (bbcgoodfood, simplyrecipes)"
    verification:
      - kind: command
        ref: "RECIPE_URLS=... cargo test --lib live_sites -- --ignored --nocapture (title and picture bytes printed for both sites)"
        status: pass
    human_judgment: false
  - id: D6
    description: "OCR path never enters script text or arguments; a picture in a folder with a space, apostrophe, right quote and brackets reads"
    requirement: SEC-03
    verification:
      - kind: unit
        ref: "app labels::tests::ocr_path_never_enters_the_script, ocr_reads_a_picture_whose_path_has_spaces_and_quotes"
        status: pass
    human_judgment: false
  - id: D7
    description: "A real nutrition-label photo still fills the My Foods form in the running app"
    verification: []
    human_judgment: true
    rationale: "Needs a real label photo and the Windows OCR engine in the running webview; the plan's human-check was not run by the executor (the test uses a blank picture, so it proves launch and path handling, not recognition quality)"

duration: 46min
completed: 2026-11-14
status: complete
---

# Phase 1 Plan 03: Checked Downloads and OCR Summary

**One download path for pages and pictures that allows only http/https, re-checks every redirect, refuses this computer and the home network, and gives curl hardened arguments; label OCR now runs as an encoded command with the path in an environment variable.**

## Performance

- **Duration:** 46 min (2026-11-14T15:31Z to 16:17Z)
- **Tasks:** 3 (Task 1 tracer, Tasks 2 and 3 auto)
- **Files modified:** 3 source files

## Accomplishments

- `check_web_url` is the single judge of a link: a leading `-` gives DASH_LINK, any scheme but http/https gives ONLY_WEB plus "This link starts with file://." (so `localhost:8080/x` and `example.com:8443/a` are read as host and port), user:password gives USER_IN_LINK, a bare domain gets `https://`. The result is the parser's normalised form (`http://2130706433/` becomes `http://127.0.0.1/`).
- `fetch` and `fetch_bytes` keep their signatures and both call `download`. Each hop is checked (`check_web_url`, then `vet_host`), tried with ureq (no redirects, 25 s) and then with the system curl, and a 3xx goes back to the loop through `redirect_target`. Past 5 redirects: TOO_MANY_REDIRECTS. Pages stop at 10 MB, pictures at 15 MB, with a message.
- The two old curl call sites (`fetch_bytes` fallback and `fetch_with_system_curl`) are gone. `Command::new("curl")` now appears once in the whole crate and shell, and prefers `%SystemRoot%\System32\curl.exe`.
- `is_local` / `vet_host`: the name is looked up once, any local answer refuses with NOT_LOCAL, and ureq (resolver closure) and curl (`--resolve`) connect only to that address, so DNS rebinding between check and connect is closed. `--noproxy "*"` keeps curl off proxies like ureq.
- The desktop `web_url` now calls `check_web_url` first, so the real app shows the specific refusal (file://, dash, user name) for typed links and inbox links.
- `labels.rs`: no `recipebox-ocr.ps1`, no `-ExecutionPolicy`; PowerShell gets `-NoProfile -NonInteractive -EncodedCommand` and the PNG path in `RECIPEBOX_OCR_IMAGE`. The temp PNG has a per-call name and is deleted on every path.

## Test counts

| Suite | Before (01-02) | After |
|-------|----------------|-------|
| app lib | 66 passed, 2 ignored | 72 passed, 2 ignored |
| app bin | 68 passed, 2 ignored | 74 passed, 2 ignored |
| desktop lib | 14 passed | 14 passed |

New tests: `refuses_non_web_links`, `redirect_targets_are_checked`, `curl_reads_the_link_as_a_link`, `local_and_private_hosts_are_refused` (importer); `ocr_path_never_enters_the_script`, `ocr_reads_a_picture_whose_path_has_spaces_and_quotes` (labels). The live check ran against two real sites and downloaded their pictures (35 141 and 127 433 bytes). The curl hop was also run by hand with the exact argument list (`--resolve`, `-w`) against a real page (200) and a redirecting one (301 with `redirect_url`).

## Task Commits

1. **Task 1 (tracer): one checked download path** - `bf34601`
2. **Task 2: refuse this computer and the home network on every hop** - `4f29d08`
3. **Task 3: label OCR as an encoded command** - `a114419`

**Tracer gate:** Task 1's `<verify>` is automated-only and `human_verify_mode` is `end-of-phase`, so it was re-run end to end after the commit (named tests, `--all-targets`, live sites) before Task 2 started; all green.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 2 - Missing critical] The desktop shell's own pre-check hid the new refusals**
- **Found during:** Task 1
- **Issue:** `importing.rs::web_url` rejected `file:///` with "That doesn't look like a web address" before `fetch` ran, so the typed link never got the full sentence naming the scheme, and the dash and user:password cases were judged by a looser rule.
- **Fix:** `web_url` calls `importer::check_web_url` first and keeps its own dotted-host check and message for the rest (its existing test still passes).
- **Files modified:** desktop/src-tauri/src/importing.rs (not in the plan's `files_modified`)
- **Commit:** bf34601

**2. [Rule 1 - Bug] An encoded PowerShell command reports errors as CLIXML**
- **Found during:** Task 3, running the script by hand with a bad path
- **Issue:** with `-EncodedCommand` the error stream is CLIXML (`#< CLIXML ...`), so "Windows couldn't read the picture: ..." would have shown XML. `-OutputFormat Text` does not change stderr.
- **Fix:** the script sets `$ProgressPreference = 'SilentlyContinue'` and wraps its body in `try { } catch { [Console]::Error.WriteLine(<message>); exit 1 }`. The plan said "script unchanged except the path source"; this is the one addition.
- **Files modified:** app/src/labels.rs
- **Commit:** a114419

**3. [Rule 2 - Missing critical] Slightly wider "local" range than the plan lists**
- **Issue:** the plan's list leaves out the shared range 100.64.0.0/10 (carrier-grade NAT, used by Tailscale and some home routers) and IPv4-compatible IPv6 forms.
- **Fix:** `is_local` also refuses 100.64/10 and judges any IPv6 address that wraps an IPv4 one (`to_ipv4`, which covers mapped and compatible forms) by the IPv4 rule. No listed public address changes.
- **Commit:** 4f29d08

**4. [Test correction] `example.com:443/a` normalises to `https://example.com/a`**
- My first test expected the explicit default port to stay; the parser drops it, which is the correct normal form. The test now uses port 8443 to show host:port is not read as a scheme.

**Total deviations:** 3 auto-fixed (1 Rule 1, 2 Rule 2), 1 test correction. **Impact:** none on scope; one extra file touched (importing.rs, 3 lines).

### Not done

- The plan's `<human-check>` (add a My Foods entry from a label photo in a folder with a space and apostrophe in the running app) was **not run**: the executor can't drive the webview. Recorded as `human_judgment: true` (D7) for end-of-phase UAT.

## Issues Encountered

- `cargo test` doctests need rustdoc, which this toolchain lacks; every run used `--all-targets` or `--lib`.
- `app/src/labels.rs` and `desktop/src-tauri/src/importing.rs` are CRLF in the working tree (`core.autocrlf`), `importer.rs` is LF; edits kept each file's own endings.
- Known limits, not fixed here:
  - curl's `--max-filesize` only applies when the server states a length; a chunked stream is stopped by `--max-time 25` and the size is checked on the body file afterwards, so a hostile server can fill up to 25 seconds of disk. The ureq path caps at `max + 1` bytes exactly.
  - `labels::open_food_facts` still makes its own ureq call to a fixed host (T-01-15, accepted); Phase 5 (05-01) moves it onto `download`.
  - `restore_backup` and `rollback` still read a newer-format file without checking `format` (carried over from 01-02); not part of this plan.

## Known Stubs

None.

## Threat Flags

None. No new endpoint or file access; the changes only narrow what the importer may open and remove the OCR script file.

## Next Phase Readiness

Ready for 01-04 (egui removal). `fetch` and `fetch_bytes` keep their signatures, so the classic window code that still calls them compiles until 01-05 and 01-06 remove it.

## Self-Check: PASSED

- Modified files found on disk: app/src/importer.rs, app/src/labels.rs, desktop/src-tauri/src/importing.rs.
- Commits `bf34601`, `4f29d08`, `a114419` are ancestors of HEAD; `git rev-list --count` from the recorded base gives 3.
- Acceptance greps: `Command::new("curl")` in importer.rs 1 (and none elsewhere in app/src or desktop/src-tauri/src); `pub fn check_web_url` 1; `"--proto-redir"` 2; `"-q"` 3; `"--"` 3; `redirects(0)` 2; `10 * 1024 * 1024` 1; `^url` in app/Cargo.toml 0; `fn is_local` 1; `fn vet_host` 1; `.resolver(` 1; `"--resolve"` 1; `fn local_and_private_hosts_are_refused` 1; `recipebox-ocr.ps1` 0; `ExecutionPolicy` 0; `EncodedCommand` 3; `RECIPEBOX_OCR_IMAGE` 4.
- `cargo test --manifest-path app/Cargo.toml --all-targets`, `cargo test --manifest-path desktop/src-tauri/Cargo.toml --all-targets` and the live site check are green.
