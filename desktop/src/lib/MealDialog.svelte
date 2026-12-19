<script lang="ts">
  import { tx, ui } from './i18n.svelte';
  import Dialog from './Dialog.svelte';
  import Icon from './Icon.svelte';
  import * as api from './api';
  import type { MealType } from './api';

  let { id, name, today, onclose, ondone, onerror }: { id: number; name: string; today: number; onclose: () => void; ondone: (m: string) => void; onerror: (m: string) => void } = $props();

  // svelte-ignore state_referenced_locally
  let day = $state(today);
  let kind: MealType = $state('Dinner');
  let busy = $state(false);
  const kinds: MealType[] = ['Breakfast', 'Lunch', 'Dinner', 'Snack'];
  // the next 7 days as quick picks; the arrows reach any other day
  // svelte-ignore state_referenced_locally
  const week = Array.from({ length: 7 }, (_, i) => today + i);
  // Malayalam and Tamil short weekday names don't fit seven chips on a phone
  const chipDay = $derived(ui.code === 'ml' || ui.code === 'ta' ? 'narrow' : 'short');

  async function add() {
    busy = true;
    try {
      await api.addMeal(id, day, kind);
      const when = api.dayLabel(day, { weekday: 'long', month: 'short', day: 'numeric' });
      ondone(kind === 'Breakfast' ? tx('Added to breakfast on {day}', { day: when }) : kind === 'Lunch' ? tx('Added to lunch on {day}', { day: when }) : kind === 'Dinner' ? tx('Added to dinner on {day}', { day: when }) : tx('Added to snack on {day}', { day: when }));
    } catch (e) {
      onerror(String(e));
    }
    busy = false;
  }
</script>

<Dialog title={tx('Add to Meal Plan')} {onclose}>
  <p class="what">{name}</p>
  <div class="days" role="radiogroup" aria-label={tx('Day')}>
    <button class="arrow" aria-label={tx('Earlier')} onclick={() => day--}><Icon name="back" size={15} /></button>
    {#each week as d}
      <button class="day" class:on={day === d} role="radio" aria-checked={day === d} onclick={() => (day = d)}>
        <span class="wd">{d === today ? tx('Today') : api.dayLabel(d, { weekday: chipDay })}</span>
        <span class="n num">{api.dayLabel(d, { day: 'numeric' })}</span>
      </button>
    {/each}
    <button class="arrow flip" aria-label={tx('Later')} onclick={() => day++}><Icon name="back" size={15} /></button>
  </div>
  {#if !week.includes(day)}<p class="fine">{api.dayLabel(day, { weekday: 'long', month: 'long', day: 'numeric', year: 'numeric' })}</p>{/if}
  <div class="kinds" role="radiogroup" aria-label={tx('Meal')}>
    {#each kinds as k}
      <label class="check"><input type="radio" name="kind" value={k} bind:group={kind} /> {tx(k)}</label>
    {/each}
  </div>
  {#snippet actions()}
    <button class="btn" onclick={onclose}>{tx('Cancel')}</button>
    <button class="btn primary" onclick={add} disabled={busy}>{tx('Add Meal')}</button>
  {/snippet}
</Dialog>

<style>
  .what { margin: -4px 0 0; font-size: 0.9375rem; font-weight: var(--w-semi); color: var(--ink); }
  .days { display: flex; align-items: stretch; gap: 4px; }
  .day {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 1px;
    padding: 6px 0;
    border-radius: 10px;
    background: var(--well);
    transition: background-color 140ms ease-out, color 140ms ease-out, transform 100ms ease-out;
  }
  .day:hover { background: var(--rule); }
  .day:active { transform: scale(0.95); }
  .day.on { background: var(--tile-meals); color: #fff; }
  .wd { font-size: 0.71875rem; }
  .n { font-size: 1.1875rem; color: var(--ink); }
  .day.on .n { color: #fff; }
  .arrow { display: grid; place-items: center; width: 24px; border-radius: 8px; color: var(--ink-2); }
  .arrow:hover { background: var(--well); }
  .flip { transform: scaleX(-1); }
  .kinds { display: flex; gap: 18px; flex-wrap: wrap; }
</style>
