// Scripted check of back.ts: guards pushed only from a tap, which layer a back press closes, the start-tab step and the second press.
// The fake browser follows what Android's WebView does (measured on the emulator): a history push made with no gesture marks the entry
// before it skippable, and the back key will not step onto a skippable entry, so the app closes instead.
// Run after any change to back.ts: node desktop/tools/back-check.mjs
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { fileURLToPath, pathToFileURL } from 'node:url';
import ts from 'typescript';

const here = (p) => fileURLToPath(new URL(p, import.meta.url));
const src = readFileSync(here('../src/lib/back.ts'), 'utf8');
const dir = here('../node_modules/.back-check/');

let failed = 0;
const check = (name, actual, expected) => {
  const ok = JSON.stringify(actual) === JSON.stringify(expected);
  console.log(`${ok ? 'PASS' : 'FAIL'}  ${name}${ok ? '' : ` (got ${JSON.stringify(actual)}, expected ${JSON.stringify(expected)})`}`);
  if (!ok) failed++;
};

// a browser in miniature: a history list with a position, window listeners, and the gesture rule above
const heard = {};
let entries, at, gesture, phone, queued;
const reset = () => { entries = [{ s: null, skip: false }]; at = 0; gesture = false; phone = true; queued = []; for (const k in heard) delete heard[k]; };
const fire = (type) => (heard[type] ?? []).slice().forEach((f) => f());
const flush = () => { while (queued.length) queued.shift()(); }; // history.go() reports back after the current handler returns
globalThis.window = globalThis;
globalThis.history = {
  get state() { return entries[at].s; },
  get length() { return entries.length; },
  pushState(s) { if (!gesture) entries[at].skip = true; entries.splice(at + 1); entries.push({ s, skip: false }); at++; },
  go(d) { queued.push(() => { at += d; fire('popstate'); }); },
};
globalThis.matchMedia = () => ({ get matches() { return phone; } });
globalThis.addEventListener = (t, f) => { (heard[t] ??= []).includes(f) || heard[t].push(f); };
globalThis.removeEventListener = (t, f) => { heard[t] = (heard[t] ?? []).filter((x) => x !== f); };
/** a tap: the page's click handlers run with a gesture, and the touch counts as the person using the page */
const tap = () => { gesture = true; entries.forEach((e) => (e.skip = false)); fire('click'); gesture = false; };
/** the back key: steps onto the entry below and tells the page; 'left' when the browser would not step (the app closes) */
const back = () => {
  if (at === 0 || entries[at - 1].skip) return 'left';
  at--; fire('popstate'); flush();
  return 'stayed';
};
const clean = () => entries.every((e) => !e.skip); // nothing ever pushed without a gesture

try {
  mkdirSync(dir, { recursive: true });
  const js = ts.transpileModule(src, { compilerOptions: { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.ESNext } }).outputText;
  const file = dir + 'back.mjs';
  writeFileSync(file, js);
  const { armBack, pushLayer } = await import(pathToFileURL(file).href);

  const log = [];
  let onStart = false;
  const toStart = () => (log.push('toStart'), !onStart);
  const hint = () => log.push('hint');

  reset();
  let stop = armBack(toStart, hint);
  check('arming pushes nothing (a push with no gesture would make every later back press leave)', [entries.length, clean()], [1, true]);
  tap();
  check('the first tap puts the guards on, all pushed from the tap', [entries.length, at, clean()], [7, 6, true]);
  tap(); tap();
  check('more taps add nothing while the guards are full', entries.length, 7);

  const a = pushLayer(() => log.push('a'));
  const b = pushLayer(() => log.push('b'));
  log.length = 0;
  check('back is heard and the app stays', back(), 'stayed');
  check('back closes the newest layer first', log, ['b']);
  check('and pushes nothing', [entries.length, clean()], [7, true]);
  b(); log.length = 0;
  back();
  check('a layer that went away is not called, the one under it is', log, ['a']);
  a(); log.length = 0;

  const stays = pushLayer(() => log.push('stays')); // a layer that does not close itself (a discard prompt)
  back(); back();
  check('a layer that stays open is reached by every press', log, ['stays', 'stays']);
  stays(); log.length = 0;

  back();
  check('no layer, not on the start tab: goes to the start tab, no hint', log, ['toStart']);
  check('five presses with no tap between them have not used up the six guards', at, 1);

  onStart = true; log.length = 0;
  check('on the start tab the press is still heard', back(), 'stayed');
  check('on the start tab: asks for a second press', log, ['toStart', 'hint']);
  check('and has spent the spare guards, so the next press is the one that leaves', [at, depthOf()], [0, 0]);
  check('the second press leaves', back(), 'left');

  // a tap after the hint means they are staying: the guards come back, and leaving takes two presses again
  reset(); stop(); stop = armBack(toStart, hint); log.length = 0;
  tap(); back();
  check('(fresh page, on the start tab) the first press only asks', [log, at], [['toStart', 'hint'], 0]);
  tap();
  check('a tap after the hint puts the guards back', [entries.length, at, clean()], [7, 6, true]);
  log.length = 0; back();
  check('and the next press asks again instead of leaving', log, ['toStart', 'hint']);
  check('then leaves', back(), 'left');

  // layers opened and closed by taps (the X, a tap outside) never grow history
  reset(); stop(); stop = armBack(toStart, hint); onStart = false;
  for (let i = 0; i < 30; i++) { tap(); const l = pushLayer(() => {}); tap(); l(); if (i % 3 === 0) back(); }
  check('history never grows past the guards, however many layers open and close', [entries.length <= 7, clean()], [true, true]);

  // forward onto a guard (a narrow desktop window's Forward button) closes nothing
  reset(); stop(); stop = armBack(toStart, hint); tap(); back(); back(); log.length = 0;
  const l2 = pushLayer(() => log.push('forward-closed'));
  at++; fire('popstate'); flush();
  check('stepping forward is not a back press', log, []);
  l2();

  // not a phone: no guards, nothing handled
  reset(); stop(); phone = false; stop = armBack(toStart, hint); tap();
  check('not a phone: a tap pushes nothing', entries.length, 1);

  phone = true; reset(); stop(); stop = armBack(toStart, hint); tap(); stop(); log.length = 0;
  const late = pushLayer(() => log.push('late'));
  back(); tap();
  check('stopped: back is no longer handled here and taps push nothing', [log, entries.length], [[], 7]);
  late();
} catch (e) {
  console.log(`FAIL  threw: ${e?.stack ?? e}`);
  failed++;
}

function depthOf() { return entries[at].s?.tiffinGuard ?? 0; }

console.log(failed ? `back-check: ${failed} failed` : 'back-check: all passed');
process.exit(failed ? 1 : 0);
