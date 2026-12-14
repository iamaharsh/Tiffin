// Tiffin's sync service: a store of encrypted blobs, one Durable Object per account. Devices encrypt everything before
// upload (app/src/sync.rs), so this keeps no key, no item name and no content it can read. An account is named by a
// hash of its email address; the address itself is only passed on to send a sign-in code.
import { DurableObject } from 'cloudflare:workers';

export interface Env {
  ACCOUNTS: DurableObjectNamespace<Account>;
  MAIL_FROM: string;
  RESEND_API_KEY?: string;
  /** Local `wrangler dev` only (in .dev.vars): print sign-in codes to the console instead of emailing them. */
  DEV_LOG_CODES?: string;
}

const MAX_BLOB = 20 * 1024 * 1024;
const QUOTA = 900 * 1024 * 1024; // under the free plan's 1 GB per Durable Object
const CHUNK = 1024 * 1024; // a SQLite row holds at most 2 MB
const MAX_KEYS = 8 * 1024;
const HOUR = 3600_000;
const CODE_LIFE = 10 * 60_000;
const CODES_PER_HOUR = 5;
const TRIES_PER_CODE = 5;
const MAIL_PER_DAY = 90; // Resend's free plan sends 100 a day
const MAIL_COUNTER = 'mail-counter'; // never an account: those are 64 hex digits

const SIGNED_OUT = 'This device is signed out of sync. Sign in again.';
const BUSY = 'The sync service had a problem. Try again in a minute.';

type Fail = { error: string; status: number };
type Keys = { keys: string | null; rev: number };

export default {
  async fetch(req: Request, env: Env): Promise<Response> {
    if (req.method === 'OPTIONS') return cors(new Response(null, { status: 204 }));
    try {
      return cors(await route(req, env));
    } catch {
      return cors(json({ error: BUSY }, 500));
    }
  },
} satisfies ExportedHandler<Env>;

async function route(req: Request, env: Env): Promise<Response> {
  const path = new URL(req.url).pathname;
  const m = req.method;
  if (path === '/code' && m === 'POST') {
    const email = normEmail((await body(req)).email);
    if (!email) return json({ error: 'Enter a valid email address.' }, 400);
    if (!(await env.ACCOUNTS.getByName(MAIL_COUNTER).countMail())) {
      return json({ error: 'Too many people are signing in today. Try again tomorrow.' }, 503);
    }
    const r = await account(env, await accountName(email)).newCode();
    if ('error' in r) return json({ error: r.error }, r.status);
    return (await sendCode(env, email, r.code)) ? new Response(null, { status: 204 }) : json({ error: "Couldn't send the code just now. Try again in a minute." }, 502);
  }
  if (path === '/verify' && m === 'POST') {
    const b = await body(req);
    const email = normEmail(b.email);
    if (!email || typeof b.code !== 'string') return json({ error: 'Enter the code from the email.' }, 400);
    const name = await accountName(email);
    const r = await account(env, name).verify(b.code.trim(), typeof b.device === 'string' ? b.device.slice(0, 80) : '');
    if ('error' in r) return json({ error: r.error }, r.status);
    return json({ token: `${name}.${r.secret}`, keys: r.keys, keysRev: r.rev });
  }

  const auth = (req.headers.get('Authorization') ?? '').match(/^Bearer ([0-9a-f]{64})\.([A-Za-z0-9_-]{43})$/);
  if (!auth) return json({ error: SIGNED_OUT }, 401);
  const acct = account(env, auth[1]);
  const secret = auth[2];
  const blob = path.match(/^\/blobs\/([0-9a-f]{32})$/);

  if (path === '/keys' && m === 'GET') return answer(await acct.getKeys(secret), (k) => json({ keys: k.keys, keysRev: k.rev }));
  if (path === '/keys' && m === 'PUT') {
    const b = await body(req);
    if (typeof b.keys !== 'string' || b.keys.length > MAX_KEYS || !Number.isInteger(b.rev)) return json({ error: 'Those keys are not valid.' }, 400);
    return answer(await acct.setKeys(secret, b.keys, b.rev as number), (rev) => json({ keysRev: rev }));
  }
  if (path === '/blobs' && m === 'GET') return answer(await acct.list(secret), (items) => json({ items }));
  if (blob && m === 'GET') {
    return answer(await acct.get(secret, blob[1]), (b) => new Response(b.bytes, { headers: { 'Content-Type': 'application/octet-stream', 'Tiffin-Rev': String(b.rev) } }));
  }
  const raw = new URL(req.url).searchParams.get('rev') ?? '';
  const rev = /^\d{1,15}$/.test(raw) ? Number(raw) : null;
  if (blob && (m === 'PUT' || m === 'DELETE') && rev === null) return json({ error: 'Say which version this replaces.' }, 400);
  if (blob && m === 'DELETE') return answer(await acct.remove(secret, blob[1], rev!), () => new Response(null, { status: 204 }));
  if (blob && m === 'PUT') {
    if (Number(req.headers.get('Content-Length') ?? 0) > MAX_BLOB) return json({ error: 'That item is too big to sync.' }, 413);
    const bytes = await req.arrayBuffer();
    if (bytes.byteLength > MAX_BLOB) return json({ error: 'That item is too big to sync.' }, 413);
    return answer(await acct.put(secret, blob[1], rev!, bytes), (r) => json({ rev: r }));
  }
  if (path === '/signout' && m === 'POST') return answer(await acct.signOut(secret), () => new Response(null, { status: 204 }));
  if (path === '/account' && m === 'DELETE') return answer(await acct.deleteAccount(secret), () => new Response(null, { status: 204 }));
  return json({ error: 'Not found.' }, 404);
}

export class Account extends DurableObject<Env> {
  private sql: SqlStorage;

  constructor(ctx: DurableObjectState, env: Env) {
    super(ctx, env);
    this.sql = ctx.storage.sql;
    this.init();
  }

  private init() {
    this.sql.exec(`CREATE TABLE IF NOT EXISTS meta (k TEXT PRIMARY KEY, v);
      CREATE TABLE IF NOT EXISTS sessions (hash TEXT PRIMARY KEY, device TEXT NOT NULL, created INTEGER NOT NULL);
      CREATE TABLE IF NOT EXISTS blobs (id TEXT PRIMARY KEY, rev INTEGER NOT NULL, size INTEGER NOT NULL);
      CREATE TABLE IF NOT EXISTS chunks (id TEXT NOT NULL, n INTEGER NOT NULL, data BLOB NOT NULL, PRIMARY KEY (id, n));`);
  }

  // Hashes are worked out before any storage is read, so each check-then-write below runs without a gap.

  async newCode(): Promise<{ code: string } | Fail> {
    const code = sixDigits();
    const hash = await sha256(code);
    const now = Date.now();
    const sent = (JSON.parse(String(this.meta('code_sent') ?? '[]')) as number[]).filter((t) => now - t < HOUR);
    if (sent.length >= CODES_PER_HOUR) return { error: 'Too many codes were sent to this address. Wait an hour, then try again.', status: 429 };
    this.setMeta('code_sent', JSON.stringify([...sent, now]));
    this.setMeta('code_hash', hash);
    this.setMeta('code_until', now + CODE_LIFE);
    this.setMeta('code_tries', 0);
    return { code };
  }

  async verify(code: string, device: string): Promise<({ secret: string } & Keys) | Fail> {
    const hash = await sha256(code);
    const secret = randomToken();
    const sessionHash = await sha256(secret);
    const until = this.meta('code_until') as number | null;
    const tries = (this.meta('code_tries') as number | null) ?? 0;
    if (until === null || Date.now() > until || tries >= TRIES_PER_CODE) {
      this.clearCode();
      return { error: 'That code has expired. Ask for a new one.', status: 401 };
    }
    if (hash !== this.meta('code_hash')) {
      this.setMeta('code_tries', tries + 1);
      return { error: "That code isn't right. Check the email and try again.", status: 401 };
    }
    this.clearCode();
    this.sql.exec('INSERT INTO sessions (hash, device, created) VALUES (?, ?, ?)', sessionHash, device, Date.now());
    return { secret, ...this.keys() };
  }

  async getKeys(secret: string): Promise<Keys | Fail> {
    return (await this.signedIn(secret)) ? this.keys() : signedOut();
  }

  /** Replace the wrapped keys, only if `rev` is the version this device last saw (0 = none yet). */
  async setKeys(secret: string, keys: string, rev: number): Promise<number | Fail> {
    if (!(await this.signedIn(secret))) return signedOut();
    const now = this.keys().rev;
    if (rev !== now) return { error: 'Another device changed the sync keys first.', status: 409 };
    this.setMeta('keys', keys);
    this.setMeta('keys_rev', now + 1);
    return now + 1;
  }

  async list(secret: string): Promise<{ id: string; rev: number; size: number }[] | Fail> {
    if (!(await this.signedIn(secret))) return signedOut();
    return this.sql.exec<{ id: string; rev: number; size: number }>('SELECT id, rev, size FROM blobs ORDER BY id').toArray();
  }

  async get(secret: string, id: string): Promise<{ rev: number; bytes: Uint8Array } | Fail> {
    if (!(await this.signedIn(secret))) return signedOut();
    const row = this.sql.exec<{ rev: number; size: number }>('SELECT rev, size FROM blobs WHERE id = ?', id).toArray()[0];
    if (!row) return { error: 'Not found.', status: 404 };
    const bytes = new Uint8Array(row.size);
    let at = 0;
    for (const c of this.sql.exec<{ data: ArrayBuffer }>('SELECT data FROM chunks WHERE id = ? ORDER BY n', id)) {
      bytes.set(new Uint8Array(c.data), at);
      at += c.data.byteLength;
    }
    return { rev: row.rev, bytes };
  }

  /** Store a blob, only if `rev` is the version the device's copy was based on (0 = new). Answers the new version. */
  async put(secret: string, id: string, rev: number, bytes: ArrayBuffer): Promise<number | Fail> {
    if (!(await this.signedIn(secret))) return signedOut();
    const now = this.sql.exec<{ rev: number }>('SELECT rev FROM blobs WHERE id = ?', id).toArray()[0]?.rev ?? 0;
    if (rev !== now) return { error: 'Another device changed this item first.', status: 409 };
    const used = this.sql.exec<{ n: number | null }>('SELECT SUM(size) AS n FROM blobs WHERE id != ?', id).one().n ?? 0;
    if (used + bytes.byteLength > QUOTA) return { error: 'Your synced copy is full.', status: 413 };
    this.ctx.storage.transactionSync(() => {
      this.sql.exec('DELETE FROM chunks WHERE id = ?', id);
      for (let i = 0, n = 0; i < bytes.byteLength || n === 0; i += CHUNK, n++) {
        this.sql.exec('INSERT INTO chunks (id, n, data) VALUES (?, ?, ?)', id, n, bytes.slice(i, i + CHUNK));
      }
      this.sql.exec('INSERT INTO blobs (id, rev, size) VALUES (?, ?, ?) ON CONFLICT (id) DO UPDATE SET rev = excluded.rev, size = excluded.size', id, now + 1, bytes.byteLength);
    });
    return now + 1;
  }

  /** Delete a blob, only if `rev` is still its version (a health wipe takes the old diary off the server this way). */
  async remove(secret: string, id: string, rev: number): Promise<true | Fail> {
    if (!(await this.signedIn(secret))) return signedOut();
    const now = this.sql.exec<{ rev: number }>('SELECT rev FROM blobs WHERE id = ?', id).toArray()[0]?.rev ?? 0;
    if (rev !== now || now === 0) return { error: 'Another device changed this item first.', status: 409 };
    this.ctx.storage.transactionSync(() => {
      this.sql.exec('DELETE FROM chunks WHERE id = ?', id);
      this.sql.exec('DELETE FROM blobs WHERE id = ?', id);
    });
    return true;
  }

  async signOut(secret: string): Promise<true | Fail> {
    if (!(await this.signedIn(secret))) return signedOut();
    this.sql.exec('DELETE FROM sessions WHERE hash = ?', await sha256(secret));
    return true;
  }

  /** Everything this account holds: blobs, keys and every device's session. */
  async deleteAccount(secret: string): Promise<true | Fail> {
    if (!(await this.signedIn(secret))) return signedOut();
    await this.ctx.storage.deleteAll();
    this.init();
    return true;
  }

  /** Count one sign-in email against today's limit (only on the mail counter object). */
  async countMail(): Promise<boolean> {
    const day = Math.floor(Date.now() / 86400_000);
    const n = this.meta('mail_day') === day ? ((this.meta('mail_count') as number) ?? 0) : 0;
    if (n >= MAIL_PER_DAY) return false;
    this.setMeta('mail_day', day);
    this.setMeta('mail_count', n + 1);
    return true;
  }

  private async signedIn(secret: string): Promise<boolean> {
    const hash = await sha256(secret);
    return this.sql.exec('SELECT 1 FROM sessions WHERE hash = ?', hash).toArray().length > 0;
  }

  private keys(): Keys {
    return { keys: (this.meta('keys') as string | null) ?? null, rev: (this.meta('keys_rev') as number | null) ?? 0 };
  }

  private clearCode() {
    this.sql.exec("DELETE FROM meta WHERE k IN ('code_hash', 'code_until', 'code_tries')");
  }

  private meta(k: string): SqlStorageValue {
    return this.sql.exec<{ v: SqlStorageValue }>('SELECT v FROM meta WHERE k = ?', k).toArray()[0]?.v ?? null;
  }

  private setMeta(k: string, v: string | number) {
    this.sql.exec('INSERT INTO meta (k, v) VALUES (?, ?) ON CONFLICT (k) DO UPDATE SET v = excluded.v', k, v);
  }
}

function signedOut(): Fail {
  return { error: SIGNED_OUT, status: 401 };
}

function account(env: Env, name: string) {
  return env.ACCOUNTS.getByName(name);
}

/** A Durable Object's answer → its error as a response, or `ok` of the value. */
function answer<T>(r: T, ok: (v: Exclude<T, { error: string }>) => Response): Response {
  if (r !== null && typeof r === 'object' && 'error' in r && 'status' in r) return json({ error: (r as Fail).error }, (r as Fail).status);
  return ok(r as Exclude<T, { error: string }>);
}

async function sendCode(env: Env, email: string, code: string): Promise<boolean> {
  if (!env.RESEND_API_KEY) {
    if (env.DEV_LOG_CODES !== '1') return false;
    console.log(`sign-in code for ${email}: ${code}`);
    return true;
  }
  const text = `Your Tiffin sign-in code is ${code}\n\nIt works for 10 minutes. If you didn't ask for it, you can ignore this email.`;
  const r = await fetch('https://api.resend.com/emails', {
    method: 'POST',
    headers: { Authorization: `Bearer ${env.RESEND_API_KEY}`, 'Content-Type': 'application/json' },
    body: JSON.stringify({ from: env.MAIL_FROM, to: [email], subject: `Your Tiffin code: ${code}`, text }),
  });
  return r.ok;
}

function normEmail(v: unknown): string | null {
  if (typeof v !== 'string') return null;
  const e = v.trim().toLowerCase();
  return e.length <= 254 && /^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(e) ? e : null;
}

async function accountName(email: string): Promise<string> {
  return sha256(`tiffin account:${email}`);
}

async function body(req: Request): Promise<Record<string, unknown>> {
  try {
    const b = await req.json();
    return b !== null && typeof b === 'object' ? (b as Record<string, unknown>) : {};
  } catch {
    return {}; // not JSON: every field reads as missing
  }
}

async function sha256(s: string): Promise<string> {
  const d = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(s));
  return [...new Uint8Array(d)].map((b) => b.toString(16).padStart(2, '0')).join('');
}

function sixDigits(): string {
  const x = new Uint32Array(1);
  do crypto.getRandomValues(x);
  while (x[0] >= 4_294_000_000); // a whole number of millions, so every code is equally likely
  return String(x[0] % 1_000_000).padStart(6, '0');
}

function randomToken(): string {
  const b = crypto.getRandomValues(new Uint8Array(32));
  return btoa(String.fromCharCode(...b)).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}

function json(v: unknown, status = 200): Response {
  return new Response(JSON.stringify(v), { status, headers: { 'Content-Type': 'application/json' } });
}

// Sign-in is by bearer token, never a cookie, so any origin may call (the desktop, phone and web builds differ).
function cors(r: Response): Response {
  const h = new Headers(r.headers);
  h.set('Access-Control-Allow-Origin', '*');
  h.set('Access-Control-Allow-Methods', 'GET, PUT, POST, DELETE, OPTIONS');
  h.set('Access-Control-Allow-Headers', 'Authorization, Content-Type');
  h.set('Access-Control-Expose-Headers', 'Tiffin-Rev');
  h.set('Access-Control-Max-Age', '86400');
  h.set('Cache-Control', 'no-store');
  return new Response(r.body, { status: r.status, headers: h });
}
