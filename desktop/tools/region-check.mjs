// Scripted check of region.ts: which country a device says it is in.
// Run after any change to region.ts: node desktop/tools/region-check.mjs
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { fileURLToPath, pathToFileURL } from 'node:url';
import ts from 'typescript';

const here = (p) => fileURLToPath(new URL(p, import.meta.url));
const dir = here('../node_modules/.region-check/');

let failed = 0;
const check = (name, actual, expected) => {
  const ok = actual === expected;
  console.log(`${ok ? 'PASS' : 'FAIL'}  ${name}${ok ? '' : ` (got ${JSON.stringify(actual)}, expected ${JSON.stringify(expected)})`}`);
  if (!ok) failed++;
};

mkdirSync(dir, { recursive: true });
const js = ts.transpileModule(readFileSync(here('../src/lib/region.ts'), 'utf8'), { compilerOptions: { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.ESNext } }).outputText;
writeFileSync(dir + 'region.mjs', js);
const { deviceCountry } = await import(pathToFileURL(dir + 'region.mjs').href);

// the same zone lists the browser gives, so this checks the order of the signals as well as the lookup
const zonesOf = (r) => { try { return new Intl.Locale('und-' + r).getTimeZones?.() ?? []; } catch { return []; } };
const at = (zone, locale, languages = [locale], zones = zonesOf) => deviceCountry({ zone, locale, languages, zonesOf: zones });

// this PC: English (United States) display language, Canadian regional format, British Columbia
check('Windows in British Columbia, regional format Canada', at('America/Vancouver', 'en-CA', ['en-US', 'en']), 'CA');
check('the zone beats a US regional format in Toronto', at('America/Toronto', 'en-US'), 'CA');
check('the zone beats a Canadian format in New York', at('America/New_York', 'en-CA'), 'US');
check('Hawaii is the United States', at('Pacific/Honolulu', 'en'), 'US');
check('London is the United Kingdom', at('Europe/London', 'en-GB'), 'GB');
// a real zone outside the three is somewhere else, whatever the format says: kg and km/h, and the choice is still recorded
check('Dublin is not', at('Europe/Dublin', 'en-IE'), 'ZZ');
check('Berlin, German format', at('Europe/Berlin', 'de-DE'), 'ZZ');
check('an American English format in Berlin is still Berlin', at('Europe/Berlin', 'en-US'), 'ZZ');
check('an American English format in India is still India', at('Asia/Kolkata', 'en-US', ['en-US', 'hi-IN']), 'ZZ');
// no real zone says nothing about where: the regional format, then the languages
check('UTC and an American format', at('UTC', 'en-US'), 'US');
check('an offset zone and a Canadian format', at('Etc/GMT+8', 'en-CA'), 'CA');
check('a bare language says nothing, so the language list is read', at('UTC', 'en', ['en', 'hi-IN']), 'IN');
check('nothing at all', at('', 'en', ['en']), '');
// a browser that can't list a country's zones: the regional format
check('no zone lists', at('America/Vancouver', 'en-CA', ['en-US'], () => []), 'CA');
check('no zone lists and a bare format', at('America/Vancouver', 'en', ['en-US'], () => []), 'US');
check('a broken tag is skipped', at('', 'x', ['!!', 'fr-CA']), 'CA');
// every zone the lists name is found, both as listed and as this engine reports it back (the two can spell a zone differently)
const strays = [];
for (const home of ['CA', 'US', 'GB']) {
  for (const zone of zonesOf(home)) {
    const reported = new Intl.DateTimeFormat('en', { timeZone: zone }).resolvedOptions().timeZone;
    for (const z of new Set([zone, reported])) if (at(z, 'de-DE') !== home) strays.push(`${z} (${home})`);
  }
}
check('every Canadian, American and British zone is found', strays.join(', '), '');

if (failed) {
  console.log(`${failed} check(s) failed`);
  process.exit(1);
}
console.log('region-check: all passed');
