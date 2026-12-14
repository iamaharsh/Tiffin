import { env, runInDurableObject } from 'cloudflare:test';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import worker, { type Env } from '../src/index';

const E = env as unknown as Env;
let mail: { to: string; code: string }[] = [];
let mailStatus = 200;

beforeEach(() => {
  mail = [];
  mailStatus = 200;
  // the Worker runs in this isolate, so its call to Resend lands here
  vi.spyOn(globalThis, 'fetch').mockImplementation(async (_url, init) => {
    const b = JSON.parse(String(init?.body));
    mail.push({ to: b.to[0], code: b.subject.match(/\d{6}/)[0] });
    return new Response('{}', { status: mailStatus });
  });
});
afterEach(() => vi.restoreAllMocks());

function call(method: string, path: string, o: { json?: unknown; body?: BodyInit; token?: string } = {}) {
  const headers: Record<string, string> = {};
  if (o.token) headers.Authorization = `Bearer ${o.token}`;
  let body = o.body;
  if (o.json !== undefined) {
    body = JSON.stringify(o.json);
    headers['Content-Type'] = 'application/json';
  }
  return worker.fetch(new Request(`https://sync.test${path}`, { method, headers, body }), E);
}

async function signIn(email: string, device = 'Kitchen PC') {
  expect((await call('POST', '/code', { json: { email } })).status).toBe(204);
  const r = await call('POST', '/verify', { json: { email, code: mail.at(-1)!.code, device } });
  expect(r.status).toBe(200);
  return (await r.json()) as { token: string; keys: string | null; keysRev: number };
}

async function stubFor(email: string) {
  const d = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(`tiffin account:${email}`));
  return E.ACCOUNTS.getByName([...new Uint8Array(d)].map((b) => b.toString(16).padStart(2, '0')).join(''));
}

const ID = 'a'.repeat(32);

describe('sign-in', () => {
  it('signs in with an emailed code and hands the keys to a second device', async () => {
    const a = await signIn('  Cook@Example.com ');
    expect(mail[0].to).toBe('cook@example.com');
    expect(a.keys).toBeNull();
    expect(a.keysRev).toBe(0);
    expect(a.token).toMatch(/^[0-9a-f]{64}\.[A-Za-z0-9_-]{43}$/);
    expect(await (await call('PUT', '/keys', { token: a.token, json: { keys: 'wrapped', rev: 0 } })).json()).toEqual({ keysRev: 1 });

    const b = await signIn('cook@example.com', 'Phone');
    expect(b.keys).toBe('wrapped');
    expect(b.keysRev).toBe(1);
    expect(b.token).not.toBe(a.token);
    expect((await call('PUT', '/keys', { token: b.token, json: { keys: 'other', rev: 0 } })).status).toBe(409);
    expect(await (await call('GET', '/keys', { token: a.token })).json()).toEqual({ keys: 'wrapped', keysRev: 1 });
  });

  it('a wrong code counts, and five wrong tries use the code up', async () => {
    const email = 'tries@example.com';
    await call('POST', '/code', { json: { email } });
    const code = mail[0].code;
    const wrong = code === '123456' ? '654321' : '123456';
    for (let i = 0; i < 5; i++) {
      const r = await call('POST', '/verify', { json: { email, code: wrong } });
      expect(r.status).toBe(401);
      expect(((await r.json()) as { error: string }).error).toMatch(/isn't right/);
    }
    const r = await call('POST', '/verify', { json: { email, code } });
    expect(((await r.json()) as { error: string }).error).toMatch(/expired/);
  });

  it('an expired code is refused, and a used one works only once', async () => {
    const email = 'late@example.com';
    await call('POST', '/code', { json: { email } });
    await runInDurableObject(await stubFor(email), (_o, state) => {
      state.storage.sql.exec("UPDATE meta SET v = 0 WHERE k = 'code_until'");
    });
    expect(((await (await call('POST', '/verify', { json: { email, code: mail[0].code } })).json()) as { error: string }).error).toMatch(/expired/);

    await call('POST', '/code', { json: { email } });
    expect((await call('POST', '/verify', { json: { email, code: mail[1].code } })).status).toBe(200);
    expect((await call('POST', '/verify', { json: { email, code: mail[1].code } })).status).toBe(401);
  });

  it('sends at most five codes an hour to one address', async () => {
    for (let i = 0; i < 5; i++) expect((await call('POST', '/code', { json: { email: 'busy@example.com' } })).status).toBe(204);
    const r = await call('POST', '/code', { json: { email: 'busy@example.com' } });
    expect(r.status).toBe(429);
    expect((await call('POST', '/code', { json: { email: 'other@example.com' } })).status).toBe(204);
  });

  it('stops at the daily mail limit and when the mail service fails', async () => {
    const counter = E.ACCOUNTS.getByName('mail-counter');
    const day = Math.floor(Date.now() / 86400_000);
    await runInDurableObject(counter, (_o, state) => {
      state.storage.sql.exec("INSERT INTO meta (k, v) VALUES ('mail_day', ?), ('mail_count', 90) ON CONFLICT (k) DO UPDATE SET v = excluded.v", day);
    });
    expect((await call('POST', '/code', { json: { email: 'cap@example.com' } })).status).toBe(503);
    await runInDurableObject(counter, (_o, state) => {
      state.storage.sql.exec("UPDATE meta SET v = 0 WHERE k = 'mail_count'");
    });
    mailStatus = 500;
    expect((await call('POST', '/code', { json: { email: 'cap@example.com' } })).status).toBe(502);
  });

  it('refuses a bad email address', async () => {
    for (const email of ['', 'no-at-sign', 'a@b', 'two words@example.com', 42, `${'x'.repeat(250)}@example.com`]) {
      expect((await call('POST', '/code', { json: { email } })).status).toBe(400);
    }
    expect((await call('POST', '/code', { body: 'not json' })).status).toBe(400);
    expect(mail).toHaveLength(0);
  });
});

describe('blobs', () => {
  it('are versioned, and an upload based on an old version is refused', async () => {
    const { token } = await signIn('blobs@example.com');
    expect(await (await call('PUT', `/blobs/${ID}?rev=0`, { token, body: new Uint8Array([1, 2, 3]) })).json()).toEqual({ rev: 1 });
    const stale = await call('PUT', `/blobs/${ID}?rev=0`, { token, body: new Uint8Array([9]) });
    expect(stale.status).toBe(409);
    expect(await (await call('PUT', `/blobs/${ID}?rev=1`, { token, body: new Uint8Array([4, 5]) })).json()).toEqual({ rev: 2 });
    const got = await call('GET', `/blobs/${ID}`, { token });
    expect(got.headers.get('Tiffin-Rev')).toBe('2');
    expect([...new Uint8Array(await got.arrayBuffer())]).toEqual([4, 5]);
    expect(await (await call('GET', '/blobs', { token })).json()).toEqual({ items: [{ id: ID, rev: 2, size: 2 }] });
    expect((await call('GET', `/blobs/${'b'.repeat(32)}`, { token })).status).toBe(404);
  });

  it('come back whole when bigger than one stored chunk, and empty ones too', async () => {
    const { token } = await signIn('big@example.com');
    const big = new Uint8Array(2_500_000).map((_, i) => (i * 7) % 251);
    expect((await call('PUT', `/blobs/${ID}?rev=0`, { token, body: big })).status).toBe(200);
    const back = new Uint8Array(await (await call('GET', `/blobs/${ID}`, { token })).arrayBuffer());
    expect(back.length).toBe(big.length);
    expect(back.every((b, i) => b === big[i])).toBe(true);
    // a smaller replacement leaves none of the old chunks behind
    expect((await call('PUT', `/blobs/${ID}?rev=1`, { token, body: new Uint8Array([7]) })).status).toBe(200);
    expect([...new Uint8Array(await (await call('GET', `/blobs/${ID}`, { token })).arrayBuffer())]).toEqual([7]);
    const empty = 'c'.repeat(32);
    expect((await call('PUT', `/blobs/${empty}?rev=0`, { token, body: new Uint8Array() })).status).toBe(200);
    expect((await (await call('GET', `/blobs/${empty}`, { token })).arrayBuffer()).byteLength).toBe(0);
  });

  it('are deleted only at the version the device saw', async () => {
    const { token } = await signIn('delete@example.com');
    await call('PUT', `/blobs/${ID}?rev=0`, { token, body: new Uint8Array([1]) });
    await call('PUT', `/blobs/${ID}?rev=1`, { token, body: new Uint8Array([2]) });
    expect((await call('DELETE', `/blobs/${ID}?rev=1`, { token })).status).toBe(409);
    expect((await call('DELETE', `/blobs/${ID}`, { token })).status).toBe(400);
    expect((await call('DELETE', `/blobs/${ID}?rev=2`, { token })).status).toBe(204);
    expect((await call('GET', `/blobs/${ID}`, { token })).status).toBe(404);
    expect((await call('DELETE', `/blobs/${ID}?rev=0`, { token })).status).toBe(409);
    expect(await (await call('PUT', `/blobs/${ID}?rev=0`, { token, body: new Uint8Array([3]) })).json()).toEqual({ rev: 1 });
  });

  it('refuses one too big, a missing version and a bad id', async () => {
    const { token } = await signIn('limits@example.com');
    expect((await call('PUT', `/blobs/${ID}?rev=0`, { token, body: new Uint8Array(20 * 1024 * 1024 + 1) })).status).toBe(413);
    for (const q of ['', '?rev=', '?rev=-1', '?rev=1.5', '?rev=x']) {
      expect((await call('PUT', `/blobs/${ID}${q}`, { token, body: new Uint8Array([1]) })).status).toBe(400);
    }
    expect((await call('PUT', '/blobs/NOT-AN-ID?rev=0', { token, body: new Uint8Array([1]) })).status).toBe(404);
    expect(await (await call('GET', '/blobs', { token })).json()).toEqual({ items: [] });
  });
});

describe('sessions', () => {
  it('need a token that belongs to the account', async () => {
    const a = await signIn('mine@example.com');
    const b = await signIn('theirs@example.com');
    expect((await call('GET', '/blobs')).status).toBe(401);
    expect((await call('GET', '/blobs', { token: 'junk' })).status).toBe(401);
    const [aName] = a.token.split('.');
    const [, bSecret] = b.token.split('.');
    expect((await call('GET', '/blobs', { token: `${aName}.${bSecret}` })).status).toBe(401);
    expect((await call('GET', '/blobs', { token: `${'0'.repeat(64)}.${bSecret}` })).status).toBe(401);
  });

  it('signing out ends only this device', async () => {
    const a = await signIn('two@example.com');
    const b = await signIn('two@example.com', 'Phone');
    expect((await call('POST', '/signout', { token: a.token })).status).toBe(204);
    expect((await call('GET', '/blobs', { token: a.token })).status).toBe(401);
    expect((await call('GET', '/blobs', { token: b.token })).status).toBe(200);
  });

  it('deleting the account removes the keys, the blobs and every session', async () => {
    const a = await signIn('gone@example.com');
    const b = await signIn('gone@example.com', 'Phone');
    await call('PUT', '/keys', { token: a.token, json: { keys: 'wrapped', rev: 0 } });
    await call('PUT', `/blobs/${ID}?rev=0`, { token: a.token, body: new Uint8Array([1]) });
    expect((await call('DELETE', '/account', { token: a.token })).status).toBe(204);
    expect((await call('GET', '/blobs', { token: a.token })).status).toBe(401);
    expect((await call('GET', '/blobs', { token: b.token })).status).toBe(401);
    const again = await signIn('gone@example.com');
    expect(again.keys).toBeNull();
    expect(await (await call('GET', '/blobs', { token: again.token })).json()).toEqual({ items: [] });
  });
});

it('answers a browser preflight, and errors carry the same headers', async () => {
  const pre = await call('OPTIONS', '/blobs');
  expect(pre.status).toBe(204);
  expect(pre.headers.get('Access-Control-Allow-Origin')).toBe('*');
  expect(pre.headers.get('Access-Control-Allow-Headers')).toContain('Authorization');
  const err = await call('GET', '/nowhere');
  expect(err.headers.get('Access-Control-Allow-Origin')).toBe('*');
  expect(err.headers.get('Cache-Control')).toBe('no-store');
});
