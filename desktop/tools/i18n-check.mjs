// Keeps the interface translations honest.
//   node tools/i18n-check.mjs            check: every message in the code has an id in src/locales/source.tsv, and every language
//                                        in src/locales/languages.json has all of them, with the same {placeholders} and the
//                                        right number of plural forms
//   node tools/i18n-check.mjs --write    add messages that are new in the code to source.tsv (ids are never reused or renumbered)
//   node tools/i18n-check.mjs --list     print the messages found in the code
// A language file is src/locales/<code>.tsv: one "id<TAB>translation" per line; a counting message holds one form per plural
// category of the language, separated by |, in the order given by "plurals" in languages.json.
import { createRequire } from 'node:module';
import { readFileSync, writeFileSync, readdirSync, statSync, existsSync } from 'node:fs';
import { join, relative, dirname } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const src = join(root, 'src');
const locales = join(src, 'locales');
const req = createRequire(join(root, 'package.json'));
const svelte = await import(pathToFileURL(req.resolve('svelte/compiler')).href);
const parse = svelte.parse ?? svelte.default.parse;

const walk = (d, o = []) => { for (const f of readdirSync(d)) { const p = join(d, f); if (f === 'locales') continue; statSync(p).isDirectory() ? walk(p, o) : o.push(p); } return o; };
const holes = (s) => new Set([...s.matchAll(/\{(\w+)\}/g)].map((m) => m[1]));

/** every message in the code: key -> { plural, where } */
function scan() {
  const found = new Map();
  const add = (key, plural, where) => { if (!found.has(key)) found.set(key, { plural, where }); };
  const str = (n) => (n && n.type === 'Literal' && typeof n.value === 'string' ? n.value : n && n.type === 'TemplateLiteral' && !n.expressions.length ? n.quasis[0].value.cooked : null);
  const attrText = (a) => (a && Array.isArray(a.value) && a.value.every((v) => v.type === 'Text') ? a.value.map((v) => v.data).join('') : a && a.value && a.value.type === 'ExpressionTag' ? str(a.value.expression) : null);
  for (const file of walk(src).filter((f) => /\.(svelte|ts)$/.test(f))) {
    const isTs = file.endsWith('.ts');
    const text = isTs ? '<script lang="ts">' + readFileSync(file, 'utf8') + '</script>' : readFileSync(file, 'utf8');
    if (!/\b(tx|txn|txm)\(|<Tx[\s>]/.test(text)) continue;
    const where = relative(src, file).replace(/\\/g, '/');
    const ast = parse(text, { modern: true, filename: file });
    (function go(n) {
      if (!n || typeof n !== 'object') return;
      if (Array.isArray(n)) { n.forEach(go); return; }
      if (n.type === 'CallExpression' && n.callee.type === 'Identifier') {
        const name = n.callee.name;
        if ((name === 'tx' || name === 'txm') && str(n.arguments[0]) !== null) add(str(n.arguments[0]), false, where);
        if (name === 'txn' && str(n.arguments[0]) !== null && str(n.arguments[1]) !== null) add(`${str(n.arguments[0])}|${str(n.arguments[1])}`, true, where);
      }
      if (n.type === 'Component' && n.name === 'Tx') {
        const msg = attrText(n.attributes.find((a) => a.name === 'msg')), plural = attrText(n.attributes.find((a) => a.name === 'plural'));
        if (msg !== null) plural !== null ? add(`${msg}|${plural}`, true, where) : add(msg, false, where);
      }
      for (const k of Object.keys(n)) if (!['type', 'start', 'end', 'loc'].includes(k)) go(n[k]);
    })([ast.instance?.content, ast.module?.content, ast.fragment]);
  }
  return found;
}

// \r?: a Windows checkout (the release runner) gives the files CRLF line ends
const readTsv = (file) => (existsSync(file) ? readFileSync(file, 'utf8').split(/\r?\n/).filter(Boolean).map((l) => { const i = l.indexOf('\t'); return [l.slice(0, i), l.slice(i + 1)]; }) : []);

const found = scan();
if (process.argv.includes('--list')) { for (const [k, v] of found) console.log(`${v.plural ? 'N' : ' '} ${v.where}\t${k}`); console.log(found.size, 'messages'); process.exit(0); }

const sourcePath = join(locales, 'source.tsv');
const source = readTsv(sourcePath);
const ids = new Map(source.map(([id, key]) => [key, id]));
const byId = new Map(source.map(([id, key]) => [id, key]));
let problems = 0;
const bad = (m) => { console.log('FAIL ' + m); problems++; };

for (const k of found.keys()) if (/[\t\n]/.test(k)) bad(`a message has a tab or line break: ${JSON.stringify(k)}`);
const fresh = [...found.keys()].filter((k) => !ids.has(k));
if (process.argv.includes('--write')) {
  let next = source.reduce((m, [id]) => Math.max(m, Number(id)), 0) + 1;
  const add = fresh.map((k) => `${next++}\t${k}`);
  writeFileSync(sourcePath, (source.length ? readFileSync(sourcePath, 'utf8').replace(/\n*$/, '\n') : '') + add.join('\n') + (add.length ? '\n' : ''));
  console.log(`source.tsv: ${add.length} added, ${source.length + add.length} in all`);
  process.exit(problems ? 1 : 0);
}
if (fresh.length) bad(`${fresh.length} messages in the code are not in source.tsv (run: node tools/i18n-check.mjs --write), e.g. ${JSON.stringify(fresh[0])}`);
else console.log(`PASS  all ${found.size} messages in the code have an id`);
const unused = source.filter(([, k]) => !found.has(k));
if (unused.length) console.log(`note  ${unused.length} ids in source.tsv are no longer used in the code (kept, so translations stay attached)`);

const languages = JSON.parse(readFileSync(join(locales, 'languages.json'), 'utf8'));
const NATIVE = /[\u0900-\u097F\u0980-\u09FF\u0A00-\u0A7F]/; // Devanagari, Bengali, Gurmukhi: the three languages asked for in Roman letters
for (const lang of languages) {
  if (lang.code === 'en') continue;
  const file = join(locales, `${lang.code}.tsv`);
  if (!existsSync(file)) { bad(`${lang.code}: ${lang.code}.tsv is missing`); continue; }
  const rows = readTsv(file);
  const have = new Map(rows.map(([id, t]) => [id, t]));
  if (have.size !== rows.length) bad(`${lang.code}: an id appears twice`);
  let missing = 0, wrongHoles = 0, wrongForms = 0, empty = 0, script = 0, firstMissing = '';
  for (const [key, meta] of found) {
    const id = ids.get(key);
    if (!id) continue; // already reported above
    const t = have.get(id);
    if (t === undefined) { if (!missing++) firstMissing = `${id} ${JSON.stringify(key)}`; continue; }
    if (!t.trim()) { empty++; continue; }
    if (lang.latin && NATIVE.test(t)) { if (!script++) bad(`${lang.code}: ${id} is not in Roman letters: ${t}`); }
    const forms = meta.plural ? t.split('|') : [t];
    if (meta.plural && forms.length !== lang.plurals.length) { if (!wrongForms++) bad(`${lang.code}: ${id} has ${forms.length} plural forms, ${lang.plurals.length} needed: ${t}`); continue; }
    const want = key.split('|').map(holes);
    const all = new Set(want.flatMap((h) => [...h]));
    const always = [...all].filter((h) => want.every((w) => w.has(h)));
    for (const f of forms) {
      const got = holes(f);
      if (always.some((h) => !got.has(h)) || [...got].some((h) => !all.has(h))) { if (!wrongHoles++) bad(`${lang.code}: ${id} has different {placeholders}: ${JSON.stringify(key)} -> ${f}`); break; }
    }
  }
  const extra = [...have.keys()].filter((id) => !byId.has(id));
  if (extra.length) bad(`${lang.code}: ${extra.length} ids are not in source.tsv`);
  if (missing) bad(`${lang.code}: ${missing} messages are missing, first ${firstMissing}`);
  if (empty) bad(`${lang.code}: ${empty} translations are empty`);
  if (!missing && !empty && !wrongHoles && !wrongForms && !script && !extra.length) console.log(`PASS  ${lang.code} ${lang.name}: ${found.size} messages`);
}
console.log(problems ? `i18n-check: ${problems} problem(s)` : 'i18n-check: all passed');
process.exit(problems ? 1 : 0);
