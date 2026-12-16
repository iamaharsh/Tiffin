// Text size and weight, remembered on this device like the theme. app.css reads data-text-size and data-weight on <html>.
// Follow Device sets no size at all, so the phone's own text size still applies where the browser passes it on (the text-scale meta in index.html: Chrome, Edge).
export type TextSize = 'device' | 'large' | 'larger' | 'largest'
export type TextWeight = 'standard' | 'bolder'

export const textSizes: TextSize[] = ['device', 'large', 'larger', 'largest']
export const textWeights: TextWeight[] = ['standard', 'bolder']

const remembered = (k: string) => { try { return localStorage.getItem(k); } catch { return null; } };
const remember = (k: string, v: string) => { try { localStorage.setItem(k, v); } catch { /* private mode */ } };

/** the choices and what is on screen, shared so Settings shows the same thing the page uses */
export const text = $state({
  size: textSizes.find((s) => s === remembered('text-size')) ?? 'device',
  weight: textWeights.find((w) => w === remembered('text-weight')) ?? 'standard',
})

/** put the choices on <html>; "device" and "standard" remove their attribute so the defaults (and the phone's own size) apply */
export function applyText() {
  const root = document.documentElement.dataset
  if (text.size === 'device') delete root.textSize
  else root.textSize = text.size
  if (text.weight === 'standard') delete root.weight
  else root.weight = text.weight
}

export function chooseTextSize(s: TextSize) {
  text.size = s
  remember('text-size', s)
  applyText()
}

export function chooseTextWeight(w: TextWeight) {
  text.weight = w
  remember('text-weight', w)
  applyText()
}
