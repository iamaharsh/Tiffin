// The browser's own barcode reader (BarcodeDetector: Chrome on Android, macOS and ChromeOS). On an Android phone it is
// the only way to read a barcode, because Tauri can't send picture bytes to Rust there. Where it's missing (iPhone) and
// in the desktop app (the crate's reader also reads the digits under the bars with Windows OCR), callers use the crate's
// reader. The digits still go through the crate's search, which checks them.
// shortcut: a UPC-E code comes back as its 8 digits, not expanded to UPC-A as the crate's reader does, so a product kept
// under the UPC-A form isn't matched; expose the crate's upc_e_to_a through a JSON command if a small pack fails to match.
import { isMobile, isWeb } from './transport';

type Found = { rawValue: string };
export type Detector = { detect: (source: ImageBitmapSource) => Promise<Found[]> };
type DetectorClass = { new (options: { formats: string[] }): Detector; getSupportedFormats: () => Promise<string[]> };

const RETAIL = ['ean_13', 'upc_a', 'ean_8', 'upc_e']; // grocery codes only, as the crate's reader
let made: Promise<Detector | null> | undefined;

/** A reader for grocery barcodes, or null where the browser has none. */
export function retailDetector(): Promise<Detector | null> {
  made ??= (async () => {
    const D = (globalThis as unknown as { BarcodeDetector?: DetectorClass }).BarcodeDetector;
    if (!D || !(isWeb || isMobile)) return null;
    try {
      const formats = (await D.getSupportedFormats()).filter((f) => RETAIL.includes(f));
      return formats.length ? new D({ formats }) : null;
    } catch {
      return null; // a reader that can't list its formats can't be trusted to read
    }
  })();
  return made;
}
