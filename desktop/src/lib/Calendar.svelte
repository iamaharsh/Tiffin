<script lang="ts">
  import { tx, formatLocale } from './i18n.svelte';
  import { onMount, tick } from 'svelte';
  import Icon from './Icon.svelte';
  import { addDays, monthGrid, weekStart } from './dates';
  import { pushLayer } from './back';

  // A month calendar that opens on the chosen day, with month and year pickers so a birth year is two clicks. Arrow keys
  // move a day or a week, Page Up/Down a month (with Shift a year), Esc closes. A click outside it (and outside `anchor`,
  // the button that opens it) closes it too. Used by DateField and the Diary's date.
  let { value, onpick, onclose, min = '1900-01-01', max = '2100-12-31', clearable = false, anchor, id }: {
    /** ISO "YYYY-MM-DD", or null for none */
    value: string | null;
    /** a day was picked, or null for Clear */
    onpick: (day: string | null) => void;
    /** closed by Esc (`byKey`, so focus goes back to the opener) or by a click outside */
    onclose: (byKey: boolean) => void;
    min?: string;
    max?: string;
    clearable?: boolean;
    anchor?: HTMLElement;
    id?: string;
  } = $props();

  function today() {
    const t = new Date();
    const s = `${t.getFullYear()}-${String(t.getMonth() + 1).padStart(2, '0')}-${String(t.getDate()).padStart(2, '0')}`;
    return s < min ? min : s > max ? max : s;
  }
  // worked out when the calendar opens (it is made new each time), so it is right after midnight
  const now = today();
  let panel: HTMLDivElement | undefined = $state();
  // the month on show and the day the keyboard is on
  let focusDay = $state('');
  const shownY = $derived(Number(focusDay.slice(0, 4)));
  const shownM = $derived(Number(focusDay.slice(5, 7)));

  onMount(() => {
    moveTo(value ?? now);
  });
  $effect(() => pushLayer(() => onclose(false))); // the phone's back key closes it (back.ts)

  async function moveTo(day: string) {
    focusDay = day < min ? min : day > max ? max : day;
    await tick();
    panel?.querySelector<HTMLButtonElement>(`button[data-day="${focusDay}"]`)?.focus();
  }
  function monthShift(n: number) {
    const [y, m, d] = [shownY, shownM + n, Number(focusDay.slice(8))];
    const t = new Date(Date.UTC(y, m - 1, 1));
    const last = new Date(Date.UTC(t.getUTCFullYear(), t.getUTCMonth() + 1, 0)).getUTCDate();
    return `${t.getUTCFullYear()}-${String(t.getUTCMonth() + 1).padStart(2, '0')}-${String(Math.min(d, last)).padStart(2, '0')}`;
  }
  function gridKeys(e: KeyboardEvent) {
    const step: Record<string, () => string> = {
      ArrowLeft: () => addDays(focusDay, -1), ArrowRight: () => addDays(focusDay, 1),
      ArrowUp: () => addDays(focusDay, -7), ArrowDown: () => addDays(focusDay, 7),
      PageUp: () => monthShift(e.shiftKey ? -12 : -1), PageDown: () => monthShift(e.shiftKey ? 12 : 1),
    };
    if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); onclose(true); return; }
    const f = step[e.key];
    if (!f) return;
    e.preventDefault();
    moveTo(f());
  }
  const setYM = (y: number, m: number) => { focusDay = monthShift(0).replace(/^\d{4}-\d{2}/, `${y}-${String(m).padStart(2, '0')}`); fixDay(); };
  function fixDay() {
    const last = new Date(Date.UTC(shownY, shownM, 0)).getUTCDate();
    if (Number(focusDay.slice(8)) > last) focusDay = focusDay.slice(0, 8) + String(last).padStart(2, '0');
  }

  const minY = $derived(Number(min.slice(0, 4)));
  const maxY = $derived(Number(max.slice(0, 4)));
  const years = $derived(Array.from({ length: maxY - minY + 1 }, (_, i) => maxY - i));
  const months = $derived(Array.from({ length: 12 }, (_, i) => new Date(Date.UTC(2001, i, 1)).toLocaleDateString(formatLocale(), { month: 'long', timeZone: 'UTC' })));
  const weekdays = $derived(Array.from({ length: 7 }, (_, i) => new Date(Date.UTC(2001, 0, 7 + ((weekStart + i) % 7))).toLocaleDateString(formatLocale(), { weekday: 'narrow', timeZone: 'UTC' })));
  const weekdayNames = $derived(Array.from({ length: 7 }, (_, i) => new Date(Date.UTC(2001, 0, 7 + ((weekStart + i) % 7))).toLocaleDateString(formatLocale(), { weekday: 'long', timeZone: 'UTC' })));
  const cells = $derived(focusDay ? monthGrid(shownY, shownM, weekStart) : []);
  const long = (s: string) => new Date(s + 'T00:00:00Z').toLocaleDateString(formatLocale(), { weekday: 'long', year: 'numeric', month: 'long', day: 'numeric', timeZone: 'UTC' });
  const outside = (t: EventTarget | null) => !panel?.contains(t as Node) && !anchor?.contains(t as Node);
</script>

<svelte:window onpointerdown={(e) => { if (outside(e.target)) onclose(false); }} />

<div class="panel" {id} role="dialog" aria-label={tx('Choose a date')} bind:this={panel}>
  {#if focusDay}
    <div class="head">
      <button type="button" class="nav" aria-label={tx('Previous month')} disabled={monthShift(-1).slice(0, 7) < min.slice(0, 7)} onclick={() => moveTo(monthShift(-1))}><Icon name="back" size={16} /></button>
      <select aria-label={tx('Month')} value={shownM} onchange={(e) => setYM(shownY, Number(e.currentTarget.value))}>
        {#each months as name, i}<option value={i + 1}>{name}</option>{/each}
      </select>
      <select aria-label={tx('Year')} value={shownY} onchange={(e) => setYM(Number(e.currentTarget.value), shownM)}>
        {#each years as y}<option value={y}>{y}</option>{/each}
      </select>
      <button type="button" class="nav" aria-label={tx('Next month')} disabled={monthShift(1).slice(0, 7) > max.slice(0, 7)} onclick={() => moveTo(monthShift(1))}><Icon name="chevron" size={16} mirror /></button>
    </div>
    <div class="grid" role="group" aria-label="{months[shownM - 1]} {shownY}">
      {#each weekdays as w, i}<span class="wd" aria-hidden="true" title={weekdayNames[i]}>{w}</span>{/each}
      {#each cells as day, i (day ?? `blank-${i}`)}
        {#if day}
          <button
            type="button"
            class="day"
            class:sel={day === value}
            class:today={day === now}
            data-day={day}
            tabindex={day === focusDay ? 0 : -1}
            disabled={day < min || day > max}
            aria-label={long(day)}
            aria-pressed={day === value}
            aria-current={day === now ? 'date' : undefined}
            onclick={() => onpick(day)}
            onkeydown={gridKeys}
          >{Number(day.slice(8))}</button>
        {:else}
          <span aria-hidden="true"></span>
        {/if}
      {/each}
    </div>
    <div class="foot">
      {#if now >= min && now <= max}<button type="button" class="link" onclick={() => onpick(now)}>{tx('Today')}</button>{/if}
      {#if clearable && value}<button type="button" class="link" onclick={() => onpick(null)}>{tx('Clear')}</button>{/if}
    </div>
  {/if}
</div>

<style>
  /* its own width, wider than a narrow box, never wider than the window */
  .panel { width: max(300px, 100%); max-width: calc(100vw - 32px); box-sizing: border-box; padding: 12px; border-radius: 14px; background: var(--card); box-shadow: var(--shadow-float), 0 0 0 1px var(--rule); }
  @media (prefers-reduced-motion: no-preference) { .panel { animation: pop 160ms var(--ease-out); } }
  @keyframes pop { from { opacity: 0; transform: translateY(-4px) scale(0.98); } }
  .head { display: flex; align-items: center; gap: 6px; margin-bottom: 8px; }
  .head select { flex: 1; min-width: 104px; min-height: 32px; padding: 0 6px; border: 0; border-radius: 8px; background: var(--well); color: var(--ink); font: inherit; font-size: 0.875rem; font-weight: var(--w-semi); letter-spacing: normal; box-shadow: inset 0 0 0 1px var(--rule); }
  .head select:last-of-type { flex: 0 0 84px; }
  .nav { display: grid; place-items: center; width: 32px; height: 32px; flex: none; border-radius: 8px; color: var(--ink-2); }
  .nav:hover:not(:disabled) { background: var(--sidebar-hover); color: var(--ink); }
  .nav:disabled { opacity: 0.35; }
  .grid { display: grid; grid-template-columns: repeat(7, 1fr); gap: 2px; outline: none; }
  .wd { display: grid; place-items: center; min-height: 28px; font-size: 0.75rem; font-weight: var(--w-semi); color: var(--ink-3); }
  .day { aspect-ratio: 1; display: grid; place-items: center; border-radius: 50%; font-size: 0.875rem; font-weight: var(--w-text); letter-spacing: normal; color: var(--ink); font-variant-numeric: tabular-nums; transition: background-color 120ms ease-out; }
  .day:hover:not(:disabled) { background: var(--sidebar-hover); }
  .day.today { box-shadow: inset 0 0 0 1.5px var(--accent); color: var(--accent); font-weight: var(--w-semi); }
  .day.sel { background: var(--accent); color: #fff; font-weight: var(--w-semi); box-shadow: none; }
  .day:disabled { color: var(--ink-3); opacity: 0.4; }
  .foot { display: flex; justify-content: space-between; margin-top: 8px; }
  .foot:empty { display: none; }
  .link { padding: 4px 8px; border-radius: 6px; font-size: 0.84375rem; font-weight: var(--w-semi); color: var(--accent); }
  .link:hover { background: var(--sidebar-hover); }
  @media (pointer: coarse) { .nav { width: 44px; height: 44px; } .head select { min-height: 44px; } }
</style>
