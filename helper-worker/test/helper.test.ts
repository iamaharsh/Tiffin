import { afterEach, describe, expect, it, vi } from 'vitest';
import worker, { client, type Env } from '../src/index';

const ORIGIN = 'https://tiffin.fyi';
const env = (ok = true): Env => ({ ORIGIN, FETCHES: { limit: async () => ({ success: ok }) }, SEARCHES: { limit: async () => ({ success: ok }) } });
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
});
