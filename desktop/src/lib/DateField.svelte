<script lang="ts">
  import Calendar from './Calendar.svelte';
  import Icon from './Icon.svelte';
  import { readDate, showDate } from './dates';

  // A date box: type it ("May 3, 1990", "5/3/1990", "1990-05-03"), read when the box is left or on Enter, so typing a
  // year digit by digit never changes anything halfway; or pick it on the calendar below (Calendar.svelte).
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
  let box: HTMLInputElement | undefined = $state();
  let calBtn: HTMLButtonElement | undefined = $state();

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
  function choose(day: string | null) {
    problem = '';
    text = showDate(day);
    open = false;
    if (day !== value) onchange(day);
    box?.focus();
  }
</script>

<div class="datefield">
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
    <button type="button" class="cal" aria-label="Choose on a calendar" aria-expanded={open} aria-controls="{uid}-cal" bind:this={calBtn} onclick={() => (open = !open)}><Icon name="calendar" size={17} /></button>
  </div>
  {#if problem}<p class="why" id="{uid}-why" role="status">{problem}</p>{/if}

  {#if open}
    <Calendar id="{uid}-cal" {value} {min} {max} {clearable} anchor={calBtn} onpick={choose} onclose={(byKey) => { open = false; if (byKey) box?.focus(); }} />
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

  @media (pointer: coarse) { .cal { width: 44px; height: 44px; } }
</style>
