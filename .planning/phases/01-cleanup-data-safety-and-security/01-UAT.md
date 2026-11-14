---
status: testing
phase: 01-cleanup-data-safety-and-security
source: [01-VERIFICATION.md]
started: 2026-11-14T22:00:00Z
updated: 2026-11-14T22:00:00Z
---

## Current Test

number: 1
name: Damaged and recovery dialogs in the real webview
expected: |
  With library.json truncated in a scratch data folder (--data-dir), the sidebar banner shows, the dialog names the kept copy's location, Restore the Newest Backup and Start an Empty Library work, focus stays in the dialog, and long paths wrap.
awaiting: user response

## Tests

### 1. Damaged and recovery dialogs in the real webview
expected: With library.json truncated in a scratch data folder (--data-dir), the sidebar banner shows, the dialog names the kept copy's location, Restore the Newest Backup and Start an Empty Library work, focus stays in the dialog, and long paths wrap.
result: [pending]

### 2. Newer-version library banner, including the save-time lock added by 01-08
expected: Copy a library into a scratch folder and start with --data-dir. While it is open, edit library.json to set format 2 and app_version 9.0.0. Favourite a recipe, then another. The first shows the read-only message, the second is refused straight away, the sidebar banner names 9.0.0, and library.json is unchanged with no library.json.bak made from it. Separately start on a library.json that already has format 2: recipes can be viewed, every edit is refused.
result: [pending]

### 3. Real inbox and shortcut migration on first launch of the new exe
expected: Old Recipe Box shortcuts that targeted recipe_box.exe now target recipe-box-desktop.exe; an exe started from target\debug or target\release must not repoint them (see WR-05).
result: [pending]

### 4. Label photo OCR through the UI with a path containing spaces and quotes
expected: The nutrition numbers are read.
result: [pending]

### 5. After cargo clean, an inbox or --import recipe arrives in the desktop app as a review (SC5)
expected: From PowerShell in desktop run npm.cmd run tauri dev. Save a recipe link as a .url file into Documents\Recipe Box Inbox, and separately run recipe-box-desktop.exe --import <link or recipe json>. Within a few seconds a review for the recipe appears in the window. The inbox README names recipe-box-desktop.exe.
result: [pending]

## Summary

total: 5
passed: 0
issues: 0
pending: 5
skipped: 0
blocked: 0

## Gaps
