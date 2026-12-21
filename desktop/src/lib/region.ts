// The country this device is in, as a two-letter code ('' when it can't tell). It is read once, to start a new profile on the units that
// country writes in (the crate's country_units), and nothing is sent anywhere. The time zone says where the device is: Canada, the United
// States and the United Kingdom are the three whose units differ, and any other real zone is "ZZ", somewhere else (kg and km/h), which the
// regional format never overrules (an American English install in Berlin). Only when there is no real zone ("UTC", none) or the browser can't
// list a country's zones does the regional format decide ("English (Canada)" in Windows, which can differ from the display language in
// navigator.language), then the language list.
// shortcut: Firefox has no Intl.Locale.getTimeZones, so there the regional format decides; add a time-zone table if that proves wrong.

export type Env = {
  /** the IANA time zone, "America/Vancouver" */
  zone: string;
  /** the default locale, which on Windows follows the regional format */
  locale: string;
  languages: readonly string[];
  /** the time zones of one country, or none when this browser can't say */
  zonesOf: (region: string) => string[];
};

const HOMES = ['CA', 'US', 'GB'];
/** a real place that is none of those three */
const ELSEWHERE = 'ZZ';

// "UTC", "GMT" and "Etc/GMT+5" name an offset, not a place
const isPlace = (zone: string) => zone.includes('/') && !zone.startsWith('Etc/');

const regionOf = (tag: string): string => {
  try { return new Intl.Locale(tag).region ?? ''; } catch { return ''; }
};

const zonesOf = (region: string): string[] => {
  try { return (new Intl.Locale('und-' + region) as { getTimeZones?: () => string[] }).getTimeZones?.() ?? []; } catch { return []; }
};

const here = (): Env => ({
  zone: Intl.DateTimeFormat().resolvedOptions().timeZone ?? '',
  locale: Intl.DateTimeFormat().resolvedOptions().locale,
  languages: navigator.languages ?? [navigator.language],
  zonesOf,
});

export function deviceCountry(env: Env = here()): string {
  if (isPlace(env.zone)) {
    const lists = HOMES.map((r) => [r, env.zonesOf(r)] as const);
    const home = lists.find(([, zones]) => zones.includes(env.zone))?.[0];
    if (home) return home;
    if (lists.some(([, zones]) => zones.length)) return ELSEWHERE;
  }
  return regionOf(env.locale) || env.languages.map(regionOf).find(Boolean) || '';
}
