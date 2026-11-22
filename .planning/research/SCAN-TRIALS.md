# Scan trials on real photos (2026-11-22)

Five phone photos from the owner in `scan-photos/` (Samsung, 3000x4000, all with an EXIF orientation tag):

| Photo | What | Printed code / values |
|---|---|---|
| 144423 | Soy milk label, per 1 cup (250 mL) | 100 kcal, F 4, C 8, fibre 2, sugar 5, P 7, Na 115 |
| 144437 | Cooking-spray can barcode, slightly blurry, curved | UPC-A 815074022915 |
| 144628 | Protein bar label, box held upside down, per 1 bar (60 g) | 240 kcal, F 9, C 22, fibre 2, sugar 1, P 21, Na 135 |
| 144727 | Tofu box barcode | UPC-A 196633823717 |
| 144751 | Egg white label, per 1/3 cup (100 g) | 45 kcal, F 0, C 1, fibre 0, sugar 0, P 10, Na 160 |

None shows kJ; test the kJ conversion from typed text.

## Findings

1. **EXIF orientation is the first bug.** Phones save the pixels sideways plus a tag; the `image` crate ignores the tag unless asked. Without it Windows OCR returned nonsense on 2 of 3 labels, and the tofu barcode decoded only after a 90° turn. Fixed in `labels::open_upright` (slice 1).
2. **Windows OCR is good enough; no `ocrs` bake-off needed for now.** Upright, it read all seven values of every label correctly (about 2-3 s each). An upside-down box needs one 180° retry (4.5 s total).
3. **rxing (0.9.4, default features; it does not build with them off):**
   - Tofu: read at every size from 3000 down to 500 px.
   - Spray can: never read from the whole photo at any size or in grid windows; only from a tight hand crop shrunk to 400 px.
   - False reads: on label photos it returned UPC-E/EAN-8 codes that are not there (03810903, 10776106, 81112777, 14494244), each at one size only, and a DataMatrix when all formats were allowed. Allow only EAN-13, UPC-A, EAN-8, UPC-E, and accept a code only when two different sizes agree and the check digit holds.
   - Cost: about 0.25 s per size and rotation tried, so keep the try list short.
4. **OCR digits rescue the blurry barcode.** Windows OCR read the printed digits under both barcodes (`8 | 15074 02291 | 5` and `1 | 96633 82371 7`); joined, both pass the check digit. Use this as the fallback when rxing finds nothing, and show the number for the user to confirm before any lookup.
5. **Serving in mL** (soy milk "1 cup (250 mL)") is stored as 250 g by the existing parser. Fix in the label-draft slice using `serving_ml`.

## 05-01 slices

1. Label photo upright + 180° retry (done).
2. Barcode from photo: rxing with retail formats and multi-size agreement, OCR-digits fallback, check digit always verified; tests on these photos kept out of the repo (owner's photos), plus synthetic tests (done).
3. Open Food Facts product lookup (`off::product`) with the existing product cache (`OffCache::get`, works offline for scanned-before products) and the existing `suspect` check for impossible values (done). Uses the **v2** endpoint, not v3: the v3 docs (2026-11) call it "under development, expect changes" and leave the read response shape unclear; both share the documented 100 product reads a minute. The app's own 8-a-minute limiter is far below that.
3b. Later: point the My Foods "barcode or link" box (`labels::lookup`, its own older v2 call) at `off::product`, so typed codes get the check digit too and there is one request path.
4. Label draft: per serving vs per 100 g, kJ to kcal, mL servings, obvious-error flags, nothing saved without review.
5. UI: pick or drop a photo in the diary's add-food dialog; the not-found chain (database, barcode, label photo, manual).
