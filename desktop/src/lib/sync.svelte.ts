// Sync with a Tiffin account (sync-server/), for the desktop, the phone and the web alike. This only carries encrypted
// bytes between the sync service and Rust, which holds the key, decrypts, merges and decides what to send
// (desktop/commands/src/sync.rs over recipe_box::sync). The loop is the one the Rust tests run against a fake server.
import * as api from './api';
import { tx } from './i18n.svelte';

const SERVICE = String(import.meta.env.VITE_SYNC_URL || 'https://sync.tiffin.fyi').replace(/\/+$/, '');

/** What Settings › Sync shows: the account (null when signed out), whether a sync is running, and the last problem. */
export const cloud = $state({ account: null as api.SyncAccount | null, busy: false, problem: '' });

export async function loadAccount() {
  try {
    cloud.account = await api.syncStatus();
  } catch (e) {
    cloud.account = null; // a damaged sync.json: signing in again replaces it
    cloud.problem = String(e);
  }
}

/** Ask for a sign-in code by email. */
export async function sendCode(email: string) {
  await call('/code', json({ email }));
}

/** The emailed code → a session, and the account's keys (null for a new account). */
export async function verify(email: string, code: string): Promise<{ token: string; keys: string | null }> {
  return (await call('/verify', json({ email, code }))).json(); // no device name: the service would only store it
}

/** A new account: make its keys, store them, sign this device in. Answers the recovery key to show, or (when another
 * device made the keys first) those keys, for the person to unlock with that device's recovery key. */
export async function createAccount(email: string, token: string): Promise<{ recovery: string } | { keys: string }> {
  const k = await api.syncNewKeys();
  const r = await call('/keys', { ...json({ keys: k.keys, rev: 0 }), method: 'PUT' }, token, [409]);
  if (r.status === 409) return { keys: (await (await call('/keys', {}, token)).json()).keys };
  await api.syncJoin(email, token, k.keys, k.recovery);
  await loadAccount();
  return { recovery: k.recovery };
}

/** An existing account: unlock its keys with the recovery key the person typed. */
export async function join(email: string, token: string, keys: string, recovery: string) {
  await api.syncJoin(email, token, keys, recovery);
  await loadAccount();
}

/** End a session that never got as far as this device signing in (the person gave up at the recovery key). */
export const dropSession = (token: string) => call('/signout', { method: 'POST' }, token).then(() => {}, () => {});

export async function signOut() {
  const token = cloud.account?.token;
  if (token) await dropSession(token); // offline: the server keeps the session, but this device forgets it either way
  await api.syncForget();
  cloud.account = null;
  cloud.problem = '';
}

/** Delete everything the account keeps on the sync service and sign every device out. Data on the devices stays.
 * `token` is a session from the emailed code alone, for someone who lost the recovery key. */
export async function deleteAccount(token = cloud.account?.token) {
  await call('/account', { method: 'DELETE' }, token);
  await api.syncForget();
  cloud.account = null;
  cloud.problem = '';
}

let running: Promise<boolean> | null = null;

/** Sync now (or join the sync already running). Answers whether anything came in, so the screens can reload. */
export function syncAccount(): Promise<boolean> {
  running ??= run().finally(() => (running = null));
  return running;
}

async function run(): Promise<boolean> {
  const token = cloud.account?.token;
  if (!token) return false;
  cloud.busy = true;
  let changed = false;
  let skipped = '';
  try {
    // rounds of list, download and merge, then upload, until a round has nothing to send
    for (let round = 0; round < 5; round++) {
      const { items } = (await (await call('/blobs', {}, token)).json()) as { items: api.SyncRev[] };
      const list = items.map(({ id, rev }) => ({ id, rev }));
      for (const id of await api.syncWanted(list)) {
        const r = await call(`/blobs/${id}`, {}, token, [404]);
        if (r.status === 404) continue; // deleted since the list: the next round sees that
        const why = await api.syncTake(id, Number(r.headers.get('Tiffin-Rev')), toBase64(new Uint8Array(await r.arrayBuffer())));
        changed = true;
        if (why) skipped = why;
      }
      const plan = await api.syncPlan(list);
      if (!plan.uploads.length && !plan.deletions.length) break;
      for (const d of plan.deletions) {
        if ((await call(`/blobs/${d.id}?rev=${d.rev}`, { method: 'DELETE' }, token, [409])).ok) await api.syncDeleted(d.id);
      }
      for (const u of plan.uploads) {
        const s = await api.syncSeal(u.id);
        const r = await call(`/blobs/${u.id}?rev=${u.rev}`, { method: 'PUT', body: fromBase64(s.bytes) }, token, [409]);
        // 409: another device sent this item first; the next round merges theirs and sends again
        if (r.ok) await api.syncSent(u.id, (await r.json()).rev, s.seen);
      }
    }
    cloud.problem = skipped;
    return changed;
  } catch (e) {
    cloud.problem = String(e);
    throw e;
  } finally {
    cloud.busy = false;
    if (cloud.account) await loadAccount(); // the new "last synced"
  }
}

/** A call to the sync service: the response when it is ok or its status is in `allow`, else its message thrown. */
async function call(path: string, init: RequestInit, token?: string, allow: number[] = []): Promise<Response> {
  const headers = new Headers(init.headers);
  if (token) headers.set('Authorization', `Bearer ${token}`);
  let r: Response;
  try {
    r = await fetch(SERVICE + path, { ...init, headers, signal: AbortSignal.timeout(120_000) });
  } catch {
    throw tx('Couldn’t reach the sync service. Check the internet connection and try again.');
  }
  if (r.ok || allow.includes(r.status)) return r;
  const msg = await r.json().then((b: { error?: string }) => b.error ?? '', () => '');
  if (r.status === 401 && token && cloud.account?.token === token) {
    // the session is gone (signed out elsewhere, or the account was deleted): this device signs out; its data stays
    await api.syncForget().catch(() => {});
    cloud.account = null;
  }
  throw msg || `The sync service had a problem (${r.status}). Try again in a minute.`;
}

const json = (body: unknown): RequestInit => ({ method: 'POST', body: JSON.stringify(body), headers: { 'Content-Type': 'application/json' } });

// in slices: String.fromCharCode(...bytes) over a whole photo overflows the call stack
function toBase64(b: Uint8Array): string {
  let s = '';
  for (let i = 0; i < b.length; i += 0x8000) s += String.fromCharCode(...b.subarray(i, i + 0x8000));
  return btoa(s);
}

function fromBase64(s: string): Uint8Array<ArrayBuffer> {
  const bin = atob(s);
  const b = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) b[i] = bin.charCodeAt(i);
  return b;
}
