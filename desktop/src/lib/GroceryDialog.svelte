<script lang="ts">
  import { tx } from './i18n.svelte';
  import Tx from './Tx.svelte';
  import Dialog from './Dialog.svelte';
  import * as api from './api';
  import type { Preview } from './api';

  let { id, name, onclose, ondone, onerror }: { id: number; name: string; onclose: () => void; ondone: (m: string) => void; onerror: (m: string) => void } = $props();

  let lists: { id: number; name: string }[] = $state([]);
  let list = $state(0);
  let times = $state(1);
  let skip = $state(true);
  let preview: Preview | null = $state(null);
  let busy = $state(false);

  $effect(() => {
    api.groceries(0).then((g) => {
      lists = g.lists;
      list = g.list;
    }, (e) => onerror(String(e)));
  });
  $effect(() => {
    const t = times, s = skip; // rerun when either changes
    api.groceryPreview(id, t, s).then((p) => (preview = p), () => (preview = null));
  });

  async function add() {
    busy = true;
    try {
      ondone(await api.addRecipeToList(id, list, times, skip));
    } catch (e) {
      onerror(String(e));
    }
    busy = false;
  }
</script>

<Dialog title={tx('Add to Grocery List')} {onclose}>
  <p class="what">{name}</p>
  {#if lists.length > 1}
    <label class="label">{tx('List')} <select bind:value={list}>{#each lists as l}<option value={l.id}>{l.name}</option>{/each}</select>
    </label>
  {/if}
  <div class="times">
    <span>{tx('Times I\'ll cook it')}</span>
    <div class="stepper">
      <button aria-label={tx('Fewer')} onclick={() => (times = Math.max(1, times - 1))} disabled={times <= 1}>−</button>
      <span class="num">{times}×</span>
      <button aria-label={tx('More')} onclick={() => (times = Math.min(50, times + 1))} disabled={times >= 50}>+</button>
    </div>
  </div>
  <label class="check"><input type="checkbox" bind:checked={skip} /> {tx('Leave out what\'s already in my pantry')}</label>
  {#if preview}
    <p class="sum">
      <Tx msg={'{n} item will be added, grouped by store section{extra}.'} plural={'{n} items will be added, grouped by store section{extra}.'} count={preview.items} extra={times > 1 ? tx(', every amount × {times}', { times }) : ''}>{#snippet n()}<strong class="num">{preview?.items}</strong>{/snippet}</Tx>
    </p>
    {#if preview.in_pantry.length}<p class="fine">{tx('Already in your pantry: {join}', { join: preview.in_pantry.join(', ') })}</p>{/if}
  {/if}
  {#snippet actions()}
    <button class="btn" onclick={onclose}>{tx('Cancel')}</button>
    <button class="btn primary" onclick={add} disabled={busy || !preview?.items}>{tx('Add Items')}</button>
  {/snippet}
</Dialog>

<style>
  .what { margin: -4px 0 0; font-size: 0.9375rem; font-weight: var(--w-semi); color: var(--ink); }
  .times { display: flex; align-items: center; justify-content: space-between; color: var(--ink); }
  .stepper { display: flex; align-items: center; gap: 2px; padding: 2px; border-radius: 10px; background: var(--well); box-shadow: inset 0 0 0 1px var(--rule); }
  .stepper button { width: 30px; height: 28px; border-radius: 8px; font-size: 1.0625rem; }
  .stepper button:hover:not(:disabled) { background: var(--card); box-shadow: var(--shadow-card); }
  .stepper button:disabled { color: var(--ink-3); }
  .stepper .num { min-width: 40px; text-align: center; font-size: 1.125rem; color: var(--ink); }
  .sum { margin: 0; color: var(--ink); }
  .sum strong { font-size: 1.125rem; color: var(--tile-groceries); }
</style>
