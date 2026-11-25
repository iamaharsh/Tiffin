# Milestone 2: Tiffin on the web (tiffin.fyi)

Status: Phases 1–4 done 2026-11-25: portable crate on wasm32-wasip1; tiffin-helper with /page, /photo, /off search, per-client limits, Dockerfile and self-host README; web shell with sync OPFS bridge, shared command crate, WASI reactor worker, network bridge, persistent-storage/backup nudges, desktop-only UI hidden; offline browser barcode scanning (photo + camera via rxing in WASM), web label manual fallback, browser cooking timers with tab-title countdown & AudioContext unlock, installable offline PWA, and release WASM size-optimized. Next: Phase 5, deploy and release.

## Decisions (owner, 2026-11-23)

- **Data lives in the person's browser.** No accounts, no recipes or health data on any server. The same `recipe_box` Rust logic runs in the browser as WebAssembly, with data stored on the device. It works offline once loaded.
- **The owner will host it on their own server later.** Everything server-side is one small, self-contained program from this repo, so it can move from any first host to the owner's server without rework. No vendor-specific services.
- **Moving data between desktop and web** uses the existing one-file backup (export on one, restore on the other) until a later sync milestone. Sync, which mobile needs too, is out of scope here (SYNC-01, MOB-01).

## Starting point (checked 2026-11-23)

- The tracker and recipe logic has no file or OS access outside tests: diary, goals, body, exercise, reports, trends and home. Disk, network and Windows work sits in `storage`, `tracker/journal`, `importer`, `foods/off`, `labels` (Windows OCR via PowerShell), `inbox`, `shortcut`, `health` and `cooking` (plus one call in `ingredients`).
- The Svelte UI reaches the backend only through `desktop/src/lib/api.ts` (131 `invoke` calls), plus `theme.ts` and `main.ts` for window chrome. A web build swaps that transport and keeps every screen.
- Browser-ready dependencies: `serde`, `serde_json`, `scraper`, `image`, `rxing`, `strsim`, `base64`. Not browser-ready: `ureq` with `native-tls`, the PowerShell OCR and the Windows shortcut code.
- Browsers can't fetch recipe pages or Open Food Facts directly (CORS), so a small stateless helper does that.

## Shape

```
Browser (tiffin.fyi, static files)
 ├─ Svelte UI: the desktop screens, with api.ts calling WebAssembly instead of Tauri
 ├─ recipe_box compiled to wasm32: all rules, the same tests
 └─ data on the device: OPFS (atomic writes, snapshots, backups as files)
        │  sends only: a page URL, a barcode or search text, and the person's own OFF contact email
        ▼
tiffin-helper (one Rust binary, stateless, no storage, no logs of content)
 ├─ GET /page   fetch a recipe page or photo through importer's validated download rules
 └─ GET /off    Open Food Facts name search only, with the person's contact in the User-Agent

Barcode lookups skip the helper: OFF's product API allows any origin and an X-User-Agent header,
so the browser asks it directly (owner's choice 2026-11-23). OFF's search service has no CORS for
tiffin.fyi, so search goes through the helper, whose one address shares OFF's per-address limits.
```

## Phases (coarse, layer by layer, like milestone 1)

1. **Crate splits native from portable.** A `native` feature holds `ureq`/`native-tls`, PowerShell OCR, the inbox, shortcuts and the Windows file paths. Storage and journal I/O stays plain `std::fs`: the crate builds for `wasm32-wasip1`, and in the browser a small WASI layer maps the file system onto OPFS (owner's choice 2026-11-23, over a backend trait that would rewrite ~275 file calls in the data-safety core). The crate tests run natively and under `wasmtime`. OPFS has no atomic rename everywhere, so Phase 3 must prove the shim keeps `write_atomic`'s guarantee. Desktop behaviour doesn't change, and the full desktop suite and self-test stay green.
2. **tiffin-helper.** A stateless Rust binary with `/page` and `/off`. It reuses `importer`'s download rules (http/https only, no local network on any redirect, size and redirect limits), with a per-client rate limit and CORS limited to tiffin.fyi. It ships with a Dockerfile and a one-page "run it on your own server" note. Tests cover every refusal case (SEC-01..03 carried over).
3. **Web shell.** Owner's choices 2026-11-24: (a) **sync OPFS bridge** — the WebAssembly runs in a worker and blocks (Atomics.wait) while a second worker performs each OPFS call, so a save returns only once it is on disk; needs cross-origin isolation (COOP/COEP) on tiffin.fyi; the WASI shim's in-memory folders are not used for user data. (b) **one shared command crate** — the desktop command modules move out of the Tauri shell into a Tauri-free crate used by both builds; web calls them through one name+JSON dispatcher. A second Vite entry that builds the same Svelte app with an `api.ts` transport to WebAssembly. Library and journal live in OPFS with the same atomic save, snapshot and damaged-file rules (SAFE-01..05), and photos are OPFS files too. Backup export and restore work as a file download and upload, compatible with desktop backups both ways. The app asks for persistent storage (`navigator.storage.persist`) and nudges toward a backup, since browsers may clear site data.
4. **Web-only gaps.** Barcode reading from a photo or the camera in the browser (`rxing` in WebAssembly); label OCR without Windows OCR (evaluate Tesseract in WebAssembly, or fall back to the manual form); cooking timers without OS notifications; installable PWA with offline cache; Windows-only items hidden (shortcut, inbox, tracker exports folder).
5. **Deploy and release.** Static build plus helper on the first host, then the owner's server. HTTPS, a CSP as strict as the desktop's, a privacy page ("your data never leaves this device except…"), the same code-only publish rules, and a security and privacy review before launch.

## Risks to settle early

- **Browser storage can be evicted.** Persistent storage plus backup nudges are part of data safety, not polish.
- **WebAssembly size.** `scraper`, `image` and `rxing` are heavy; budget the download and lazy-load scanning.
- **Label OCR quality in the browser** is unknown. Run a small bake-off on the owner's label photos, as in Phase 5.
- **The helper is the only server.** It must never become a way to probe private networks (the importer rules carry over) or a log of what people search.
- **The local toolchain is windows-gnu,** and some test exes fail to load there (see `update.rs`). Plan the wasm test runner early.

## Open questions for the owner (not blocking Phase 1)

- First host for the static site and helper before the owner's server is ready, or wait for the server.
- Should the web version show a "desktop app available" link, and the desktop app a "use it on the web" link?
