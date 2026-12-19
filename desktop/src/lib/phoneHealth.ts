// Steps and active calories on the phone: the Android shell reads one day from Health Connect (TiffinHealth, see
// TiffinHealth.kt). Read only, shown for information, never added to the calorie budget. Inert on desktop and web.
import { tx } from './i18n.svelte';
type Bridge = { available: () => boolean; read: (id: string, day: string, ask: boolean) => void };
const bridge = (): Bridge | undefined => (window as unknown as { TiffinHealth?: Bridge }).TiffinHealth;

/** `unavailable`: no Health Connect on this phone. `denied`: not allowed yet. A number is null when there is no data (unknown, not 0). */
export type PhoneDay = { state: 'unavailable' | 'denied' } | { state: 'ok'; steps: number | null; kcal: number | null };

export const hasPhoneHealth = () => typeof bridge()?.read === 'function' && bridge()!.available();

const pending = new Map<string, { ok: (d: PhoneDay) => void; fail: (e: Error) => void }>();
(window as unknown as { __tiffinHealth: (id: string, json: string, error: string) => void }).__tiffinHealth = (id, json, error) => {
  const p = pending.get(id);
  pending.delete(id);
  if (error) return p?.fail(new Error(error));
  try {
    p?.ok(JSON.parse(json) as PhoneDay);
  } catch {
    p?.fail(new Error(tx('Health Connect gave an answer this app can’t read.')));
  }
};
let seq = 0;

/** One day (`YYYY-MM-DD`). With `ask`, Android shows its permission screen when access isn't allowed yet. */
export const phoneDay = (day: string, ask: boolean) =>
  new Promise<PhoneDay>((ok, fail) => {
    const b = bridge();
    if (!b) return ok({ state: 'unavailable' });
    const id = String(++seq);
    pending.set(id, { ok, fail });
    b.read(id, day, ask);
  });
