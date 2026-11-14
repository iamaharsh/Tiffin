# External Integrations

**Analysis Date:** 2026-11-13

The app is local-first. It has no backend server, no user accounts, no database, and no API keys. Its only network calls are outbound HTTP(S) requests to recipe sites and one public food database. Everything else is file-based.

## APIs & External Services

**Recipe websites (import):**
- Any recipe site the user types in. The app fetches the page HTML and parses JSON-LD and microdata.
  - Client: `ureq` 2 with `native-tls`, in `app/src/importer.rs` (`fetch_direct`, `fetch_bytes`).
  - Fallback: system `curl` process if the direct request fails (`app/src/importer.rs` `fetch_with_system_curl`, `fetch_bytes`).
  - Auth: none. Sends a fixed desktop-browser `User-Agent` (`BROWSER_UA` in `app/src/importer.rs`).
  - Site-specific import rules are stored in the library (`app/src/rules.rs`), with a self-test request to `https://www.<domain>/test-recipe` (`app/src/rules.rs`, line ~194).
- Entry points: `desktop/src-tauri/src/importing.rs` (`import_url`, pasted text, inbox), `app/src/ui/review.rs`, `app/src/labels.rs` (link-based nutrition lookup).

**Open Food Facts (nutrition by barcode):**
- Public product API: `https://world.openfoodfacts.org/api/v2/product/{barcode}.json`.
- Client: `ureq` in `app/src/labels.rs` (`open_food_facts`), 20 s timeout.
- Auth: none. Sends `User-Agent: RecipeBox/0.1 (desktop recipe manager)`.
- Used from the label/barcode entry in Settings (`desktop/src/lib/SettingsPage.svelte` `food-lookup` input).

**Video playback links:**
- YouTube and Vimeo URLs are built and opened in the system browser, not embedded. `app/src/cooking.rs` builds `https://www.youtube.com/watch?v=...&t=...s` and `https://vimeo.com/...#t=...s`. No YouTube or Vimeo API is called.

**Open external links:**
- `desktop/src-tauri/src/lib.rs` `open_link` command. Accepts only `http://` or `https://` addresses without whitespace or quotes, then opens them with the system opener via `cooking::open_external` (`app/src/cooking.rs`: `explorer` on Windows, `open` on macOS, `xdg-open` elsewhere).

**Windows OCR (nutrition label photos):**
- Not a web service. `app/src/labels.rs` writes a PowerShell script to the temp folder and runs `powershell.exe` to call `Windows.Media.Ocr.OcrEngine` on the photo (local, offline).

**Claude (inbox, not an API):**
- No Anthropic or Claude API calls exist in the code. "Send from Claude" is a folder integration: a Claude client (Claude Code, desktop app with file access, etc.) writes recipe files into the inbox folder, or runs `recipe_box --import <file or link>`.
  - Inbox setup and README: `app/src/inbox.rs` (`inbox_dir`, `setup_inbox`, `claude_instructions`, `README_NAME`).
  - Accepted formats: recipe JSON (`json_to_item`), a web link (`looks_like_url`), or a `.url` shortcut file (`[InternetShortcut]`).
  - Command-line handoff: `app/src/main.rs` (`--import`).

**Health trackers (export only):**
- Cronometer, MyFitnessPal, and a generic JSON file. No upload API is used.
  - `app/src/health.rs` writes a per-recipe CSV or JSON file into a tracker outbox folder (`Documents/Recipe Box Tracker Exports/<service>`).
  - Service home pages are only shown as links (`app/src/health.rs` `service_url`).
  - The code comment notes that these services have no public upload API for desktop apps.

## Data Storage

**Databases:**
- None. No SQL or NoSQL database and no ORM.

**Library file (primary store):**
- `library.json` in the data folder, `%APPDATA%\RecipeBox\` (`app/src/storage.rs` `data_dir()`, `library_path()`).
- Written atomically (temp file, then rename) by `storage::Store::save` (`app/src/storage.rs`).
- Serialized with `serde_json` (`app/src/model.rs` types: `Library`, `Recipe`, `Nutrition`, `GroceryList`, `PantryItem`, `MyFood`, `RuleHealth`, and others).

**History snapshots:**
- `history/` folder under the data folder. Taken before risky operations and at most every 600 s (`SNAPSHOT_MIN_GAP` in `app/src/storage.rs`). Used for Version History rollback.

**Photos:**
- Stored on local disk in the photos folder under the data folder (`app/src/storage.rs` `photos_dir()`, `save_photo_bytes`).
- Served to the webview via a custom `photo://` URI scheme (`desktop/src-tauri/src/lib.rs`, `register_uri_scheme_protocol("photo", ...)`). Only safe file names are allowed (`safe_photo_name`).

**Backups:**
- Single-file `.recipebox` backups (`BACKUP_EXT` in `app/src/storage.rs`) written to `Documents/Recipe Box Backups` (`backups_dir()`), with photos included (`backup_with_photos`).

**Folder sync (file-based, no server):**
- Sync file `recipe-box-sync.json` in a user-chosen folder (`SYNC_FILE` in `app/src/storage.rs`). Merges libraries by item identity, newest change wins (`merge_libraries`, `sync_folder`). Photos synced alongside (`sync_photos`).
- Auto-sync every 300 s with exponential retry back-off (`AUTO_SYNC_SECS`, `sync_retry_delay` in `app/src/storage.rs`).
- Suggested folders detected on the machine: `%OneDrive%\Recipe Box` and `Documents\..\Dropbox\Recipe Box` (`desktop/src-tauri/src/settings.rs` `settings_info`). The sync provider itself (OneDrive, Dropbox, etc.) is not called by the app; it syncs the folder on its own.

**File Storage:**
- Local filesystem only.

**Caching:**
- None. Photos are served with `Cache-Control: max-age=31536000` by the custom protocol (`desktop/src-tauri/src/lib.rs`).

## Authentication & Identity

**Auth Provider:**
- None. Single-user local app.
- Per-user single instance: a localhost TCP socket on `127.0.0.1` with a random port and token stored in `instance-<user>.txt` in the data folder (`app/src/instance.rs`). Only the same Windows user can reach it.
- Tauri single-instance plugin (`tauri-plugin-single-instance`) is also used in `desktop/src-tauri/src/lib.rs` to forward a second launch's arguments.

## Monitoring & Observability

**Error Tracking:**
- None. No Sentry or similar SDK.

**Logs:**
- No logging framework. Errors are returned to the UI as strings. Some background work writes to the temp folder (e.g., the OCR script in `app/src/labels.rs`).

**Self-test:**
- In-app self-test (`app/src/selftest.rs`) runs built-in checks from the Settings window.

**Update channel:**
- `UpdateChannel` (Stable or Beta) is stored in settings (`app/src/model.rs`) and shown in Settings (`app/src/ui/settings.rs`). No update-check network call was found in the code; updates are not fetched automatically.

## CI/CD & Deployment

**Hosting:**
- Not applicable. Distributed as a local desktop build. Build outputs: `desktop/dist/` (Vite) and Tauri bundles from `desktop/src-tauri/` (`bundle.targets = "all"`).

**CI Pipeline:**
- None detected. No `.github/workflows` directory was found in the repository.

**Desktop shortcut:**
- Created through PowerShell `WScript.Shell` on the user's Desktop (`app/src/shortcut.rs`).

## Environment Configuration

**Required env vars:**
- None required. Optional/system variables read: `APPDATA`, `XDG_DATA_HOME`, `HOME`, `USERPROFILE`, `USERNAME`, `USER`, `OneDrive`, `OneDriveConsumer`.

**Secrets location:**
- No secrets or API keys are used. No `.env` file was found. Nothing in the code needs a credential.

## Webhooks & Callbacks

**Incoming:**
- None. The only listener is the localhost single-instance socket (`app/src/instance.rs`), which accepts launch arguments from the same user only. It is not a webhook.

**Outgoing:**
- None. No webhooks are sent. Outbound requests are limited to recipe-page fetches, pictures, and the Open Food Facts lookup listed above.

## Security Notes

- Tauri CSP (`desktop/src-tauri/tauri.conf.json`): `default-src 'self'`; `img-src 'self' data: photo: http://photo.localhost`; `connect-src ipc: http://ipc.localhost`. The webview cannot make arbitrary network requests.
- Tauri capabilities (`desktop/src-tauri/capabilities/default.json`) grant only `core:default` to window `main`.
- External links accept only `http(s)` (`desktop/src-tauri/src/lib.rs` `web_address`) because they are passed to the system opener.
- Recipe-web-address input is normalized to `https://` and rejects `file:`, `javascript:`, and whitespace (`desktop/src-tauri/src/importing.rs` `web_url`, with tests).
- The `reg query` call in `app/src/ingredients.rs` reads the Windows decimal separator from `HKCU\Control Panel\International`. Read-only.

---

*Integration audit: 2026-11-13*
