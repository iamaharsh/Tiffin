// The language of the interface. The English text of a message is its key: tx('Cancel') shows "Cancel" until the chosen language's
// catalog (src/locales/<code>.tsv, id<TAB>translation, ids from src/locales/source.tsv) has a translation, so a missing one
// is English, never blank. Only the interface is translated; recipes, foods and anything the user typed stay as they are.
// The choice is kept on this device like the theme. Screens redraw in place when it changes (tx reads `ui`), so a running timer survives.
import registry from '../locales/languages.json';

export type Language = { code: string; name: string; rtl?: boolean; latin?: boolean; plurals: string[]; fmt: string };
export type Params = Record<string, string | number | null | undefined>;

/** the shipped languages: each passed tools/i18n-check.mjs (every message present, placeholders and plural forms right) */
export const languages: Language[] = registry;
export const DEVICE = 'device';
const PSEUDO = 'xx'; // development only: every translated message in brackets, so English that is missing them was never wrapped

const remembered = (k: string) => { try { return localStorage.getItem(k); } catch { return null; } };
const remember = (k: string, v: string) => { try { localStorage.setItem(k, v); } catch { /* private mode */ } };

/** the choice (a language code or DEVICE), the language on screen, and a counter that bumps when a catalog arrives */
export const ui = $state({ choice: DEVICE, code: 'en', v: 0 });

let table: Map<string, string> | null = null; // English message -> translation; null while English is showing
let forms: string[] = ['one', 'other'];

const catalogs = import.meta.glob('../locales/*.tsv', { query: '?raw', import: 'default' }) as Record<string, () => Promise<string>>;
const lines = (tsv: string) => tsv.split(/\r?\n/).map((l) => l.split('\t')).filter((p) => p.length >= 2);

/** the shipped language that best matches the device's list of preferred languages, or English */
export function deviceLanguage(tags: readonly string[] = navigator.languages ?? [navigator.language]): string {
  const alias: Record<string, string> = { hi: 'hi-Latn', bn: 'bn-Latn', pa: 'pa-Latn', no: 'nb', nn: 'nb', tl: 'fil', iw: 'he', in: 'id' };
  for (const tag of tags) {
    const t = tag.toLowerCase();
    if (/^zh\b.*(hant|-tw|-hk|-mo)/.test(t) && languages.some((l) => l.code === 'zh-Hant')) return 'zh-Hant';
    const base = t.split('-')[0];
    const hit = languages.find((l) => l.code.toLowerCase() === t) ?? languages.find((l) => l.code.toLowerCase() === (alias[base] ?? base).toLowerCase());
    if (hit) return hit.code;
    if (base === 'en') return 'en';
  }
  return 'en';
}

const known = (code: string | null): code is string => !!code && (code === PSEUDO ? !!import.meta.env.DEV : languages.some((l) => l.code === code));

/** Fetch a language's catalog; null for English. A catalog that can't be loaded leaves English showing. */
async function load(code: string): Promise<{ table: Map<string, string> | null; forms: string[] }> {
  if (code === 'en') return { table: null, forms: ['one', 'other'] };
  if (code === PSEUDO) return { table: null, forms: ['one', 'other'] };
  const [source, own] = await Promise.all([catalogs['../locales/source.tsv'](), catalogs[`../locales/${code}.tsv`]()]);
  const english = new Map(lines(source).map(([id, en]) => [id, en]));
  const t = new Map<string, string>();
  for (const [id, text] of lines(own)) { const en = english.get(id); if (en && text) t.set(en, text); }
  return { table: t, forms: languages.find((l) => l.code === code)?.plurals ?? ['one', 'other'] };
}

function apply(code: string, loaded: { table: Map<string, string> | null; forms: string[] }) {
  table = loaded.table;
  forms = loaded.forms;
  ui.code = code;
  const lang = languages.find((l) => l.code === code);
  const root = document.documentElement;
  root.lang = lang?.fmt ?? 'en';
  root.dir = lang?.rtl ? 'rtl' : 'ltr';
  ui.v++;
}

/** Set the language from the remembered choice before the first paint. */
export async function initLanguage(): Promise<void> {
  const saved = remembered('lang');
  ui.choice = known(saved) ? saved : DEVICE;
  const code = ui.choice === DEVICE ? deviceLanguage() : ui.choice;
  try { apply(code, await load(code)); } catch { apply('en', await load('en')); }
}

/** Settings: switch language (or DEVICE) and remember it; the page redraws without reloading. */
export async function chooseLanguage(choice: string): Promise<void> {
  const code = choice === DEVICE ? deviceLanguage() : choice;
  const loaded = await load(code); // a failure leaves the old language and choice as they were
  ui.choice = choice;
  remember('lang', choice);
  apply(code, loaded);
}

const fill = (s: string, p: Params) => s.replace(/\{(\w+)\}/g, (m, k) => (k in p ? String(p[k] ?? '') : m));
const pseudo = (s: string) => `«${s}»`;

/** Translate a message. Write the English as a plain string; {name} marks a value, given in params. */
export function tx(text: string, params?: Params): string {
  ui.v; // subscribe: a screen that called tx() redraws when the language changes
  const s = ui.code === PSEUDO ? pseudo(text) : table?.get(text) ?? text;
  return params ? fill(s, params) : s;
}

/** The right form of a message that counts, for n, with {n} and any other placeholders still in it. */
export function pick(one: string, other: string, n: number): string {
  ui.v;
  const own = table?.get(`${one}|${other}`);
  let s: string;
  if (own) {
    const parts = own.split('|');
    const cat = new Intl.PluralRules(languages.find((l) => l.code === ui.code)?.fmt ?? 'en').select(n);
    const at = forms.indexOf(cat);
    s = parts[at >= 0 && at < parts.length ? at : parts.length - 1];
  } else s = n === 1 ? one : other;
  return ui.code === PSEUDO ? pseudo(s) : s;
}

/** Translate a message that counts: the English singular and plural, e.g. txn('{n} meal', '{n} meals', 3). {n} is the count. */
export const txn = (one: string, other: string, n: number, params?: Params): string => fill(pick(one, other, n), { n, ...params });

/** Mark a message that is stored now and translated where it is shown, e.g. a table of labels: txm('Home') here, tx(label) in the markup. */
export const txm = <T extends string>(text: T): T => text;

/** The locale for dates and weekday and month names: the language on screen (Latin digits, Gregorian calendar, so what is shown can be typed back); English keeps the device's. */
export function formatLocale(): string | undefined {
  ui.v;
  if (ui.code === 'en' || ui.code === PSEUDO) return undefined; // English keeps the device's own date style (day first in the UK, and so on)
  const lang = languages.find((l) => l.code === ui.code);
  return lang ? `${lang.fmt}-u-ca-gregory-nu-latn` : undefined;
}
