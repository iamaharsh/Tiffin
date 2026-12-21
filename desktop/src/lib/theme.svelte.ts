// Light unless Follow Windows or Dark was picked, remembered on this computer. The page reads data-theme, and the window call keeps the title bar and Mica in step (G-02.1-8).
import { setWindowTheme, isWeb, isMobile } from './transport'

export type Theme = 'system' | 'light' | 'dark'

const remembered = (k: string) => { try { return localStorage.getItem(k); } catch { return null; } };
const remember = (k: string, v: string) => { try { localStorage.setItem(k, v); } catch { /* private mode */ } };

const query = matchMedia('(prefers-color-scheme: dark)')

/** Light until a person picks otherwise. A stored 'system' is a pick (Follow Windows) and is kept; nothing stored, or anything unknown, is light. */
export function savedTheme(): Theme {
  const t = remembered('theme')
  return t === 'light' || t === 'dark' || t === 'system' ? t : 'light'
}

/** the choice and what is on screen now, shared so Settings and the sidebar switch stay in step */
export const look = $state({ choice: savedTheme(), dark: false })

// Web only: the browser's own bar (theme-color: two metas from vite.web.config.ts, one per system scheme) has to follow the page, not the system. Same colours as --page in app.css.
const bar = () => document.querySelectorAll<HTMLMetaElement>('meta[name="theme-color"]').forEach(m => { m.content = look.dark ? '#2b2118' : '#fff6e9' })

// shortcut: on Android the bands behind the status and gesture bars (tiffin_edge) and their icons follow the phone's night mode, not this choice, so a light app on a dark phone gets dark bands; fix with a JS bridge into MainActivity, checked on the emulator.

export function applyTheme(t: Theme): Promise<void> {
  look.choice = t
  look.dark = t === 'system' ? query.matches : t === 'dark'
  document.documentElement.dataset.theme = look.dark ? 'dark' : 'light'
  bar()
  // The page is already themed, so a refused or missing window call only leaves the title bar on the Windows setting and must never stop start-up.
  return setWindowTheme(t === 'system' ? null : t)
}

export function chooseTheme(t: Theme): Promise<void> {
  remember('theme', t)
  return applyTheme(t)
}

/** The sidebar switch: the opposite of what is showing; landing back on the system's own scheme follows the system again,
 *  so a quick "too bright right now" never pins the theme against later system changes. */
export function flipTheme(): Promise<void> {
  const wantDark = !look.dark
  // On Windows a forced choice also forces the window, so the query then reports that and not Windows: there a forced
  // choice stays forced, and Settings' Follow Windows goes back. Elsewhere the query is the device's own scheme.
  const systemKnown = look.choice === 'system' || isWeb || isMobile
  return chooseTheme(systemKnown && wantDark === query.matches ? 'system' : wantDark ? 'dark' : 'light')
}

// The query reports the window's theme after a forced choice and Windows again after Follow Windows, so this also corrects the moment of switching back.
query.addEventListener('change', () => {
  if (savedTheme() === 'system') {
    look.dark = query.matches
    document.documentElement.dataset.theme = query.matches ? 'dark' : 'light'
    bar()
  }
})
