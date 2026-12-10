<script lang="ts">
  import { tick } from 'svelte';
  import Icon from './Icon.svelte';
  import { addDays, monthGrid, readDate, showDate, weekStart } from './dates';

  // A date box: type it ("May 3, 1990", "5/3/1990", "1990-05-03"), read when the box is left or on Enter, so typing a
  // year digit by digit never changes anything halfway; or pick it on the calendar below, with month and year pickers
  // so a birth year is two clicks. Arrow keys move a day or a week, Page Up/Down a month, Esc closes.
  let { value, onchange, min = '1900-01-01', max = '2100-12-31', id, label, invalid = false, describedby, clearable = true }: {
    /** ISO "YYYY-MM-DD", or null for none */
    value: string | null;
    onchange: (value: string | null) => void;
    min?: string;
    max?: string;
    id?: string;
    /** the name read out when no <label for> points at the box */
    label?: string;
    invalid?: boolean;
    describedby?: string;
    /** an emptied box means "no date" (else it puts the old date back) */
    clearable?: boolean;
  } = $props();

  const uid = $props.id();
  let text = $state(''); // filled by the effect below
  let typing = $state(false);
  let problem = $state('');
  let open = $state(false);
  let wrap: HTMLDivElement | undefined = $state();
  let box: HTMLInputElement | undefined = $state();
  // the month on show and the day the keyboard is on
  let focusDay = $state(today()); // set to the date (or today) whenever the calendar opens
  const shownY = $derived(Number(focusDay.slice(0, 4)));
  const shownM = $derived(Number(focusDay.slice(5, 7)));

  function today() {
    const t = new Date();
    const s = `${t.getFullYear()}-${String(t.getMonth() + 1).padStart(2, '0')}-${String(t.getDate()).padStart(2, '0')}`;
    return s < min ? min : s > max ? max : s;
  }
  // a date set from outside shows, unless the person is typing in the box
  $effect(() => {
    const v = value;
    if (!typing) text = showDate(v);
  });

  function commit() {
    typing = false;
    const r = readDate(text);
    if (r === 'bad') { problem = 'Type a date like ' + showDate('1990-05-03') + '.'; return; }
    if (r === null && !clearable) { text = showDate(value); problem = ''; return; }
    if (r && (r < min || r > max)) { problem = `Pick a date from ${showDate(min)} to ${showDate(max)}.`; return; }
    problem = '';
    text = showDate(r);
    if (r !== value) onchange(r);
  }
  function choose(day: string) {
    problem = '';
    text = showDate(day);
    open = false;
    if (day !== value) onchange(day);
    box?.focus();
  }
  async function toggle() {
    open = !open;
    if (!open) return;
    now = today();
    focusDay = value ?? now;
    await tick();
    wrap?.querySelector<HTMLButtonElement>(`button[data-day="${focusDay}"]`)?.focus();
  }
  async function moveTo(day: string) {
    focusDay = day < min ? min : day > max ? max : day;
    await tick();
    wrap?.querySelector<HTMLButtonElement>(`button[data-day="${focusDay}"]`)?.focus();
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
    if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); open = false; box?.focus(); return; }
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
  const months = Array.from({ length: 12 }, (_, i) => new Date(Date.UTC(2001, i, 1)).toLocaleDateString(undefined, { month: 'long', timeZone: 'UTC' }));
  const weekdays = Array.from({ length: 7 }, (_, i) => new Date(Date.UTC(2001, 0, 7 + ((weekStart + i) % 7))).toLocaleDateString(undefined, { weekday: 'narrow', timeZone: 'UTC' }));
  const weekdayNames = Array.from({ length: 7 }, (_, i) => new Date(Date.UTC(2001, 0, 7 + ((weekStart + i) % 7))).toLocaleDateString(undefined, { weekday: 'long', timeZone: 'UTC' }));
  const cells = $derived(monthGrid(shownY, shownM, weekStart));
  let now = $state(today()); // worked out again each time the calendar opens, so it is right after midnight
  const long = (s: string) => new Date(s + 'T00:00:00Z').toLocaleDateString(undefined, { weekday: 'long', year: 'numeric', month: 'long', day: 'numeric', timeZone: 'UTC' });
</script>

<svelte:window onpointerdown={(e) => { if (open && wrap && !wrap.contains(e.target as Node)) open = false; }} />

<div class="datefield" bind:this={wrap}>
  <div class="row">
    <input
      bind:this={box}
      {id}
      class="in"
      bind:value={text}
      oninput={() => { typing = true; problem = ''; }}
      onblur={commit}
      onkeydown={(e) => { if (e.key === 'Enter') { e.preventDefault(); commit(); } }}
      placeholder={showDate('1990-05-03')}
      autocomplete="off"
      spellcheck="false"
      aria-label={label}
      aria-invalid={invalid || !!problem ? 'true' : undefined}
      aria-describedby={[problem ? `${uid}-why` : '', describedby ?? ''].filter(Boolean).join(' ') || undefined}
    />
    <button type="button" class="cal" aria-label="Choose on a calendar" aria-expanded={open} aria-controls="{uid}-cal" onclick={toggle}><Icon name="calendar" size={17} /></button>
  </div>
  {#if problem}<p class="why" id="{uid}-why" role="status">{problem}</p>{/if}

  {#if open}
    <div class="panel" id="{uid}-cal" role="dialog" aria-label="Choose a date">
      <div class="head">
        <button type="button" class="nav" aria-label="Previous month" disabled={monthShift(-1).slice(0, 7) < min.slice(0, 7)} onclick={() => moveTo(monthShift(-1))}><Icon name="back" size={16} /></button>
        <select aria-label="Month" value={shownM} onchange={(e) => setYM(shownY, Number(e.currentTarget.value))}>
          {#each months as name, i}<option value={i + 1}>{name}</option>{/each}
        </select>
        <select aria-label="Year" value={shownY} onchange={(e) => setYM(Number(e.currentTarget.value), shownM)}>
          {#each years as y}<option value={y}>{y}</option>{/each}
        </select>
        <button type="button" class="nav" aria-label="Next month" disabled={monthShift(1).slice(0, 7) > max.slice(0, 7)} onclick={() => moveTo(monthShift(1))}><Icon name="chevron" size={16} /></button>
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
              onclick={() => choose(day)}
              onkeydown={gridKeys}
            >{Number(day.slice(8))}</button>
          {:else}
            <span aria-hidden="true"></span>
          {/if}
        {/each}
      </div>
      <div class="foot">
        {#if now >= min && now <= max}<button type="button" class="link" onclick={() => choose(now)}>Today</button>{/if}
        {#if clearable && value}<button type="button" class="link" onclick={() => { open = false; text = ''; problem = ''; onchange(null); box?.focus(); }}>Clear</button>{/if}
      </div>
    </div>
  {/if}
</div>

<style>
  .datefield { display: flex; flex-direction: column; gap: 6px; }
  .row { display: flex; align-items: center; gap: 6px; }
  .row .in {
    flex: 1;
    min-width: 0;
    height: 36px;
    padding: 0 8px;
    border: 0;
    border-radius: 9px;
    background: var(--well);
    box-shadow: inset 0 0 0 1px var(--rule);
    color: var(--ink);
    font: inherit;
    font-size: 14.5px;
    outline: none;
  }
  .row .in:focus { box-shadow: 0 0 0 3px var(--focus), inset 0 0 0 1px var(--accent); }
  .row .in[aria-invalid='true'] { box-shadow: inset 0 0 0 1px var(--warn); }
  .cal { display: grid; place-items: center; width: 36px; height: 36px; flex: none; border-radius: 9px; color: var(--ink-2); background: var(--well); box-shadow: inset 0 0 0 1px var(--rule); }
  .cal:hover, .cal[aria-expanded='true'] { color: var(--accent); }
  .why { margin: 0; font-size: 13px; color: var(--warn); }

  /* its own width, wider than a narrow box, never wider than the window */
  .panel { width: max(300px, 100%); max-width: calc(100vw - 32px); box-sizing: border-box; padding: 12px; border-radius: 14px; background: var(--card); box-shadow: var(--shadow-float), 0 0 0 1px var(--rule); }
  @media (prefers-reduced-motion: no-preference) { .panel { animation: pop 160ms var(--ease-out); } }
  @keyframes pop { from { opacity: 0; transform: translateY(-4px) scale(0.98); } }
  .head { display: flex; align-items: center; gap: 6px; margin-bottom: 8px; }
  .head select { flex: 1; min-width: 104px; height: 32px; padding: 0 6px; border: 0; border-radius: 8px; background: var(--well); color: var(--ink); font: inherit; font-weight: 600; box-shadow: inset 0 0 0 1px var(--rule); }
  .head select:last-of-type { flex: 0 0 84px; }
  .nav { display: grid; place-items: center; width: 32px; height: 32px; flex: none; border-radius: 8px; color: var(--ink-2); }
  .nav:hover:not(:disabled) { background: var(--sidebar-hover); color: var(--ink); }
  .nav:disabled { opacity: 0.35; }
  .grid { display: grid; grid-template-columns: repeat(7, 1fr); gap: 2px; outline: none; }
  .wd { display: grid; place-items: center; height: 28px; font-size: 12px; font-weight: 600; color: var(--ink-3); }
  .day { aspect-ratio: 1; display: grid; place-items: center; border-radius: 50%; font-size: 14px; color: var(--ink); font-variant-numeric: tabular-nums; transition: background-color 120ms ease-out; }
  .day:hover:not(:disabled) { background: var(--sidebar-hover); }
  .day.today { box-shadow: inset 0 0 0 1.5px var(--accent); color: var(--accent); font-weight: 600; }
  .day.sel { background: var(--accent); color: #fff; font-weight: 600; box-shadow: none; }
  .day:disabled { color: var(--ink-3); opacity: 0.4; }
  .foot { display: flex; justify-content: space-between; margin-top: 8px; }
  .foot:empty { display: none; }
  .link { padding: 4px 8px; border-radius: 6px; font-size: 13.5px; font-weight: 600; color: var(--accent); }
  .link:hover { background: var(--sidebar-hover); }
  @media (pointer: coarse) { .cal, .nav { width: 44px; height: 44px; } .head select { height: 44px; } }
</style>
