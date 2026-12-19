<script lang="ts">
  import { tx, txn } from './i18n.svelte';
  import Tx from './Tx.svelte';
  import Dialog from './Dialog.svelte';
  import DateField from './DateField.svelte';
  import * as api from './api';
  import type { MenuOut } from './api';

  // Put a menu on the meal plan: Day 1 lands on the chosen date. Used from Menus and from Meals.
  let { menus, menuId = null, start = null, today, onclose, ondone, onerror }: {
    menus: MenuOut[];
    /** a fixed menu (from the Menus page); otherwise one is chosen here */
    menuId?: number | null;
    /** a suggested first day (Meals: the day or week shown) */
    start?: number | null;
    today: number;
    onclose: () => void;
    ondone: (msg: string) => void;
    onerror: (m: string) => void;
  } = $props();

  // svelte-ignore state_referenced_locally
  let id = $state(menuId ?? menus[0]?.id ?? 0);
  // svelte-ignore state_referenced_locally
  let day = $state(start ?? today);
  let busy = $state(false);
  const menu = $derived(menus.find((m) => m.id === id));
  const count = $derived(menu?.entries.filter((e) => e.day >= 1 && e.day <= menu.days).length ?? 0);
  const wd = (d: number) => (((d + 4) % 7) + 7) % 7;
  // quick picks: today, tomorrow, and the coming Sunday and Monday
  const picks = $derived(
    (
      [
        [tx('Today'), today],
        [tx('Tomorrow'), today + 1],
        [tx('Next Sunday'), today + 7 - wd(today)],
        [tx('Next Monday'), today + ((8 - wd(today)) % 7 || 7)],
      ] as [string, number][]
    ).filter(([, d], i, all) => all.findIndex(([, x]) => x === d) === i),
  );

  async function go() {
    busy = true;
    try {
      const n = await api.applyMenu(id, day);
      ondone(txn('Added {n} meal from “{menu}”, starting {day}', 'Added {n} meals from “{menu}”, starting {day}', n, { menu: menu?.name, day: api.dayLabel(day, { weekday: 'long', month: 'short', day: 'numeric' }) }));
    } catch (e) {
      onerror(String(e));
    }
    busy = false;
  }
</script>

<Dialog title={tx('Add Menu to Meal Plan')} {onclose}>
  {#if menuId == null}
    <label class="label">{tx('Menu')} <select bind:value={id}>{#each menus as m}<option value={m.id}>{m.name}</option>{/each}</select>
    </label>
  {:else}
    <p class="what">{menu?.name}</p>
  {/if}
  <div class="label">{tx('Day 1 is')} <DateField label={tx('Day 1 is')} value={api.dayToIso(day)} clearable={false} onchange={(v) => { const d = v ? api.isoToDay(v) : null; if (d != null) day = d; }} />
  </div>
  <div class="picks" role="radiogroup" aria-label={tx('Start')}>
    {#each picks as [label, d]}
      <button class="pick" class:on={day === d} role="radio" aria-checked={day === d} onclick={() => (day = d)}>{label}</button>
    {/each}
  </div>
  {#if menu}
    <p class="sum">
      <Tx msg={'{meals} over {days}:'}>
        {#snippet meals()}<Tx msg={'{n} meal'} plural={'{n} meals'} {count}>{#snippet n()}<strong class="num">{count}</strong>{/snippet}</Tx>{/snippet}
        {#snippet days()}{txn('{n} day', '{n} days', menu.days)}{/snippet}
      </Tx>
      {api.dayLabel(day)} – {api.dayLabel(day + menu.days - 1)}
    </p>
  {/if}
  {#snippet actions()}
    <button class="btn" onclick={onclose}>{tx('Cancel')}</button>
    <button class="btn primary" onclick={go} disabled={busy || !count}>{tx('Add to Meal Plan')}</button>
  {/snippet}
</Dialog>

<style>
  .what { margin: -4px 0 0; font-size: 0.9375rem; font-weight: var(--w-semi); color: var(--ink); }
  .picks { display: flex; flex-wrap: wrap; gap: 6px; }
  .pick { min-height: 28px; padding: 0 12px; border-radius: 14px; font-size: 0.8125rem; background: var(--well); box-shadow: inset 0 0 0 1px var(--rule); }
  .pick:hover { background: var(--rule); }
  .pick.on { color: #fff; background: color-mix(in srgb, var(--tile-meals) 80%, black); box-shadow: none; }
  .sum { margin: 0; color: var(--ink); }
  .sum strong { font-size: 1.125rem; }
</style>
