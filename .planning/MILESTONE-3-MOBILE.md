# Milestone 3: Tiffin on phones (MOB-01, MOB-02, SYNC-01)

Status: PLAN ONLY, drafted 2026-12-09. Nothing is built. The owner picked "Mobile milestone" as the next work on 2026-12-09. Items marked (judgment) are my recommendation and unverified until Phase 1 proves them.

## Goal

Tiffin on Android and iOS with the same recipes, diary and targets as desktop, live camera scanning of barcodes and nutrition labels, and (later) calories burned from the phone's health platform. Local-first like the other two builds: no accounts, no server that holds recipes or health data.

## What already exists (checked 2026-12-09)

- All rules live in the `recipe_box` crate (`app/`), with the `native` feature holding `ureq`/`native-tls`, PowerShell OCR, inbox and shortcut code. The shared command crate (`desktop/commands/`) is Tauri-free and used by both the desktop shell and the web build.
- The Svelte UI reaches the backend only through `desktop/src/lib/api.ts`.
- The web build runs the same logic as WebAssembly with data in the browser (OPFS). It is the proof that the crate is portable.
- Desktop already syncs through a user-chosen folder (OneDrive, Dropbox) and moves data between devices with one-file backups. Known merge bugs are SYNC-01.
- Out of scope per REQUIREMENTS.md: accounts, ads, streaks and gamification, QR codes.

## Approach (judgment)

**Tauri 2 mobile shell, reusing the desktop command layer natively.** The phone app is a third shell around `tiffin-commands` and the same Svelte screens, with real files on the phone (no OPFS).

Why not wrap the web build (Capacitor or similar): the web build depends on cross-origin isolation (COOP/COEP headers) and a synchronous OPFS bridge, which a phone webview with a custom scheme is unlikely to give cleanly, and iOS webview OPFS behaviour would need its own proof. Capacitor does have ready health plugins, so this is a real trade-off, to be settled by the Phase 1 spike, not assumed.

What the search on 2026-12-09 showed:
- There is an official `tauri-plugin-barcode-scanner` (2.4.4, Feb 2026) for Android and iOS. It scans EAN-13 and other formats. Android camera access has needed a manual manifest line for some people (an anecdote, verify).
- There is no Tauri plugin for Health Connect or HealthKit. Capacitor, Flutter and Cordova have them. For Tauri this means a small custom Kotlin plugin and a custom Swift plugin.
- Label OCR on desktop is Windows OCR through PowerShell. A phone needs its own (Google ML Kit on Android, Apple Vision on iOS), again as small custom plugins, or the manual form as the fallback the web build already uses.

## Hard constraints

- **iOS cannot be built or signed on this Windows PC.** It needs a Mac with Xcode and an Apple developer account. Plan Android first and keep every phase iOS-safe (no Android-only logic in the shared crates).
- **TLS on Android.** The `native` feature uses `native-tls`, which on Android wants OpenSSL. The mobile build probably needs a rustls path for `ureq`. Phase 1 must settle this first.
- Same data-safety rules as desktop: atomic writes, snapshots before format changes, nothing lost or overwritten, URLs from pages untrusted.
- OS background limits: phones can kill the app mid-save, so the existing `write_atomic` and snapshot paths matter more, not less.

## Phases (coarse, thin slices, each shippable to the owner's own phone)

1. **Android spike.** `tauri android init`; get `recipe_box` and `tiffin-commands` compiling for `aarch64-linux-android` (settle TLS); open the existing UI in an emulator or phone; read and write a library in the app's private folder; run the crate tests. Output: a go/no-go note on Tauri mobile versus wrapping the web build, plus the list of Windows-only calls still reached.
2. **Phone-sized UI.** Touch targets, bottom navigation instead of the sidebar, safe areas, keyboard handling, back gesture, dark mode. Screens stay the same; the check is the existing accessibility bar.
3. **Camera scanning (MOB-01).** Live barcode scanning with the barcode plugin feeding the existing lookup chain (database, Open Food Facts, label photo, manual). Label photo to nutrition via an on-device text recognizer, with the manual form as the fallback. Real barcode and label photos from the owner double as test data (see the open scanning issues in 05-UAT).
4. **Sync (SYNC-01).** First fix the known merge bugs (deleted items return, meals link to the wrong recipe) in `merge_libraries` with tests. Then give the phone a way to stay in step with desktop (see decision 2). Journal files are per month, so merging them needs its own rule: never lose a diary entry.
5. **Health platform (MOB-02).** Read steps and active calories from Health Connect (Android), later HealthKit (iOS), as an input to burned calories, with consent screens and the same privacy rule: nothing leaves the device.
6. **iOS build.** Same shell on a Mac; only after Android is in daily use.

## Owner decisions (2026-12-09)

1. **Android and iOS both.** The owner has a 9th-generation iPad (iPadOS 27.2.1) to test on. An iPad is a device to run and test on, not a build machine: building and signing the iOS app still needs a Mac with Xcode (a rented cloud Mac or a CI macOS runner works if the owner has none). Android is first.
2. **Self-hosted sync service with accounts, so a user does not have to keep files on their devices.** This changes two earlier rules, so they are recorded here instead of being assumed:
   - REQUIREMENTS.md lists "Accounts" as out of scope, and the web privacy page promises no recipes or health data on any server. A sync service holds user data on a server. Proposed way to keep the spirit of both: the app stays fully usable offline with no account, as today; signing up is optional and only turns sync on; data is end-to-end encrypted on the device before upload, so the server holds only encrypted blobs. The privacy page and the "Accounts" line in REQUIREMENTS.md must be rewritten when this ships. **Confirmed by the owner 2026-12-09: end-to-end encryption with a recovery key.** "Forgot password" then means the synced copy can't be read unless the recovery key is kept; the devices keep their own data.
   - Needs its own phase: account sign-up and sign-in, per-user storage, the merge rule (SYNC-01 fixes first), rate limits, backups of the server, deletion of an account and all its data on request.
3. **Store accounts: Play Store and App Store** (both paid; Apple needs the Apple Developer Program, about a year at a time, and a Mac or macOS runner to upload). **Decided 2026-12-09: prepare the Play Store paperwork now** (release signing, listing, data safety answers, Health Connect declaration, privacy page for the phone app); the owner creates the account and submits. Only the data safety answers and privacy page change when the sync service arrives. Drafted in `.planning/PLAY-STORE.md` (listing, data safety, health declaration, signing steps, blocking checklist); release signing in `gen/android/app/build.gradle.kts` (from a git-ignored `keystore.properties`), a keep rule for the label and Health Connect bridges in `proguard-rules.pro`, and an Android section on the privacy page. Still to do before submitting: the package-name decision, the Health Connect rationale screen showing the privacy policy, a release build tested on the emulator, and the privacy page live with a web release.
4. **Tauri mobile versus wrapping the web build:** Phase 1's spike decides.
5. **iOS (decided 2026-12-09): the iPad uses the web version (tiffin.fyi in Safari, added to the Home Screen) for now.** No Mac, no Apple fee. The native iOS app (cloud Mac or macOS build service, Apple Developer Program, Apple Vision and HealthKit bridges) waits.

## Risks

- TLS and Android cross-compile of the crate (Phase 1).
- Custom Kotlin and Swift plugins for OCR and health data are new native code with no desktop equivalent; each needs its own tests on a real device.
- The sync design is the biggest data-loss risk in the milestone; it gets the same snapshot and read-only-when-unsure rules as the desktop format guard.
- Store review for a health-adjacent app (privacy labels, health-data permission text) is slow and needs the privacy page to match the app.
- iOS is gated on hardware the owner may not have.

## Next step

Phase 1 (the Android spike). Checked 2026-12-09: this PC has no Java, Android Studio, SDK or NDK. The four Android Rust targets were added with rustup that day. Setup steps were given to the owner in the session; once `ANDROID_HOME`, `NDK_HOME` and `JAVA_HOME` are set, run `npx tauri info` in `desktop/` and then `npx tauri android init`.

## Phase 1 result (2026-12-09): GO for Tauri mobile

- `tauri android init` done; the debug APK builds for aarch64 and x86_64 and runs on the Android 37 emulator: the Svelte UI loads and reads a library from the app's own folder, no crash in logcat.
- TLS: the shell builds `recipe_box` without `native` on Android, so there are no online food lookups on the phone yet. Add a rustls path for `ureq` (Phase 3).
- Desktop-only calls now gated with `#[cfg(desktop)]` in `desktop/src-tauri/src/`: inbox, shortcut, updater, single-instance and the `take_inbox`, `setup_inbox` and update commands. The Svelte UI still calls them, so the phone UI (Phase 2) must skip those calls.
- Not yet checked: saving a change on the phone, the crate tests on Android, a real phone.
- The Windows GNU-linker note on `cdylib` was not tested; the default MSVC desktop `cargo check` passes.

## Phase 2 result (2026-12-09): phone UI done, checked on the emulator

- Bottom tabs (Home, Diary, Recipes, Groceries, More) with the old sidebar as a drawer; side panes stack; two-column recipe grid; dialogs are near-full-width sheets; 44px controls on touch screens; the tab bar hides while typing.
- The Android activity pads for the status bar, gesture bar and keyboard (the web view reports no safe-area insets). Dark mode follows the phone.
- The back gesture closes the drawer, Cook mode, an open recipe, and the editor (which still asks before discarding edits). Dialogs ignore it.
- `api.noDesktop` (web or phone) hides the inbox, shared-folder sync, updater and Windows wording; the phone is updated by its store.
- Not checked: a real phone or iPad, the Reports and Body charts, Pantry, the Meal Plan calendar, icon-only buttons under 44px.

## Phase 3 result (2026-12-09): live barcode scanning works; label OCR not started

- No plugin was needed for barcodes. The existing live-camera dialog (`getUserMedia` plus the Rust decoder) runs in the Android web view once `CAMERA` is declared; Android shows its own permission prompt. Not yet tried with a real barcode, only the emulator's virtual scene.
- Online lookups: `recipe_box` has a `rustls` feature (ureq's built-in rustls with bundled roots) that Android uses instead of `native`. Proven with a live HTTPS page import. The Open Food Facts lookup itself was not run, because it asks for a contact email first.
- Label photo to nutrition works on Android (2026-12-09). ML Kit (bundled Latin model, offline) reads the text through a small Kotlin bridge (`TiffinOcr.kt`, exposed to the page with `onWebViewCreate`, not a full Tauri plugin); the crate parses it with the same `parse_label_text` as a Windows photo (`labels::from_texts`, tried upright and turned round). Checked on the emulator with a rendered US label: all eight values matched. Real photos of real packs are still needed. iOS needs its own bridge (Apple Vision).
- Still open: the Open Food Facts barcode lookup needs the owner's contact email in Settings before it will run, so it has not been exercised on the phone.

## Phase 4 progress (2026-12-09): merge bugs fixed; no sync service yet

- `merge_libraries` fixes, with tests in `storage.rs`: deleted pantry items, grocery lists, meals, menus and My Foods no longer return (tombstones keyed by name, recorded centrally in `mutate_keeping_undo`; Undo or re-adding drops the tombstone); pulled meals and menu entries are re-pointed at the right recipe by uid; a pulled item whose id is taken gets a new id, and a newer copy keeps our id.
- Desktop never calls `sync_folder`, so nothing user-visible changes yet. Tombstones are plain `(key, time)` pairs in the existing field, so no format bump.
- Journal merge rule (`journal::merge_month`, `merge_profile`): records join by uid and nothing is dropped; the later change wins (a delete counts as a change; ties break on content so both devices agree); complete days are unioned; two live body measurements for one day and measure resolve to the later one, the other soft-deleted; the profile keeps ours and unions custom activities and measures. Undo of an add is now a soft delete, so a sync can't bring it back.
- `journal::sync_with_folder(journal, shared_dir)` merges every month and the profile both ways with a shared `journal` folder; unreadable, too-new or locked files are left untouched and named. Tested, but **not called from anywhere**: the diary is health data, so putting it in a OneDrive or Dropbox folder must be an opt-in setting (off by default), "Delete all health data" must also delete the shared copy, and the privacy page must say so. Owner to confirm before it is wired to Settings. **Decided 2026-12-09: stays off until the sync service exists** (a phone app can't use a OneDrive or Dropbox folder this way, so folder sync only joins computers; the phone needs the service).
- Still open: the sync service itself (decision 2; end-to-end encryption confirmed 2026-12-09). The folder wiring stays off until it exists.

## Phase 5 progress (2026-12-09): Health Connect steps and active kcal, display only (Android)

- Owner decision: show only. The phone's steps and active kcal appear under Exercise on the Diary day; they never change the budget or a logged exercise (Health Connect's active kcal already include any workout, so adding them would double count). No journal format change, nothing stored.
- Read-only Kotlin bridge `TiffinHealth.kt` (aggregate of steps and active calories for the local day, `null` = no data, never 0), the page side `phoneHealth.ts`, a line in `DiaryPage.svelte`. Manifest: the two READ permissions, the rationale intent (Android 13 and older) and the `ViewPermissionUsageActivity` alias (14+). `minSdk` stays 24 (`tools:overrideLibrary`); phones below 26 have no Health Connect and the line is simply absent.
- Checked on the Android 37 emulator: the Diary offers the button, Android's permission screen lists both reads, and after Allow the line reads "no steps or activity recorded" (the emulator holds no data). Not checked: real step data, a phone below Android 14, the Play Console health-data declaration and privacy-page wording (needed before a store release).
- Open: iOS HealthKit; the store declaration.

## Phone UI follow-up (2026-12-09)

- Checked on the emulator: Meal Plan (week, month), Pantry, Reports and Body (empty states only), the More drawer.
- Fixed: the Meal Plan title was cut off by the Day/Week/Month switch (it now has its own row), and each week meal was a full-width picture (now a compact row with a 48px photo). Icon-only buttons ("more" dots, previous/next arrows) are 44px on touch screens, and the dots are bolder.
- Not checked: the Reports and Body charts with real data (the emulator diary is empty), and a real phone or iPad.

## Phone data folder fix (2026-12-09)

- **Bug found while seeding the emulator:** on Android the data folder resolved to `./RecipeBox` relative to `/`, which an app cannot write, so nothing the app changed was saved on the phone (Phase 1's "reads and writes a library" check had not exercised a save). `MainActivity` now sets `XDG_DATA_HOME` and `HOME` to the app's private files folder before the native code starts, so the library, journal, history snapshots and backups live under `files/RecipeBox` (and `files/Documents` for backups).
- Checked: `library.json` and a history snapshot now appear there. With about 40 days of seeded diary, exercise and weight entries, the Reports donut and nutrient table and the Body trend chart and table all fit the phone.
- Not checked: that a change made in the app survives a force-stop (the files exist, but I did not log and reopen); backups from Settings on the phone (they land in the app's private folder, so the owner cannot reach them without a share or export step, which is still to design); a real phone.

## Real phone check (2026-12-09, Samsung S23 FE, Android 16)

- Debug build (`tauri android build --debug --apk --target aarch64`) installs and opens in under 2 s. A recipe saved in the app is in `files/RecipeBox/library.json` (with `.bak` and a history snapshot) and is still there after a force-stop and reopen. The test recipe was then removed with Trash and Delete Forever.
- Screens (Home, Diary, Recipes, Groceries, the More drawer, an open recipe) sit inside the status bar and the three-button navigation bar; dark mode follows the phone. Small polish only: the stacked Lists pane on Groceries is half width, and the recipe's "more" button wraps onto its own row.
- Back button, with real taps: closes an open recipe and the drawer and stays in the app; at the top level it leaves the app. (Clicks sent through the debugger don't count as a user gesture, so their history entry is skipped and back leaves the app; test back with `adb shell input tap`.)
- Label photos: the owner's 55 real label photos (1200x1600), read on the phone the way the app does (ML Kit upright and turned, then `label_text`): 53 read, 2 get the "couldn't find the nutrition numbers" message (blurred text). About 0.6 s per photo. Calories, protein, fat and carbs equal the desktop PaddleOCR-VL reading on 46 of 53. Of the rest, a value is blank, or a glued misread ("18 g" as "189") that the "numbers look wrong" check flags; one juice carton reads carbs 2 for 26 with fat blank, and is not flagged.
- Parser fix from that run (`labels::norm`, uncommitted): ML Kit reads "c" as "g" at a word start, swaps "i" and "l", reads "a" as "e" and "g" as "9" ("Galories 90", "Lipldes 10 9", "Fet", "Giucides", "O 9", "SuGres09"). A word that becomes a nutrient name with one such swap is read as that name; "o 9" is "0 g"; a word ending in a bare "09" is "0g". The ghee label of 05-UAT test 7 now reads right on the phone (90 kcal, 10 g fat). Windows OCR returns almost no text for the 1200x1600 copy of that photo (the full camera photo was not tried), so on the desktop it still needs the careful reader. The desktop path (Windows OCR, both ways up) gives identical results before and after the change on all 55 1200x1600 copies (15 not read either way). Test `text_read_by_the_phone`; crate tests 387 passed.
- Owner checks on the phone: Health Connect works with real data (the Diary shows "From your phone: 6,246 steps · 330 active kcal"); a label photo picked from the gallery in the app works. The live barcode scan did not work: asked for `facingMode: 'environment'`, the web view opened camera 2, the ultra-wide (1.74 mm, fixed focus, no autofocus), so a barcode held close was never sharp. The web view lists front 1, front 3, back 2, back 0; camera 0 (5.54 mm) reports `focusMode` `continuous`.
- Camera fix (`BarcodeCamera.svelte`, uncommitted): when the opened camera reports focus modes without `continuous`, try the other back cameras (by `InputDeviceInfo.getCapabilities().facingMode`) one at a time and keep the first with continuous autofocus; browsers that report no focus modes keep the first camera. Checked on the phone with real taps: the scanner opens camera 2, switches to camera 0 about 0.75 s later and streams with focus `continuous`. `npm run check` 0 errors; the web build's dialog opens with no console errors.
- The scan still failed with the main camera. **Root cause: Tauri can't read request bodies on Android** (`tauri-2.12.5/src/ipc/protocol.rs`: "on Android we cannot read the request body"), so every command that takes raw picture bytes (`barcode_photo`, `add_photo`, the desktop label readers) gets "No picture was sent." there, even for 3 bytes. The live scanner swallowed that per frame, so no frame ever reached the reader.
- Barcode fix (uncommitted, `barcodeDetector.ts`, `BarcodeCamera.svelte`, `api.barcodePhoto`): where the browser has `BarcodeDetector` with grocery formats (the phone's web view, Chrome 158: EAN-13, EAN-8, UPC-A, UPC-E), the live scanner reads the video element directly every 200 ms and "Scan Barcode…" reads the picked photo; elsewhere (Windows WebView2, iPhone) the crate's reader is used as before. The digits still go through the crate's search (check digit, UPC-E). Checked in the app on the phone: a drawn EAN-13 swapped in as the camera feed is read in about 1.1 s and lands in the search box; the same as a picked photo in 0.6 s.
- Picture bytes on Android, fixed once for every command (uncommitted): `invoke` in `desktop/src/lib/transport.ts` sends a byte payload as `{"base64": …}` JSON on Android, with the header values beside it; `picture` and `picture_header` in `desktop/src-tauri/src/lib.rs` read either form, used by `add_photo`, `barcode_photo` and the desktop label readers (`base64` added to the shell's dependencies, already in the build via `recipe_box`). Desktop still sends the raw body. Checked on the phone: adding a photo in the recipe editor works (saved and shown, then the edit was discarded and the test photo deleted), and the crate's barcode reader reads a drawn EAN-13 sent this way in 127 ms. Shell tests 29 passed (new `a_picture_arrives_raw_or_as_base64`).
- The owner scanned a real pack with this build on 2026-12-09: it works.
- UPC-E from the browser's reader (it returns the 8 digits, which can also pass as EAN-8): `api.readBarcode` expands it with the new pure command `upc_a_of` (the crate's `upc_e_to_a`, now public), so it matches products kept under UPC-A, as the crate's reader always did. Checked on the phone: a drawn UPC-E 01234565 is reported as `upc_e` and lands in the search box as 012345000065. Commands tests 70 passed (new `a_upc_e_from_the_browser_reader_becomes_its_upc_a`).
- Groceries on the phone: the stacked Lists pane now spans the width (it kept the sidebar's `align-self: flex-start`), and list rows are 44px on touch screens like the app's other controls. Checked on the phone: pane 384px = page, rows 44px.

## Google Play preparation (2026-12-09)

- Release signing, a shrinking keep rule for the label and Health Connect bridges, and an Android section in the privacy page (40f843b). The Play checklist is `.planning/PLAY-STORE.md`.
- Package name `fyi.tiffin` (owner's choice, fixed once uploaded); `namespace` stays `fyi.tiffin.desktop`. Health Connect's rationale action and the Android 14+ permission-usage alias open `PrivacyActivity`, which opens https://tiffin.fyi/privacy/ (6503c7f).
- Checked in a release build on the emulator: release-signed, package `fyi.tiffin`, bridge methods kept after shrinking, app starts, the rationale action opens the browser.
- 2026-12-10: in that release build the label-photo button showed but every read failed ("Java exception was raised"): R8 stripped ML Kit's text component, so `TextRecognition.getClient` got null (`zzo`, from the mapping file). Fixed by keeping `com.google.mlkit.**` and `com.google.android.gms.internal.mlkit_**` whole (`proguard-rules.pro`, a `shortcut:` to narrow later). Checked in the fixed release build: a label photo fills Calories 230 and the macros, and the Diary's steps line reads Health Connect.
- The phone's old debug app (`fyi.tiffin.desktop`) is now a different app from new builds; its data moves only through a backup file.

## Sources (checked 2026-12-09)

- https://v2.tauri.app/plugin/barcode-scanner/
- https://docs.rs/tauri-plugin-barcode-scanner
- Health platform plugins exist for Capacitor, Flutter and Cordova only (search results, no Tauri plugin found)
