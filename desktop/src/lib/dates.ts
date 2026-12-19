// Calendar dates typed by hand ("May 3, 1990", "5/3/1990", "1990-05-03") and shown the reader's way. Dates are ISO
// "YYYY-MM-DD" strings in UTC, so a day never shifts with the time zone. Names and order follow the language on screen (formatLocale).
import { formatLocale } from './i18n.svelte';

/** what depends on the locale is worked out once per locale, so a language change is picked up on the next call */
const perLocale = <T>(make: (loc: string | undefined) => T) => {
  const cache = new Map<string, T>();
  return () => {
    const loc = formatLocale();
    if (!cache.has(loc ?? '')) cache.set(loc ?? '', make(loc));
    return cache.get(loc ?? '')!;
  };
};

const iso = (y: number, m: number, d: number) => `${String(y).padStart(4, '0')}-${String(m).padStart(2, '0')}-${String(d).padStart(2, '0')}`;
const real = (y: number, m: number, d: number) => {
  const t = new Date(Date.UTC(y, m - 1, d));
  return t.getUTCFullYear() === y && t.getUTCMonth() === m - 1 && t.getUTCDate() === d;
};

/** "May 3, 1990" in the reader's language */
export const showDate = (s: string | null) =>
  s ? new Date(s + 'T00:00:00Z').toLocaleDateString(formatLocale(), { year: 'numeric', month: 'short', day: 'numeric', timeZone: 'UTC' }) : '';

/** "03/05/1990" or "05/03/1990": numeric, in the reader's order and separator, for typing into a box */
export const showNumericDate = (s: string | null) =>
  s ? new Date(s + 'T00:00:00Z').toLocaleDateString(formatLocale(), { year: 'numeric', month: '2-digit', day: '2-digit', timeZone: 'UTC' }) : '';

/** the same pattern as a hint: "dd/mm/yyyy" or "mm/dd/yyyy" */
export const numericHint = perLocale((loc) => new Intl.DateTimeFormat(loc, { year: 'numeric', month: '2-digit', day: '2-digit' })
  .formatToParts(new Date(Date.UTC(2001, 10, 22)))
  .map((p) => ({ day: 'dd', month: 'mm', year: 'yyyy' } as Record<string, string>)[p.type] ?? p.value)
  .join(''));

/** the reader's order for numeric dates: true when the day comes first (3/5/1990 is 3 May) */
const dayFirst = perLocale((loc) => {
  const parts = new Intl.DateTimeFormat(loc, { year: 'numeric', month: 'numeric', day: 'numeric' }).formatToParts(new Date(Date.UTC(2001, 10, 22)));
  return parts.findIndex((p) => p.type === 'day') < parts.findIndex((p) => p.type === 'month');
});

/** month names in English and the reader's language, long and short, lowercase -> 1..12 */
const monthNames = perLocale((reader) => {
  const m = new Map<string, number>();
  for (const loc of ['en', reader]) {
    for (const style of ['long', 'short'] as const) {
      const f = new Intl.DateTimeFormat(loc, { month: style, timeZone: 'UTC' });
      for (let i = 0; i < 12; i++) m.set(f.format(new Date(Date.UTC(2001, i, 15))).toLowerCase().replace('.', ''), i + 1);
    }
  }
  return m;
});

/** a two-digit year: the latest one that isn't in the future */
const fullYear = (y: number) => {
  if (y >= 100) return y;
  const now = new Date().getUTCFullYear();
  const c = Math.floor(now / 100) * 100 + y;
  return c > now ? c - 100 : c;
};

/** What was typed as an ISO date; null for an empty box, 'bad' when it can't be read. */
export function readDate(text: string): string | null | 'bad' {
  const t = text.trim().toLowerCase().replace(/,/g, ' ').replace(/(\d)(st|nd|rd|th)\b/g, '$1');
  if (!t) return null;
  let y: number, m: number, d: number;
  const nums = t.match(/^(\d{1,4})[\s./-]+(\d{1,2})[\s./-]+(\d{1,4})$/);
  const words = t.split(/[\s./-]+/).filter(Boolean);
  if (nums) {
    const [a, b, c] = [Number(nums[1]), Number(nums[2]), Number(nums[3])];
    if (nums[1].length === 4) [y, m, d] = [a, b, c]; // 1990-05-03
    else if (dayFirst()) [d, m, y] = [a, b, fullYear(c)];
    else [m, d, y] = [a, b, fullYear(c)];
  } else if (words.length === 3) {
    // a month name, or the start of one ("sept"): 3 letters or more, and only one month starts that way
    const month = (w: string) => {
      const names = monthNames();
      if (names.has(w)) return names.get(w)!;
      if (w.length < 3 || /\d/.test(w)) return undefined;
      const hits = new Set([...names].filter(([n]) => n.startsWith(w)).map(([, i]) => i));
      return hits.size === 1 ? [...hits][0] : undefined;
    };
    const at = words.findIndex((w) => month(w) !== undefined);
    if (at < 0) return 'bad';
    m = month(words[at])!;
    const rest = words.filter((_, i) => i !== at).map(Number);
    if (rest.some((n) => !Number.isInteger(n))) return 'bad';
    // "May 3 1990", "3 May 1990", "1990 May 3"
    [d, y] = rest[0] > 31 ? [rest[1], rest[0]] : [rest[0], fullYear(rest[1])];
  } else return 'bad';
  return real(y, m, d) ? iso(y, m, d) : 'bad';
}

/** A month's days for a calendar: blanks before the first so it lands on its weekday, weeks starting on `first` (0 Sunday). */
export function monthGrid(y: number, m: number, first: number): (string | null)[] {
  const start = (new Date(Date.UTC(y, m - 1, 1)).getUTCDay() - first + 7) % 7;
  const days = new Date(Date.UTC(y, m, 0)).getUTCDate();
  return [...Array(start).fill(null), ...Array.from({ length: days }, (_, i) => iso(y, m, i + 1))];
}

/** the reader's first day of the week (0 Sunday … 6 Saturday), Sunday when the browser can't say */
export const weekStart = (() => {
  try {
    const info = (new Intl.Locale(navigator.language) as Intl.Locale & { weekInfo?: { firstDay: number }; getWeekInfo?: () => { firstDay: number } });
    const day = (info.getWeekInfo?.() ?? info.weekInfo)?.firstDay;
    return day ? day % 7 : 0;
  } catch {
    return 0; // no week info in this browser
  }
})();

/** an ISO date moved by days (calendar keys) */
export const addDays = (s: string, n: number) => new Date(Date.parse(s + 'T00:00:00Z') + n * 86400000).toISOString().slice(0, 10);
