import { afterEach, describe, expect, it, vi } from 'vitest';
import worker, { client, type Env } from '../src/index';

const ORIGIN = 'https://tiffin.fyi';
/** A KV namespace in memory: what was kept, and for how long. */
const memory = () => {
  const rows = new Map<string, string>();
  const ttls: (number | undefined)[] = [];
  return { rows, ttls, put: async (key: string, value: string, options?: { expirationTtl?: number }) => void (rows.set(key, value), ttls.push(options?.expirationTtl)) };
};
const env = (ok = true, keep: Env['SUGGESTIONS'] = memory()): Env => ({
  ORIGIN,
  FETCHES: { limit: async () => ({ success: ok }) },
  SEARCHES: { limit: async () => ({ success: ok }) },
  SUGGESTS: { limit: async () => ({ success: ok }) },
  SUGGESTIONS: keep,
});
const ask = async (path: string, e = env(), origin: string | null = ORIGIN, method = 'GET') => {
  const res = await worker.fetch(new Request(`https://helper.tiffin.fyi${path}`, { method, headers: origin ? { Origin: origin } : {} }), e);
  return { res, text: await res.text() };
};
const page = (url: string) => `/page?url=${encodeURIComponent(url)}`;
/** Stand in for the internet; records what was asked for. */
const internet = (...answers: Response[]) => {
  const spy = vi.fn(async (..._: unknown[]) => answers.shift()!);
  vi.stubGlobal('fetch', spy);
  return spy;
};
afterEach(() => vi.unstubAllGlobals());

describe('helper', () => {
  it('answers only the web app', async () => {
    const net = internet();
    for (const origin of [null, 'null', 'https://evil.example', 'https://tiffin.fyi.evil.example']) {
      const { res } = await ask(page('https://example.com/'), env(), origin);
      expect(res.status).toBe(403);
      expect(res.headers.get('Access-Control-Allow-Origin')).toBeNull();
      expect(res.headers.get('X-Content-Type-Options')).toBe('nosniff');
    }
    expect((await ask('/nope')).res.status).toBe(404);
    expect((await ask(page('https://example.com/'), env(), ORIGIN, 'POST')).res.status).toBe(405);
    expect(net).not.toHaveBeenCalled();
  });

  it('refuses links that are not public web pages', async () => {
    const net = internet();
    const bad = ['ftp://example.com/x', 'file:///etc/passwd', 'http://localhost/', 'http://127.0.0.1/', 'http://2130706433/', 'http://[::1]/',
      'http://169.254.169.254/x', 'http://router/', 'http://nas.local/', 'https://a:b@example.com/', 'https://sync.tiffin.fyi/', 'https://helper.tiffin.fyi./page', 'nonsense'];
    for (const url of bad) expect((await ask(page(url))).res.status, url).toBe(422);
    expect((await ask('/page')).res.status).toBe(400);
    expect(net).not.toHaveBeenCalled();
  });

  it('passes a page through and checks every redirect', async () => {
    const net = internet(new Response(null, { status: 302, headers: { Location: '/two' } }), new Response('<html>ok'));
    const { res, text } = await ask(page('https://example.com/one'));
    expect([res.status, text]).toEqual([200, '<html>ok']);
    expect(res.headers.get('Access-Control-Allow-Origin')).toBe(ORIGIN);
    expect(String(net.mock.calls[1][0])).toBe('https://example.com/two');

    internet(new Response(null, { status: 301, headers: { Location: 'http://192.168.1.1/' } }));
    expect((await ask(page('https://example.com/'))).res.status).toBe(422);
    internet(...Array.from({ length: 6 }, () => new Response(null, { status: 302, headers: { Location: '/again' } })));
    expect((await ask(page('https://example.com/'))).text).toContain('redirected more than 5 times');
    internet(new Response('x'.repeat(10 * 1024 * 1024 + 1)));
    expect((await ask(page('https://example.com/'))).text).toContain('larger than 10 MB');
  });

  it('limits each visitor', async () => {
    const net = internet();
    const { res } = await ask(page('https://example.com/'), env(false));
    expect([res.status, res.headers.get('Retry-After')]).toEqual([429, '60']);
    expect(JSON.parse((await ask('/off?q=oats&email=a@b.co', env(false))).text)).toEqual({ answer: 'limited', value: 60 });
    expect(net).not.toHaveBeenCalled();
    expect(client('2001:db8:1:2:aaaa::1')).toBe(client('2001:db8:1:2::9'));
    expect(client('203.0.113.9')).toBe('203.0.113.9');
  });

  it('searches with a real contact email only, and stops when told', async () => {
    const net = internet(new Response('{"hits":[{"code":"1"}],"page":1}'), new Response('', { status: 429, headers: { 'Retry-After': '30' } }));
    expect((await ask('/off?q=a&email=a@b.co')).res.status).toBe(400);
    for (const email of ['', 'nope', 'a@b.co%0d%0aX-Evil:%201', 'a@b..co', 'a@@b.co']) {
      expect(JSON.parse((await ask(`/off?q=oats&email=${email}`)).text), email).toEqual({ answer: 'needs_email' });
    }
    expect(net).not.toHaveBeenCalled();
    expect(JSON.parse((await ask('/off?q=oats&email=a@b.co')).text)).toEqual({ hits: [{ code: '1' }] });
    expect(JSON.parse((await ask('/off?q=oats&email=a@b.co')).text)).toEqual({ answer: 'limited', value: 30 });
    expect(JSON.parse((await ask('/off?q=oats&email=a@b.co')).text).answer).toBe('limited');
    expect(net).toHaveBeenCalledTimes(2);
  });

  describe('a food sent to Tiffin', () => {
    const tofu = { v: 1, code: '0196633823717', name: 'Sunrise tofu', serving: '1/5 block', serving_g: 85, calories: 90, protein_g: 10, carbs_g: 2, fat_g: 5, fiber_g: 1, sodium_mg: 10, app: '0.8.1' };
    /** What the apps and the web page post: JSON as text/plain, so the browser makes no preflight. */
    const send = (body: unknown, e: Env, { origin = null, method = 'POST', ip = '' }: { origin?: string | null; method?: string; ip?: string } = {}) =>
      worker.fetch(
        new Request('https://helper.tiffin.fyi/suggest', {
          method,
          headers: { 'Content-Type': 'text/plain;charset=UTF-8', ...(origin ? { Origin: origin } : {}), ...(ip ? { 'CF-Connecting-IP': ip } : {}) },
          body: method === 'GET' ? undefined : typeof body === 'string' ? body : JSON.stringify(body),
        }),
        e,
      );

    it('is kept for review, once, with the time and nothing about the sender', async () => {
      const keep = memory();
      const res = await send(tofu, env(true, keep), { ip: '203.0.113.9' });
      expect(res.status).toBe(200);
      expect(res.headers.get('Access-Control-Allow-Origin')).toBeNull();
      expect([...keep.rows.keys()].map((k) => k.replace(/[0-9a-f]{16}$/, '<hash>'))).toEqual(['s:0196633823717:<hash>']);
      const kept = JSON.parse([...keep.rows.values()][0]);
      expect(Object.keys(kept).sort()).toEqual(['at', 'food']);
      expect(kept.food).toEqual(tofu);
      expect(Date.now() - Date.parse(kept.at)).toBeLessThan(60_000);
      expect(keep.ttls).toEqual([365 * 24 * 60 * 60]);
      expect(JSON.stringify([...keep.rows])).not.toContain('203.0.113.9');
      // the same food again is the same row
      await send(tofu, env(true, keep));
      expect(keep.rows.size).toBe(1);
      // another food for the same barcode is its own row, for the owner to compare
      await send({ ...tofu, calories: 95 }, env(true, keep));
      expect(keep.rows.size).toBe(2);
    });

    it('answers the web app, and no other web page', async () => {
      const keep = memory();
      const ok = await send(tofu, env(true, keep), { origin: ORIGIN });
      expect([ok.status, ok.headers.get('Access-Control-Allow-Origin')]).toEqual([200, ORIGIN]);
      for (const origin of ['null', 'https://evil.example', 'https://tiffin.fyi.evil.example']) {
        const res = await send(tofu, env(true, keep), { origin });
        expect([res.status, res.headers.get('Access-Control-Allow-Origin')], origin).toEqual([403, null]);
      }
      expect(keep.rows.size).toBe(1);
    });

    it('keeps only a usable food, rebuilt from the fields it knows', async () => {
      const keep = memory();
      const bad: [string, unknown][] = [
        ['a barcode that does not add up', { ...tofu, code: '0196633823718' }],
        ['a barcode of the wrong length', { ...tofu, code: '19663382371' }],
        ['no name', { ...tofu, name: '  ' }],
        ['a name that is too long', { ...tofu, name: 'x'.repeat(121) }],
        ['a control character in the name', { ...tofu, name: 'Tofu\nX-Evil: 1' }],
        ['a serving that is too long', { ...tofu, serving: 'y'.repeat(61) }],
        ['no serving weight', { ...tofu, serving_g: 0 }],
        ['a serving heavier than 5 kg', { ...tofu, serving_g: 5001 }],
        ['no calories', { ...tofu, calories: undefined }],
        ['calories as text', { ...tofu, calories: '90' }],
        ['a negative number', { ...tofu, fat_g: -1 }],
        ['an absurd number', { ...tofu, protein_g: 1e9 }],
        ['another format', { ...tofu, v: 2 }],
        ['a list', [tofu]],
        ['nothing', 'null'],
        ['not JSON', '<html>'],
        ['nothing at all', ''],
      ];
      for (const [why, body] of bad) expect((await send(body, env(true, keep))).status, why).toBe(400);
      expect(keep.rows.size).toBe(0);

      // a UPC-A is kept as 13 digits, a blank serving and unknown numbers are fine, and nothing else is kept
      const odd = { v: 1, code: '196633823717', name: ' Tofu ', serving_g: 85, calories: 90, aliases: 'secret', evil: 'z'.repeat(500), protein_g: null };
      expect((await send(odd, env(true, keep))).status).toBe(200);
      expect(JSON.parse([...keep.rows.values()][0]).food).toEqual({ v: 1, code: '0196633823717', name: 'Tofu', serving: '', serving_g: 85, calories: 90, app: '' });
    });

    it('keeps the body the app really posts (captured from the web build: numbers come as 30.0, unknown ones are left out)', async () => {
      const keep = memory();
      const posted =
        '{"v":1,"code":"4006381333931","name":"Test pretzel","serving":"1 pretzel","serving_g":30.0,"calories":120.0,"protein_g":3.0,"fat_g":1.0,"carbs_g":25.0,"sodium_mg":400.0,"app":"0.8.1"}';
      expect((await send(posted, env(true, keep), { origin: ORIGIN })).status).toBe(200);
      expect(JSON.parse([...keep.rows.values()][0]).food).toEqual({ v: 1, code: '4006381333931', name: 'Test pretzel', serving: '1 pretzel', serving_g: 30, calories: 120, protein_g: 3, fat_g: 1, carbs_g: 25, sodium_mg: 400, app: '0.8.1' });
    });

    it('refuses a body over 2 KB and any method but POST', async () => {
      const keep = memory();
      const big = await send({ ...tofu, name: 'x'.repeat(3000) }, env(true, keep));
      expect(big.status).toBe(413);
      for (const method of ['GET', 'PUT', 'DELETE']) expect((await send(tofu, env(true, keep), { method })).status, method).toBe(405);
      expect(keep.rows.size).toBe(0);
    });

    it('limits each sender, and says so when it cannot keep a food', async () => {
      const keep = memory();
      const limited = await send(tofu, env(false, keep));
      expect([limited.status, limited.headers.get('Retry-After')]).toEqual([429, '60']);
      expect(keep.rows.size).toBe(0);
      const full = { put: async () => Promise.reject(new Error('KV is full')) };
      expect((await send(tofu, env(true, full))).status).toBe(503);
    });
  });
});
