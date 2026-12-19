// English stand-in for src/lib/i18n.svelte.ts, for the check tools that compile components without Vite (that module needs
// import.meta.glob and a JSON import). It has the same exports and shows the English as written.
const fill = (s, p = {}) => s.replace(/\{(\w+)\}/g, (m, k) => (k in p ? String(p[k] ?? '') : m));
export const ui = { choice: 'device', code: 'en', v: 0 };
export const DEVICE = 'device';
export const languages = [];
export const tx = (text, params) => (params ? fill(text, params) : text);
export const pick = (one, other, n) => (n === 1 ? one : other);
export const txn = (one, other, n, params) => fill(pick(one, other, n), { n, ...params });
export const txm = (text) => text;
export const formatLocale = () => undefined;
export const deviceLanguage = () => 'en';
export const initLanguage = async () => {};
export const chooseLanguage = async () => {};
