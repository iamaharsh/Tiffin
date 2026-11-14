# Stack Research

**Domain:** Nutrition / calorie / health tracker added to an existing Rust + Tauri 2 + Svelte 5 recipe manager (Windows now; web, iOS, Android later)
**Researched:** 2026-11-13
**Confidence:** MEDIUM-HIGH (versions and API facts verified against crates.io, npm and official docs on this date; barcode decode was run in a scratch project; OCR quality and MET licence need a spike or an email, see flags)

**Scope:** Only what is NEW for this milestone. The existing stack (Rust crate `recipe_box`, Tauri 2.12.5, Svelte 5.57.3, Vite 8, ureq 2, scraper, serde JSON store, `image` 0.25) is not re-researched.

## Headline decisions (I decided)

1. **No new database engine.** The bundled generic food table is about 12.7k rows (1.3 MB TSV) today and about 18k with FNDDS. The existing in-memory token index in `app/src/nutrition.rs` already handles that. Do not add SQLite or tantivy. Branded foods come from Open Food Facts online, not from a bundled 400k-row table.
2. **Barcode decoding: `rxing` 0.9.4 in the Rust crate.** Pure Rust, so it reuses on web (WASM) and mobile. Not the webview. BarcodeDetector does not exist on Windows.
3. **OCR: keep Windows OCR for milestone 1, but put it behind an `OcrEngine` trait and keep all label parsing in the crate. Spike `ocrs` 0.14 as the portable engine.** Do not adopt Tesseract or PaddleOCR.
4. **Open Food Facts: v3 product endpoint for barcodes, Search-a-licious for name search, both from Rust only, never search-as-you-type.**
5. **Charts: hand-rolled SVG in Svelte using `d3-scale` + `d3-shape` + `d3-array`.** No chart framework.
6. **MET data: a hand-curated, unaltered subset of the 2024 Adult Compendium in a bundled TSV, with attribution.** Licence is permissive in words only; email the maintainers once.
7. **Dates: `jiff` 0.2 civil dates in the crate.** Store diary days as `YYYY-MM-DD`, never as UTC timestamps.

## Recommended Stack

### Core Technologies (new Rust dependencies in `app/Cargo.toml`)

| Technology | Version | Purpose | Why Recommended |
|------------|---------|---------|-----------------|
| `rxing` | 0.9.4 (2026-11-08, Apache-2.0, MSRV 1.85) | Decode UPC-A/UPC-E/EAN-13/EAN-8 from a still image | Pure-Rust ZXing port, no C toolchain, has a `wasm_support` flag, so web and mobile reuse the same call. Verified here: EAN-13, UPC-A and EAN-8 decoded from blurred, padded and 90/270-degree rotated images. Confidence HIGH for decode, MEDIUM for real phone photos (see Pitfalls). |
| `jiff` | 0.2.43 | Civil dates (`YYYY-MM-DD`), day arithmetic, week ranges for trends | Handles "today" in local time without UTC drift, WASM-friendly, actively released. `chrono` 0.4.45 is the fallback if the team prefers it; both are fine. Confidence MEDIUM (choice of library, not a correctness issue). |
| `strsim` | 0.11.1 | Typo tolerance in food search (Damerau-Levenshtein on single tokens) | Tiny, no deps, 283M recent downloads, WASM-safe. Used only as a fallback when a query token has no prefix hit. Confidence HIGH. |
| `ocrs` + `rten` (spike only) | 0.14.0 / 0.28.0 (both 2026-11-08, MIT OR Apache-2.0) | Portable OCR engine for label photos | Pure Rust, models are 2.52 MB (detection) + 9.72 MB (recognition) `.rten` files, runs on WASM and mobile. Project calls itself early preview: "Expect more errors than commercial OCR engines." Adopt only if it passes a bake-off on the user's real label photos. Confidence LOW-MEDIUM on label quality. |

### Existing dependencies reused (no change)

| Technology | Version | Reuse |
|------------|---------|-------|
| `image` | 0.25.10 | Decode JPEG/PNG/WebP, apply EXIF orientation (`ImageDecoder::orientation` + `DynamicImage::apply_orientation`), resize for retry scales, and feed `rxing` through its `image` feature. Keep one `image` version across the tree (rxing 0.9.4 uses `image` 0.25). |
| `ureq` | 2.x (3.5.2 exists; do not migrate now) | Open Food Facts calls. Migration to 3.x buys nothing this milestone. |
| `serde` / `serde_json` | 1 | Diary, biometrics, exercise, profile storage. |
| Bundled `app/data/foods.tsv` + `include_str!` | n/a | Keep the format. Add columns by appending (see "Food database"). |

### Database / search (decision: stay in memory, no engine)

| Technology | Version | Purpose | Why |
|------------|---------|---------|-----|
| Existing in-memory token index (`nutrition.rs` `Db`, `by_token`) | n/a | Search the bundled generic foods | Already built, already tested against USDA and CNF naming. 18k rows parse and index in milliseconds at first use. Extend it, do not replace it. |
| Search ranking (new code, about 100 to 150 lines in the crate) | n/a | Rank results for the diary search box | See "Fuzzy food search" below. |

**When SQLite would become right (not now):** only if you bundle USDA Branded. Current FDC sizes (fetched 2026-11-13): Branded CSV zip 432 MB, 3 GB unzipped; FNDDS 2021-2023 zip 200 MB, 1.6 GB unzipped; Foundation Foods (Oct 2026) 4.1 MB zip; SR Legacy (April 2018, final release, never updated) 6.7 MB zip. Branded is far too big to ship and the project already chose Open Food Facts for it. If it ever happens: `rusqlite` 0.42.0 with `bundled` + FTS5 `trigram` on desktop/mobile, and `@sqlite.org/sqlite-wasm` 3.54.1 on web. That is a milestone 2/3 decision.

### Infrastructure (frontend)

| Technology | Version | Purpose | Why |
|------------|---------|---------|-----|
| `d3-scale` | 4.0.3 (95 KB unpacked, tree-shaken far less) | Linear/time scales for weight and measurement charts | Standard, tiny after tree-shaking, no Svelte coupling. |
| `d3-shape` | 3.2.1 | `line()`, `area()`, `curveMonotoneX` for trend lines | Same. |
| `d3-array` | 3.x | `extent`, `bisector` for hover lookup | Same. |
| `@types/d3-scale`, `@types/d3-shape`, `@types/d3-array` | latest | Types | Dev only. |

No Tauri plugins are needed for image input: use an `<input type="file" accept="image/*">`, read the bytes, and pass them to a Rust command (raw `ArrayBuffer` via `tauri::ipc::Request` to avoid JSON-encoding megabytes). The same code path works on web and mobile later. For desktop drag-and-drop, Tauri intercepts OS file drops (window option `dragDropEnabled`, default on); use `getCurrentWebview().onDragDropEvent` to get paths, then a Rust command that reads the file. Confidence MEDIUM on the drop wiring; confirm in the barcode phase.

### Supporting Libraries

| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| `windows` crate | 0.62.2 | Call `Windows.Media.Ocr` directly instead of PowerShell | Optional hardening of the existing OCR. Only `cfg(windows)`. Do it if the PowerShell path proves flaky (execution policy, antivirus, slow start). |
| `zstd` | 0.14.4 | Compress a future large `foods` blob | Only if the TSV grows past about 5 MB. Not needed at 18k rows. |
| `rusqlite` | 0.42.0 | See above | Only if Branded is bundled. |

### Development Tools

| Tool | Purpose | Notes |
|------|---------|-------|
| `app/tools/build_foods.py` (existing) | Rebuild `foods.tsv` | Extend to read FNDDS 2021-2023 and the 2026 CNF, keep running it with `python -I`. Output stays reproducible and committed. |
| `app/tools/build_mets.py` (new) or a hand-written `app/data/mets.tsv` | Produce the MET table | See "MET data". |
| `cargo test` fixture images | Barcode regression | Generate EAN-13/UPC-A/EAN-8 PNGs with `rxing`'s own writer (as done in this research) plus 3 to 5 real photos the user supplies. |

## Installation

```bash
# Rust crate (app/Cargo.toml)
# rxing: turn OFF default features. Defaults pull every image codec (avif, exr, ...), rayon,
# chrono-tz and 2D symbologies you do not need. This exact set compiled and decoded in a scratch project.
#   rxing = { version = "0.9.4", default-features = false, features = ["image", "oned", "decoders", "encoding_rs"] }
#   (add "encoders" only in dev-dependencies for test image generation)
#   NOTE: without "encoding_rs" the build fails (13 errors in character_set.rs). Verified.
#   jiff   = "0.2"
#   strsim = "0.11"

# Frontend (desktop/)
npm install d3-scale d3-shape d3-array
npm install -D @types/d3-scale @types/d3-shape @types/d3-array
```

Native `rxing` release build in the scratch project: about 1m16s clean, 12 MB test exe (includes the encoder and `image`). Expect the app binary to grow by a few MB, not tens.

## Detailed findings per question

### 1. Offline food database: JSON vs SQLite vs tantivy

**Recommendation: keep the TSV + `include_str!` + in-memory index. Confidence HIGH.**

- Current state: `app/data/foods.tsv` is 12,772 lines, 1.3 MB, with per-100 g kcal/protein/fat/carbs/fiber/sugar/sodium plus a `portions` column (`ml=1.146;slice=20.6;each=48.6`). `nutrition.rs` parses it once into `OnceLock<Db>` with a token to row-index map.
- Add FNDDS 2021-2023 (Oct 2024 release) as source `N`: about 5.4k "foods as eaten" (pizza, curry, sandwiches) that the diary needs and SR Legacy lacks. Extract only the food names, the seven nutrients, and the portion table at build time. Do not ship the 1.6 GB.
- Take Foundation Foods from the October 2026 release (the existing file was built 2026-11-09, check which Foundation release it used) and the **2026 Canadian Nutrient File** (5,993 foods, files on open.canada.ca), not the 2015 edition the script targets.
- Expect about 18k to 25k rows and 2 to 3 MB. Web builds gzip this in transit; it is not a concern.
- Widen the table only by appending columns (sat fat, cholesterol, potassium, calcium, iron, vitamin D are the usual Cronometer-style extras). Not required by PROJECT.md; do it only if the roadmap wants micronutrients.
- **Rejected:** tantivy 0.27.0 (server-grade, mmap-based, large, poor WASM story, overkill for 20k short strings). SQLite for the food table (C build, cannot run in the browser without a separate WASM build, and it forks the storage story from the JSON library). `redb`/`sled`/`libsql`/`turso` (more moving parts for no gain).
- **User data (diary, exercise, biometrics) is not the food DB.** Keep it in JSON for portability and to stay on the snapshot/backup/sync path. One year of logging is roughly 5k entries; five years is a few MB, but rewriting the whole `library.json` on every food log is wasteful. Recommended: shard the diary into one file per month (`diary/YYYY-MM.json`) next to `library.json`, with `biometrics.json` and the profile in the main library. This keeps writes small, keeps backup/restore and folder sync simple, and avoids a second storage engine. Confidence MEDIUM; the roadmap's architecture phase should confirm against `mutate()` and `Store`.

### 2. Fuzzy food search ranking

**Recommendation: custom token scorer on the existing index, with `strsim` as typo fallback. Confidence MEDIUM-HIGH.**

USDA names are comma-structured ("Chicken, broilers or fryers, breast, meat only, raw"). Character-subsequence fuzzy matchers rank these badly. Use:

1. Normalise with the existing `ingredients::match_key` (lowercase, strip accents, light singularisation).
2. Require every query token to match a food token as exact, then prefix (binary search over the sorted vocabulary).
3. Score: exact-token and word-start bonuses, bonus when the first comma segment (`head`) contains the query, shorter name wins ties, generic "raw"/plain forms before processed variants, source priority (My Foods, then own recipes, then Foundation, then FNDDS, then SR Legacy, then CNF), plus a recency/frequency boost from the user's diary so "my usual" floats up.
4. If a token has no hit, replace it with vocabulary tokens within Damerau-Levenshtein distance 1 (length 4 or more) or 2 (length 7 or more) via `strsim::damerau_levenshtein`. About 15k distinct tokens, so this is a few milliseconds.

**Rejected:** `nucleo-matcher` 0.3.1 and `nucleo` 0.5.0 (last release 2024, built for file-path subsequence matching, wrong shape for multi-word food names), `fuzzy-matcher` 0.3.7 (unmaintained since 2020), `sublime_fuzzy` (2020), `rapidfuzz` 0.5.0 (2023), Fuse.js 7.5.0 / MiniSearch 7.2.0 / FlexSearch (JS in the webview would put search logic outside the Rust crate and break the web/mobile reuse constraint).

### 3. Barcode decoding from images

**Recommendation: `rxing` 0.9.4 in the crate. Confidence HIGH (verified), MEDIUM on phone-photo robustness.**

| Option | Verdict |
|--------|---------|
| `rxing` 0.9.4 | **Use.** Pure Rust, `wasm_support` flag, UPC-A/E, EAN-13/8 plus 2/5-digit extensions all marked complete. Tracks ZXing 3.5.1. Known caveats from its README: only the `BufferedImageLuminanceSource` path is thoroughly tested, the test port is incomplete. |
| `zxing-cpp` crate 0.5.3 (updated 2026-11-13) | Better raw detection rates (it is the actively developed C++ engine), but needs a C++ toolchain and cmake on every target, which hurts the iOS/Android/WASM story. Keep as the escape hatch if rxing fails on real photos: same trait, swap the engine. |
| `barcode-detector` 3.2.3 / `zxing-wasm` 3.1.6 (JS, in the webview) | Works, but the `.wasm` is 3.7 MB unpacked, defaults to loading from a CDN (blocked by the app's `default-src 'self'` CSP), needs `'wasm-unsafe-eval'` in the CSP, and puts decode logic outside the crate. Use only if the crate engine fails. |
| Native `BarcodeDetector` API | **Do not rely on it.** Chrome documents support on macOS, ChromeOS and Android only; Windows is not listed, and Chromium developers noted Windows has no bitmap-barcode API. WebView2 is Chromium on Windows, so expect `"BarcodeDetector" in window` to be false. Not verified inside WebView2 itself; a one-line check in the app would settle it, but the design should not depend on it. MDN marks it experimental. |
| `@zxing/library` 0.23.0 / `@zxing/browser` 0.2.1, `@undecaf/zbar-wasm` 0.11.0 | Older JS options. No advantage over rxing. |
| `zbar-rust` 0.1.1, `bardecoder` 0.5.0, `rqrr` 0.11.0 | zbar needs the native zbar library; the other two are QR-only. QR is out of scope. |
| `@tauri-apps/plugin-barcode-scanner` 2.5.3 | Mobile-only live camera. Belongs to the iOS/Android milestone, not this one. |

How to call it (crate function, pure bytes in, digits out):

```rust
// decode_barcode(bytes: &[u8]) -> Result<String, String>
// 1. image::ImageReader::new(Cursor::new(bytes)).with_guessed_format()?.into_decoder() -> orientation(); DynamicImage::from_decoder; apply_orientation
// 2. try scales in order: original (cap long edge at 3000), then 1500, then 2x upscale of a centre crop; at each scale try upright, then rotate90
// 3. DecodeHints { TryHarder: Some(true), PossibleFormats: {EAN_13, UPC_A, EAN_8, UPC_E}, .. }
// 4. rxing::helpers::detect_in_luma_with_hints / detect_in_file_with_hints (file variant used in the test)
// 5. normalise: UPC-A (12 digits) -> pad to 13 with a leading 0 (Open Food Facts stores 13); verify the GTIN check digit BEFORE any network call
```

Verified in the scratch project: EAN-13 (5449000000996), UPC-A (012345678905) and EAN-8 (96385074) decode when plain, blurred with padding, and rotated 270 degrees. **They failed when downscaled to about 2 px per bar-module** (the "half" case for EAN-13 and UPC-A). That is why the multi-scale retry above is mandatory, not optional. UPC-A comes back as 12 digits, not 13.

### 4. Label OCR portable to web and mobile

**Recommendation: do not change the engine this milestone; fix the seam. Confidence MEDIUM.**

What exists: `app/src/labels.rs` already separates (a) OCR text from the photo (PowerShell + `Windows.Media.Ocr`) from (b) a text-to-`MyFood` parser that even repairs OCR confusions ("lg" to "1g"). Part (b) is pure Rust and portable. Only (a) is Windows-only.

1. **Now (milestone 1):** keep Windows OCR. It is offline, needs no model download, and is reasonable on printed labels. Define `trait OcrEngine { fn read_lines(&self, image: &[u8]) -> Result<Vec<String>, String>; }` in the crate with the Windows implementation behind `cfg(windows)`, and make the parser take lines. Harden the PowerShell: never interpolate the image path into the script; pass it as an argument or via a file. Optionally replace PowerShell with the `windows` crate 0.62.2 (`Windows.Media.Ocr`). Note it only works if an OCR language pack is installed for the user profile; surface a clear message when it is not.
2. **Spike in the label phase (timebox one day):** run `ocrs` 0.14.0 on 10 to 20 real nutrition-label photos from the user against Windows OCR. Compare how many of calories, serving size, fat, carbs, protein the parser fills correctly. If `ocrs` is within parity, make it the default engine on all platforms; otherwise keep it as the web fallback only. `ocrs` models: detection 2.52 MB + recognition 9.72 MB (`.rten`, from Hugging Face `robertknight/ocrs`). Ship them as downloaded-on-first-use, not in the installer. Models are trained on open datasets including HierText (CC-BY-SA 4.0): read the model licence file before bundling.
3. **Mobile later:** use the platform engines (Apple Vision, Google ML Kit) behind the same trait. They are better than any pure-Rust engine on small print.

| Option | Verdict |
|--------|---------|
| `Windows.Media.Ocr` (existing) | Keep for now, desktop only. |
| `ocrs` 0.14.0 | Spike. Only portable pure-Rust option; small models; early-preview accuracy. |
| `tesseract-rs` 0.4.0 / `leptess` 0.14.0 | Reject. C++ build on every platform, `leptess` last released 2023, weak on tabular number-heavy panels. |
| `tesseract.js` 7.0.0 | Reject. Runs in the webview, so label logic leaves the crate; WASM and language data are several MB; needs CSP changes. |
| PaddleOCR via `ort` / `oar-ocr` 0.10.2 / `ocr-rs` 2.4.1 / `paddle-ocr-rs` 0.6.1 | Reject for now. Needs ONNX Runtime native binaries (tens of MB), no browser story from Rust, rapid API churn. Reconsider only if `ocrs` fails and Windows OCR is not enough. A 2025 benchmark (arXiv 2510.03570) found PaddleOCR gave near-complete coverage on food packaging but ran slow on CPU; there is no independent Windows OCR or ML Kit number on nutrition labels, so a local bake-off is the only honest answer. |
| Cloud OCR / LLM vision | Out of scope (no paid API; offline-first). |

### 5. Open Food Facts API usage

**Confidence HIGH (verified against official docs and live calls on 2026-11-13).**

- **Endpoint for barcodes:** `GET https://world.openfoodfacts.org/api/v3/product/{barcode}?fields=code,product_name,brands,quantity,serving_size,serving_quantity,nutriments,nutrition_data_per`. v3 is "recommended for all new integrations"; v2 is marked deprecated. The current code uses `api/v2/product/{barcode}.json`; migrate. Verified live: v3 returns `status: "success"`, `result.id: "product_found"`, and `nutriments` keyed `energy-kcal_100g`, `proteins_100g`, `fat_100g`, `carbohydrates_100g`, `sugars_100g`, `sodium_100g` (grams, not mg), `salt_100g`, plus `_serving` variants when the label is per serving.
- **Name search:** v2/v3 do not do full-text search (the old `/cgi/search.pl` is legacy). Use Search-a-licious: `GET https://search.openfoodfacts.org/search?q=<text>&page_size=20&fields=code,product_name,brands,nutriments`. Verified live; it returns `hits[]` with the same `_100g` keys. Not covered by the written rate-limit table, so treat it as the 10 per minute search budget.
- **Rate limits (per IP, official):** 15 req/min for product reads, 10 req/min for search. Exceeding returns HTTP 503 and can lead to an IP ban. Mobile apps are limited per user. **Never search as you type.** Local DB results appear instantly while typing; the online search runs on Enter or a "Search online" button.
- **Client-side limiter:** a token bucket in the crate (under the limits, for example 12/min product and 8/min search), exponential backoff with jitter on 429/5xx/timeouts, fail gracefully to "offline, try again later". Cache every successful lookup in the user's library keyed by barcode so a rescan never hits the network.
- **User-Agent (required):** `AppName/Version (ContactEmail)`. The existing `RecipeBox/0.1 (desktop recipe manager)` has no contact. Change it to `Tiffin/<version> (<owner contact email>)`; the project owner must supply the address. Do not invent one.
- **Licence:** database ODbL, contents DbCL, images CC BY-SA. Storing looked-up nutrition numbers in the user's own library is fine. Add an in-app credit: "Contains information from Open Food Facts, available under the Open Database Licence." Do not copy product images into backups or shared files; link them online only. If the data is ever redistributed publicly (for example a hosted web service), ODbL share-alike applies; revisit then.
- **Data quality:** user-contributed, no accuracy guarantee. Validate before logging: kcal versus 4P + 4C + 9F within about 25%, sodium units (g versus mg), per-serving versus per-100 g, missing `energy-kcal` but present `energy-kj` (divide by 4.184). Mark OFF-sourced foods "unverified" and let the user edit them into My Foods.
- **Writes:** do not contribute data back this milestone.
- **Bulk:** for more than a few hundred products OFF says to use the daily CSV/JSONL dumps. Not needed.

### 6. Charting in Svelte 5

**Recommendation: hand-rolled SVG with d3-scale/shape/array. Confidence MEDIUM-HIGH.**

The charts are simple: weight, body fat and measurement lines with a moving-average trend; daily calorie bars; macro split. A reusable `<LineChart points trend />` of about 150 lines plus a bar variant gives full control to match `DESIGN.md` and keeps the bundle tiny. The trend line is a 7-day (or exponentially weighted) moving average computed in the Rust crate so web and mobile share it.

| Option | Verdict |
|--------|---------|
| `d3-scale` + `d3-shape` + `d3-array` with plain SVG | **Use.** About 30 to 40 KB gzipped after tree-shaking, no theming fights. |
| `layercake` 11.0.0 (Svelte >= 5.40, 243 KB unpacked, 4 d3 deps) | Good fallback if you want a layout helper. Optional. |
| `layerchart` 2.10.1 (Svelte 5, 2.3 MB unpacked, about 30 dependencies including geo, sankey, dagre, tile) | Reject. Heavy, brings its own opinions; the design is custom. |
| `chart.js` 4.6.1 / `svelte-chartjs` 4.0.1 | Reject. Canvas, hard to match the design system, accessibility is poor. |
| `uplot` 1.6.32 | Reasonable for very large series, but last release 2025-03, imperative API, harder to theme. Not needed at a few thousand points. |
| `echarts` 6.1.0 / `lightweight-charts` 5.3.0 | Reject. Heavy; finance-oriented (lightweight-charts). |

Make charts accessible: a text summary and a data table toggle, and honour `prefers-reduced-motion`. Use the `dataviz` skill when building them.

### 7. MET compendium data source and licence

**Confidence MEDIUM on data, LOW-MEDIUM on licence nuance.**

- **Source:** the 2024 Adult Compendium of Physical Activities (Herrmann et al., J Sport Health Sci 2024): 1,114 activities (912 measured, 202 estimated) in 22 major headings, for ages 19 to 59. Hosted at pacompendium.com as **PDF only** (the adult page offers "2024 Adult Compendium – PDF File" and a tracking guide; no CSV or Excel export, and I found no maintained community dataset).
- **Terms stated on pacompendium.com:** "The Adult, Older Adult, and Wheelchair Compendia are free to use for commercial purposes." "Please do not change MET values or combine activities with different MET levels." "Please cite the Compendium website or publication(s)." There is no formal licence text. The journal article itself is reported as CC BY-NC-ND (not verified; the PMC page was blocked), which reads differently from the site's commercial-use line. Contact on the site: compendiumpa@gmail.com.
- **What to do:** transcribe a curated subset (about 100 to 200 activities that people log: running by pace, walking by pace, cycling by effort, swimming strokes, resistance training, HIIT, yoga, rowing, hiking, sports, housework) into `app/data/mets.tsv` as `code<TAB>MET<TAB>heading<TAB>description`, unaltered, with the compendium code. Add the citation in the app's About/credits. Before any public release (web milestone) email the maintainers to confirm redistribution of a data subset in an app. Personal desktop use is low risk.
- **Formula (put in the crate, with tests):**
  - Gross: kcal = MET x body weight (kg) x hours.
  - **Use net (MET minus 1) x kg x hours when adding exercise on top of a daily target** built from BMR x activity factor, otherwise resting energy is double counted. State this in the UI copy. Confidence HIGH that the double count exists; MEDIUM on which convention the user wants, so expose it as a labelled setting with net as default.
  - Do not apply the older-adult 60+ scale (MET60+ divides by 2.7 mL/kg/min, a different scale).
- **Daily target (Mifflin-St Jeor, per PROJECT.md):** BMR = 10 x kg + 6.25 x cm - 5 x age + 5 (male) or - 161 (female). Multiply by a lifestyle (non-exercise) activity factor, then add or subtract (rate kg/week x 7700 / 7) kcal per day. When body fat is logged, offer Katch-McArdle as an option. Guard rails: a floor (for example 1200 kcal female, 1500 male, or never below BMR x 0.8) and a visible warning for aggressive rates. No library needed.

### 8. Unit conversion: volume to grams from USDA portion data

**Confidence HIGH for the approach, since the existing pipeline already does it.**

- Existing: `build_foods.py` converts USDA `food_portion` rows ("1 cup", "1 tbsp", and so on) into grams per millilitre (`ml=`) with a ranking that avoids "whipped", "sifted" and similar, plus count portions (`slice=`, `each=`, `clove=`). `DbFood` exposes `density` and `counts`. Reuse; do not re-research.
- Conversion constants (US customary): 1 cup = 236.588 mL, 1 tbsp = 14.787 mL, 1 tsp = 4.929 mL, 1 fl oz = 29.574 mL; mass: 1 oz = 28.3495 g, 1 lb = 453.592 g. Compute grams = amount x unit_mL x density(g/mL). The build script already uses the US customary cup.
- **Cup definition is a setting, not a constant:** US customary 236.588 mL, US nutrition-label cup 240 mL, Canadian/metric cup 250 mL (Canadian recipes also use 227 mL imperial). Default to US customary, with a profile option.
- Fallbacks when `density` is missing: for liquids (beverage categories) assume 1.0 g/mL; otherwise refuse the volume unit and ask for grams. Never guess silently.
- "Serving": define per food as the first/default portion from FDC `food_portion` (lowest `seq_num`), or OFF `serving_quantity`, or a My Food's own serving. Store the chosen portion as (amount, unit, grams) at log time so later database changes never rewrite history.
- FNDDS portions are richer than Foundation Foods (which rarely list any, per the code comment). Pull FNDDS `food_portion` for mixed dishes when building the table.

## Alternatives Considered

| Recommended | Alternative | When to Use Alternative |
|-------------|-------------|-------------------------|
| In-memory token index (TSV) | `rusqlite` 0.42.0 + FTS5 | Bundling 100k+ branded rows, or needing complex joins over the diary |
| In-memory token index | `tantivy` 0.27.0 | Never for this app: server-oriented, heavy, poor WASM fit |
| `rxing` 0.9.4 | `zxing-cpp` 0.5.3 | If rxing misses real phone photos and a C++ toolchain is acceptable |
| `rxing` in Rust | `barcode-detector` 3.2.3 in the webview | If both Rust engines fail; needs CSP `wasm-unsafe-eval` and local `.wasm` hosting |
| Windows OCR behind a trait | `ocrs` 0.14.0 | If the bake-off shows parity; becomes the default for web |
| `ocrs` | Platform OCR (Vision / ML Kit) | iOS and Android milestone |
| d3 + SVG | `layercake` 11.0.0 | If many chart types are wanted and a layout helper pays off |
| `jiff` 0.2 | `chrono` 0.4.45 | If another dependency already pulls chrono and consistency matters |
| JSON shards for diary | SQLite for user data | Only if the diary needs ad-hoc queries over years of data; revisit at web milestone |

## What NOT to Use

| Avoid | Why | Use Instead |
|-------|-----|-------------|
| Native `BarcodeDetector` | Not available on Windows per Chrome docs; WebView2 will not have it | `rxing` in the crate |
| `rxing` with default features | Pulls every image codec, chrono-tz, 2D symbologies and rayon | `default-features = false` plus the four features above (and `encoding_rs`, or it will not compile) |
| Open Food Facts v2 `/product/{code}.json` and `/cgi/search.pl` | v2 deprecated; legacy search is not for new integrations | v3 product endpoint and Search-a-licious |
| Search-as-you-type against Open Food Facts | 10 requests per minute limit; IP ban risk | Local search while typing, explicit online search |
| USDA Branded bundled offline | 432 MB zip, 3 GB unzipped, about 1.9M rows | Open Food Facts online plus cached My Foods |
| `nucleo` / `fuzzy-matcher` | Wrong match model, stale | Token scorer plus `strsim` |
| JS search/OCR/decoding libraries (Fuse, tesseract.js, zxing-js) as primary | Logic leaves the crate; blocks web/mobile reuse | Rust crate functions behind Tauri commands |
| `layerchart` / `chart.js` | Weight, dependency count, theming | d3 primitives and SVG |
| UTC timestamps for diary day | A late-night meal lands on the wrong day; travel shifts history | `YYYY-MM-DD` civil date chosen by the user |
| Altering MET values | Compendium terms | Store as published, adjust only the weight and duration inputs |
| `ureq` 3 migration, `reqwest` | No benefit now; `ureq` 2 already works with SChannel | Leave as is; abstract HTTP behind a small trait so web can supply `fetch` later |

## Stack Patterns by Variant

**If rxing fails on the user's real photos:**
- Swap the engine to `zxing-cpp` 0.5.3 behind the same `decode_barcode` function.
- Because the function takes bytes and returns digits, nothing else changes.

**If `ocrs` matches Windows OCR on the label bake-off:**
- Make it the single engine on desktop and web; keep Windows OCR as an optional higher-accuracy path.
- Download the 12 MB of models on first use, store under the data folder, verify a SHA-256.

**If the roadmap wants micronutrients (Cronometer parity):**
- Append nutrient columns to `foods.tsv` and a nutrient-id table; bump `ESTIMATOR_VERSION`.
- Keep the diary storing the nutrient snapshot at log time.

**If the web milestone starts:**
- Compile the crate to WASM (`rxing` `wasm_support`, `ocrs` already targets WASM); replace `ureq` with a `Fetch` trait impl; move user data from files to IndexedDB or OPFS; consider `@sqlite.org/sqlite-wasm` only then.

## Version Compatibility

| Package A | Compatible With | Notes |
|-----------|-----------------|-------|
| `rxing` 0.9.4 | `image` 0.25.x, Rust 1.85+ | MSRV 1.85; the local toolchain is cargo 1.99.1. v0.9.x is the last series on that MSRV. |
| `rxing` features `image, oned, decoders, encoding_rs` | stable Rust on Windows MSVC | Built and ran in about 1m16s clean. Missing `encoding_rs` fails to compile. |
| `ocrs` 0.14.0 | `rten` 0.28.0, `rten-imageproc` 0.28, `rten-sequence` 0.28 | Versions move in lockstep; pin all together. Depends on `rayon` and `wasm-bindgen`. |
| `svelte` 5.57.3 | `layercake` 11.0.0 (needs >= 5.40), `layerchart` 2.10.1 (needs ^5.57.0) | Only relevant if a chart library is added. |
| `d3-*` 3/4 | Vite 8, ESM | Pure ESM packages, tree-shake cleanly. |
| Tauri CSP (`default-src 'self'`, `connect-src ipc:`) | Rust-side networking | Keep all network (Open Food Facts) in Rust. No webview fetches. Webview WASM would need `'wasm-unsafe-eval'`; avoid by keeping decoders in Rust. |

## Sources

- crates.io API (queried 2026-11-13): rxing 0.9.4, rusqlite 0.42.0, tantivy 0.27.0, ocrs 0.14.0, rten 0.28.0, zxing-cpp 0.5.3, jiff 0.2.43, chrono 0.4.45, strsim 0.11.1, nucleo-matcher 0.3.1, image 0.25.10, ureq 3.5.2, windows 0.62.2 (HIGH)
- npm registry (queried 2026-11-13): layerchart 2.10.1 and its dependency list, layercake 11.0.0, d3-scale 4.0.3, d3-shape 3.2.1, barcode-detector 3.2.3, zxing-wasm 3.1.6, tesseract.js 7.0.0, uplot 1.6.32, chart.js 4.6.1 (HIGH)
- Local scratch build and run of rxing 0.9.4 with the feature set above: decode of EAN-13, UPC-A, EAN-8 including rotation and blur, and failure at about 2 px per module (HIGH, first-hand)
- rxing README: https://github.com/rxing-core/rxing (formats, feature flags, limitations) (HIGH)
- Open Food Facts API introduction: https://openfoodfacts.github.io/openfoodfacts-server/api (rate limits 15/min product, 10/min search; User-Agent format; v3 recommended, v2 deprecated; ODbL/DbCL/CC BY-SA) (HIGH)
- Live Open Food Facts calls on 2026-11-13: `/api/v3/product/3017624010701` and `search.openfoodfacts.org/search?q=kind+bars` (HIGH)
- FoodData Central download page: http://fdc.nal.usda.gov/download-datasets/ (release dates and sizes; SR Legacy final April 2018) (HIGH). Public-domain/CC0 status was not stated on the pages fetched; PROJECT.md asserts it, confirm the exact wording before release (MEDIUM).
- Canadian Nutrient File: https://www.canada.ca/en/health-canada/services/food-nutrition/healthy-eating/nutrient-data/canadian-nutrient-file-2015-download-files.html and the Open Government Portal entry https://open.canada.ca/data/en/dataset/90a31d6a-9131-4f31-a156-cd1f3b2717fe (2026 edition, 5,993 foods; licence wording came from a secondary aggregator, confirm on open.canada.ca) (MEDIUM)
- Compendium: https://pacompendium.com/ and https://pacompendium.com/adult-compendium/ (terms quoted above; PDF only) ; paper https://pubmed.ncbi.nlm.nih.gov/38242596/ (MEDIUM; licence nuance unresolved)
- Chrome shape detection docs https://developer.chrome.com/docs/capabilities/shape-detection (macOS, ChromeOS, Android) and MDN https://developer.mozilla.org/en-US/docs/Web/API/Barcode_Detection_API (experimental) (MEDIUM; WebView2 itself not tested)
- barcode-detector polyfill: https://github.com/Sec-ant/barcode-detector (CDN-loaded wasm by default) (HIGH)
- ocrs: https://github.com/robertknight/ocrs and model sizes at https://huggingface.co/robertknight/ocrs/tree/main (MEDIUM; quality on labels unmeasured)
- OCR on food packaging benchmark: https://arxiv.org/abs/2510.03570v1 (LOW-MEDIUM; abstract-level only)

---
*Stack research for: nutrition tracker milestone*
*Researched: 2026-11-13*
