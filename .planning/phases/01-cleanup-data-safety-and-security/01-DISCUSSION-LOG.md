# Phase 1: Cleanup, Data Safety and Security - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-11-13
**Phase:** 01-cleanup-data-safety-and-security
**Areas discussed:** Damaged library screen, Newer-version read-only, Classic-app leftovers, Import refusals & limits

---

## Damaged library screen

| Option | Description | Selected |
|--------|-------------|----------|
| Offer a choice | Restore newest snapshot / restore a backup file / start empty; nothing saved until chosen | ✓ |
| Auto-restore newest snapshot | Load newest good snapshot quietly and say which date | |
| Start empty, tell me | Empty library plus message with damaged-file location | |

First run: **Keep samples** (other options: an empty library, or ask on first run).
Recovered-from-backup message: **One-time dialog** (other options: a banner until dismissed, or "You decide").

---

## Newer-version read-only

| Option | Description | Selected |
|--------|-------------|----------|
| Banner + browse | Permanent banner; browsing, cooking and timers work | ✓ |
| Blocking notice first | Dialog to acknowledge, then banner | |
| Refuse to open | Explanation only | |

Edits: **Refused with message** (the other option was disabling the controls).
Inbox while read-only: **Leave files in the inbox** (the other option was refusing with a message).

---

## Classic-app leftovers

| Option | Description | Selected |
|--------|-------------|----------|
| Desktop app replaces them | Repoint old shortcuts at the desktop exe | ✓ |
| Leave them, I'll tidy | No code | |
| Remove them | Delete stale shortcuts | |

`--self-test` flag: **Yes, add it** (the other option was the Settings button only).
`--screenshot`: **Drop it** (the other option was building a replacement).

---

## Import refusals & limits

| Option | Description | Selected |
|--------|-------------|----------|
| Allow http and https | Refuse only non-web schemes | ✓ |
| https only | Stricter | |

Local network hosts: **Refuse** (the other option was to allow them). Page cap: **10 MB** (the other option was "You decide"). Wording: **Plain, says why** (the other option was one short generic message).

---

## Claude's Discretion

- Redirect limit, banner and dialog wording, damaged-file name format, the app name in messages, and how the OCR path is passed.

## Deferred Ideas

- A screenshot of the Tauri window from the command line
- Opt-in LAN imports
