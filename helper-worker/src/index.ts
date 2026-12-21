// helper.tiffin.fyi on Cloudflare: browsers can't read other sites' pages (CORS), so the web app asks here.
// It logs no addresses or content, and keeps one thing: a food a person chose to send (POST /suggest), the label's
// numbers and nothing else, for the owner to look over. helper/ (Rust) is the self-hosted form of the page, photo
// and search routes (not /suggest); keep their refusals and messages in step with it and with app/src/importer.rs.

interface Limit {
  limit(options: { key: string }): Promise<{ success: boolean }>;
}

interface Keep {
  put(key: string, value: string, options?: { expirationTtl?: number }): Promise<void>;
}

export interface Env {
  ORIGIN: string;
  FETCHES: Limit;
  SEARCHES: Limit;
  SUGGESTS: Limit;
  /** Workers KV: the foods people sent, a year each. */
  SUGGESTIONS: Keep;
}

const NOT_TIFFIN = 'This helper answers only the Tiffin web app.';
const NO_ADDRESS = 'Send the page address as ?url=…';
const BAD_QUERY = 'Search for a food name between 2 and 200 letters long.';
const ONLY_WEB = 'Tiffin only imports from web pages (http or https).';
const USER_IN_LINK = "Links with a user name or password in them aren't imported.";
const NOT_LOCAL = 'Tiffin imports only from web pages on the internet, not from this computer or your home network.';
const NOT_AN_ADDRESS = "That isn't a web address.";
const TOO_MANY_REDIRECTS = 'The page redirected more than 5 times, so Tiffin stopped.';
const TOO_SLOW = 'The site took too long to answer, so Tiffin stopped.';
const PAGE_TOO_BIG = "The page is larger than 10 MB, so it wasn't imported.";
const PICTURE_TOO_BIG = "The picture is larger than 15 MB, so it wasn't downloaded.";
const NOT_A_FOOD = "That isn't a food Tiffin can use.";

const BROWSER_UA = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Safari/537.36';
const OFF_SEARCH_URL = 'https://search.openfoodfacts.org/search';
const OFF_FIELDS = 'code,product_name,brands,serving_size,serving_quantity,nutriments';
const OFF_MAX_BYTES = 2 * 1024 * 1024;
const MB = 1024 * 1024;

// shortcut: Open Food Facts' "stop" is remembered per isolate only; a Durable Object would make it global.
let offStoppedUntil = 0;

class Refused extends Error {}

/** A public http(s) address. A Worker can't reach a private network, so names are not resolved here. */
function webUrl(raw: string, base?: URL): URL {
  let url: URL;
  try {
    url = new URL(raw.trim(), base);
  } catch {
    throw new Refused(NOT_AN_ADDRESS);
  }
  if (url.protocol !== 'http:' && url.protocol !== 'https:') throw new Refused(ONLY_WEB);
  if (url.username || url.password) throw new Refused(USER_IN_LINK);
  const host = url.hostname.replace(/\.$/, '');
  // any bare IP address, any one-word or home-network name, and our own hosts (no loops)
  if (host.startsWith('[') || /^[\d.]+$/.test(host) || !host.includes('.') || /(^|\.)(localhost|local|internal|lan|home\.arpa|tiffin\.fyi)$/.test(host)) {
    throw new Refused(NOT_LOCAL);
  }
  return url;
}

async function readCapped(res: { body: ReadableStream | null }, max: number, tooBig: string): Promise<Uint8Array> {
  const chunks: Uint8Array[] = [];
  let total = 0;
  if (res.body) {
    for await (const chunk of res.body as unknown as AsyncIterable<Uint8Array>) {
      total += chunk.byteLength;
      if (total > max) throw new Refused(tooBig);
      chunks.push(chunk);
    }
  }
  const out = new Uint8Array(total);
  let at = 0;
  for (const c of chunks) {
    out.set(c, at);
    at += c.byteLength;
  }
  return out;
}

async function download(raw: string, page: boolean): Promise<Uint8Array> {
  let url = webUrl(raw);
  const signal = AbortSignal.timeout(50_000);
  const headers: Record<string, string> = { 'User-Agent': BROWSER_UA };
  if (page) {
    headers.Accept = 'text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8';
    headers['Accept-Language'] = 'en-US,en;q=0.9';
  }
  const host = () => url.hostname;
  try {
    for (let hop = 0; hop <= 5; hop++) {
      const res = await fetch(url, { headers, redirect: 'manual', signal });
      const next = res.headers.get('Location');
      if (res.status >= 300 && res.status < 400 && next) {
        await res.body?.cancel();
        url = webUrl(next, url);
        continue;
      }
      if (!res.ok) {
        await res.body?.cancel();
        throw new Refused(`${host()} answered with error ${res.status}.`);
      }
      return await readCapped(res, page ? 10 * MB : 15 * MB, page ? PAGE_TOO_BIG : PICTURE_TOO_BIG);
    }
  } catch (e) {
    if (e instanceof Refused) throw e;
    throw new Refused(signal.aborted ? TOO_SLOW : `Couldn't reach ${host()}.`);
  }
  throw new Refused(TOO_MANY_REDIRECTS);
}

/** An IPv6 visitor is their /64, since one home gets a whole /64. */
export function client(ip: string): string {
  if (!ip.includes(':') || ip.includes('.')) return ip;
  const [head, tail] = ip.toLowerCase().split('::');
  const front = head ? head.split(':') : [];
  const back = tail ? tail.split(':') : [];
  const gap = tail === undefined ? [] : Array<string>(Math.max(0, 8 - front.length - back.length)).fill('0');
  return [...front, ...gap, ...back].slice(0, 4).map((g) => parseInt(g, 16).toString(16)).join(':');
}

const text = (status: number, body: string, extra: Record<string, string> = {}) =>
  new Response(body, { status, headers: { 'Content-Type': 'text/plain; charset=utf-8', ...extra } });
const json = (body: unknown) => Response.json(body);
const limited = (secs: number) => json({ answer: 'limited', value: secs });

/** The contact email Open Food Facts asks for, by the same rule as `off::valid_email`: plain visible ASCII only. */
function contact(raw: string): string | null {
  const s = raw.trim();
  const [local, domain, more] = s.split('@');
  const plain = /^[!-~]{1,254}$/.test(s) && !/[()<>[\],;:\\"]/.test(s);
  return plain && more === undefined && local && domain?.includes('.') && !domain.split('.').includes('') ? s : null;
}

/** A name search, sent with the person's own email. Found products go back raw; the app's crate reads them. */
async function offSearch(params: URLSearchParams, key: string, env: Env): Promise<Response> {
  const q = (params.get('q') ?? '').trim();
  const letters = [...q].length;
  if (letters < 2 || letters > 200) return text(400, BAD_QUERY);
  const email = contact(params.get('email') ?? '');
  const stopped = Math.ceil((offStoppedUntil - Date.now()) / 1000);
  if (stopped > 0) return limited(stopped);
  if (!(await env.SEARCHES.limit({ key })).success) return limited(60);
  if (!email) return json({ answer: 'needs_email' });

  const url = new URL(OFF_SEARCH_URL);
  url.search = new URLSearchParams({ q, page_size: '20', langs: 'en', fields: OFF_FIELDS }).toString();
  const signal = AbortSignal.timeout(8_000);
  try {
    const res = await fetch(url, { headers: { 'User-Agent': `Tiffin/web (${email})` }, redirect: 'manual', signal });
    if (res.status !== 200) {
      await res.body?.cancel();
      if (res.status === 429 || res.status === 503) {
        const header = res.headers.get('Retry-After')?.trim() ?? '';
        const secs = /^\d+$/.test(header) ? Math.min(3600, Math.max(1, Number(header))) : 60;
        offStoppedUntil = Date.now() + secs * 1000;
        return limited(secs);
      }
      return json({ answer: res.status === 404 ? 'empty' : 'slow' });
    }
    const body = await readCapped(res, OFF_MAX_BYTES, '');
    const parsed = JSON.parse(new TextDecoder().decode(body)) as { hits?: unknown };
    return Array.isArray(parsed?.hits) ? json({ hits: parsed.hits }) : json({ answer: 'slow' });
  } catch (e) {
    return json({ answer: signal.aborted || e instanceof SyntaxError || e instanceof Refused ? 'slow' : 'offline' });
  }
}

/** What a sent food holds: the label's numbers for one serving, as `foods::suggest::payload` builds them. */
export type Food = { v: 1; code: string; name: string; serving: string; serving_g: number; calories: number; protein_g?: number; fat_g?: number; carbs_g?: number; fiber_g?: number; sugar_g?: number; sodium_mg?: number; app: string };
const NUTRIENTS = ['protein_g', 'fat_g', 'carbs_g', 'fiber_g', 'sugar_g', 'sodium_mg'] as const;

/** GS1 check digit (EAN-8, UPC-A, EAN-13), as `off::gtin_ok`. */
function gtinOk(code: string): boolean {
  if (!/^(\d{8}|\d{12}|\d{13})$/.test(code)) return false;
  const digits = [...code].map(Number);
  const check = digits.pop()!;
  const sum = digits.reverse().reduce((total, d, i) => total + (i % 2 === 0 ? d * 3 : d), 0);
  return (10 - (sum % 10)) % 10 === check;
}

/** Text of a length, trimmed, with no control characters; null when it isn't. */
function words(v: unknown, min: number, max: number): string | null {
  const s = typeof v === 'string' ? v.trim() : null;
  const n = s === null ? 0 : [...s].length;
  return s !== null && n >= min && n <= max && !/\p{Cc}/u.test(s) ? s : null;
}

const count = (v: unknown, max: number): number | null => (typeof v === 'number' && Number.isFinite(v) && v >= 0 && v <= max ? v : null);

/** The food in a body, rebuilt from the known fields only (anything else is dropped), or null when it isn't usable.
 * The app has checked all this already (`foods::suggest::payload`); the helper trusts no one. */
export function usable(raw: unknown): Food | null {
  if (typeof raw !== 'object' || raw === null || Array.isArray(raw)) return null;
  const o = raw as Record<string, unknown>;
  const code = typeof o.code === 'string' ? o.code.trim() : '';
  const name = words(o.name, 1, 120);
  const serving = words(o.serving ?? '', 0, 60);
  const app = words(o.app ?? '', 0, 20);
  const servingG = count(o.serving_g, 5000);
  const calories = count(o.calories, 50_000);
  if (o.v !== 1 || !gtinOk(code) || name === null || serving === null || app === null || !servingG || calories === null) return null;
  const food: Food = { v: 1, code: code.length === 12 ? `0${code}` : code, name, serving, serving_g: servingG, calories, app };
  for (const k of NUTRIENTS) {
    if (o[k] === undefined || o[k] === null) continue;
    const n = count(o[k], k === 'sodium_mg' ? 2_000_000 : 5000);
    if (n === null) return null;
    food[k] = n;
  }
  return food;
}

const SUGGEST_MAX_BYTES = 2048;
const KEPT_SECONDS = 365 * 24 * 60 * 60;

/** The first 8 bytes of a SHA-256, as hex: the same food sent twice is the same key, so it is kept once. */
async function fingerprint(s: string): Promise<string> {
  const digest = new Uint8Array(await crypto.subtle.digest('SHA-256', new TextEncoder().encode(s)));
  return [...digest.slice(0, 8)].map((b) => b.toString(16).padStart(2, '0')).join('');
}

/** A food a person chose to send: kept for the owner to look over, with the time and nothing about who sent it.
 * The apps send no Origin (they aren't a web page); a web page must be Tiffin's own. */
async function suggest(req: Request, env: Env, fromTiffin: boolean): Promise<Response> {
  if (req.method !== 'POST') return text(405, 'Only POST.');
  if (!fromTiffin && req.headers.has('Origin')) return text(403, NOT_TIFFIN);
  if (!(await env.SUGGESTS.limit({ key: client(req.headers.get('CF-Connecting-IP') ?? '') })).success) {
    return text(429, 'Too many foods sent from here. Try again in 60 seconds.', { 'Retry-After': '60' });
  }
  let food: Food | null = null;
  try {
    const body = await readCapped(req, SUGGEST_MAX_BYTES, NOT_A_FOOD);
    food = usable(JSON.parse(new TextDecoder('utf-8', { fatal: true, ignoreBOM: false }).decode(body)));
  } catch (e) {
    if (e instanceof Refused) return text(413, NOT_A_FOOD);
  }
  if (!food) return text(400, NOT_A_FOOD);
  try {
    await env.SUGGESTIONS.put(`s:${food.code}:${await fingerprint(JSON.stringify(food))}`, JSON.stringify({ at: new Date().toISOString(), food }), { expirationTtl: KEPT_SECONDS });
  } catch {
    return text(503, "Couldn't keep that just now. Try again later.");
  }
  return text(200, 'Received.');
}

async function route(req: Request, env: Env, fromTiffin: boolean): Promise<Response> {
  const { pathname, searchParams } = new URL(req.url);
  if (pathname === '/suggest') return suggest(req, env, fromTiffin);
  if (pathname !== '/page' && pathname !== '/photo' && pathname !== '/off') return text(404, 'Not found.');
  if (req.method !== 'GET') return text(405, 'Only GET.');
  // Browsers send Origin on the web app's fetch but never on a typed or clicked link.
  if (!fromTiffin) return text(403, NOT_TIFFIN);
  const key = client(req.headers.get('CF-Connecting-IP') ?? '');
  if (pathname === '/off') return offSearch(searchParams, key, env);

  const target = searchParams.get('url')?.trim();
  if (!target) return text(400, NO_ADDRESS);
  if (!(await env.FETCHES.limit({ key })).success) {
    return text(429, 'Too many downloads from here. Try again in 60 seconds.', { 'Retry-After': '60' });
  }
  const page = pathname === '/page';
  try {
    const body = await download(target, page);
    return new Response(body, { headers: { 'Content-Type': page ? 'text/plain; charset=utf-8' : 'application/octet-stream' } });
  } catch (e) {
    if (e instanceof Refused) return text(422, e.message);
    return text(500, "Tiffin's helper hit a problem with that page.");
  }
}

export default {
  async fetch(req: Request, env: Env): Promise<Response> {
    const origin = req.headers.get('Origin');
    const fromTiffin = origin === env.ORIGIN;
    const res = await route(req, env, fromTiffin);
    // Every answer: never run, framed, sniffed, cached or embedded, and readable only by the web app.
    res.headers.set('X-Content-Type-Options', 'nosniff');
    res.headers.set('Content-Security-Policy', "default-src 'none'; frame-ancestors 'none'; sandbox");
    res.headers.set('Cache-Control', 'no-store');
    res.headers.set('Referrer-Policy', 'no-referrer');
    res.headers.set('Cross-Origin-Resource-Policy', 'same-origin');
    res.headers.set('Strict-Transport-Security', 'max-age=31536000; includeSubDomains');
    res.headers.set('Vary', 'Origin');
    if (fromTiffin) res.headers.set('Access-Control-Allow-Origin', env.ORIGIN);
    return res;
  },
};
