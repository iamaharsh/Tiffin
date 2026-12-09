// Label photos on the phone: the Android shell reads the text with ML Kit (TiffinOcr, see TiffinOcr.kt) and the
// crate parses it, as it does for a Windows photo. Where the bridge isn't there (desktop, web) this is all inert.
type Bridge = { recognize: (id: string, base64: string) => void };
const bridge = (): Bridge | undefined => (window as unknown as { TiffinOcr?: Bridge }).TiffinOcr;

export const hasPhoneOcr = () => typeof bridge()?.recognize === 'function';

const pending = new Map<string, { ok: (t: string) => void; fail: (e: Error) => void }>();
(window as unknown as { __tiffinOcr: (id: string, text: string, error: string) => void }).__tiffinOcr = (id, text, error) => {
  const p = pending.get(id);
  pending.delete(id);
  if (error) p?.fail(new Error(error));
  else p?.ok(text);
};
let seq = 0;
const recognize = (base64: string) =>
  new Promise<string>((ok, fail) => {
    const id = String(++seq);
    pending.set(id, { ok, fail });
    bridge()!.recognize(id, base64);
  });

const LONGEST = 2000; // enough for small print, small enough to send and read quickly

/** The picture as a JPEG (base64), scaled to LONGEST, optionally turned half way round. */
function draw(img: ImageBitmap, turned: boolean): string {
  const k = Math.min(1, LONGEST / Math.max(img.width, img.height));
  const w = Math.max(1, Math.round(img.width * k));
  const h = Math.max(1, Math.round(img.height * k));
  const c = document.createElement('canvas');
  c.width = w;
  c.height = h;
  const g = c.getContext('2d')!;
  if (turned) {
    g.translate(w, h);
    g.rotate(Math.PI);
  }
  g.drawImage(img, 0, 0, w, h);
  return c.toDataURL('image/jpeg', 0.9).split(',')[1];
}

/** The text found in the photo, upright and then turned round (a box photographed upside down has no tag to fix it). */
export async function photoTexts(file: File): Promise<string[]> {
  const img = await createImageBitmap(file, { imageOrientation: 'from-image' }); // upright, whatever the camera tag says
  try {
    return [await recognize(draw(img, false)), await recognize(draw(img, true))];
  } finally {
    img.close();
  }
}
