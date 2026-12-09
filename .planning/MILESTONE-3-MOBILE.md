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

## Decisions needed from the owner (blocking Phase 1 or 4)

1. **Android only first, or iOS too?** And is there a Mac for iOS builds? (Recommendation: Android first.)
2. **How should phone and desktop stay in step?** Options: (a) keep the sync-folder approach (works on Android through a shared folder app, awkward on iOS), (b) a one-file backup move like web today, no live sync, (c) a small self-hosted sync service (the owner already plans a server for the web helper; adds a place that holds data, so it would need end-to-end encryption to keep the no-server-data promise). Phase 4 cannot start without this.
3. **Distribution:** Play Store and App Store accounts (paid), or side-loaded builds for the owner and friends first?
4. **Tauri mobile versus wrapping the web build**: I recommend Tauri; Phase 1's spike decides, so nothing is needed from the owner unless they have a strong preference.

## Risks

- TLS and Android cross-compile of the crate (Phase 1).
- Custom Kotlin and Swift plugins for OCR and health data are new native code with no desktop equivalent; each needs its own tests on a real device.
- The sync design is the biggest data-loss risk in the milestone; it gets the same snapshot and read-only-when-unsure rules as the desktop format guard.
- Store review for a health-adjacent app (privacy labels, health-data permission text) is slow and needs the privacy page to match the app.
- iOS is gated on hardware the owner may not have.

## Next step

Answer decisions 1 to 3. Then run Phase 1 (the Android spike); I can start it as soon as the Android SDK and NDK are installed on this PC (`tauri info` will say what is missing).

## Sources (checked 2026-12-09)

- https://v2.tauri.app/plugin/barcode-scanner/
- https://docs.rs/tauri-plugin-barcode-scanner
- Health platform plugins exist for Capacitor, Flutter and Cordova only (search results, no Tauri plugin found)
