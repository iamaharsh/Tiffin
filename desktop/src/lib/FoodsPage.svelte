<script lang="ts">
  import Segmented from './Segmented.svelte';
  import FoodSearch from './FoodSearch.svelte';
  import FoodForm from './FoodForm.svelte';
  import * as api from './api';
  import type { MyFood } from './api';

  let { units = $bindable('metric'), onchanged, onerror, onnote }: {
    units?: 'metric' | 'us';
    /** a saved or deleted food re-estimates recipes, so the rest of the app reloads */
    onchanged?: () => void;
    onerror: (m: string) => void;
    onnote: (m: string, action?: { label: string; run: () => void } | null) => void;
  } = $props();

  let editing: MyFood | null = $state(null);
  let search: { refresh: () => void } | undefined = $state();

  function saved(f: MyFood) {
    editing = null;
    onnote(`Saved ${f.name}. Recipes that use it are re-estimated.`);
    search?.refresh();
    onchanged?.();
  }
</script>

<div class="foods">
  <header class="top">
    <h1>Foods</h1>
    <Segmented label="Units" options={['metric', 'us'] as ('metric' | 'us')[]} value={units} onchange={(v) => (units = v)}>
      {#snippet item(v)}{v === 'us' ? 'US' : 'Metric'}{/snippet}
    </Segmented>
  </header>
  <FoodSearch bind:this={search} us={units === 'us'} {onerror} onadd={(name) => (editing = api.blankFood(name))} />
</div>

{#if editing}
  {#key editing}
    <FoodForm food={editing} onsaved={saved} onclose={() => (editing = null)} {onerror} />
  {/key}
{/if}

<style>
  .foods { max-width: 980px; margin: 0 auto; padding: 0 32px 64px; }
  .top {
    position: sticky;
    top: 0;
    z-index: 4;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    min-height: 64px;
    margin: 0 -32px;
    padding: 12px 32px;
    background: var(--toolbar);
    backdrop-filter: blur(20px) saturate(170%);
  }
  h1 { margin: 0; font: 700 24px var(--font-display); letter-spacing: -0.018em; color: color-mix(in srgb, var(--tile-foods), var(--ink) 35%); }
</style>
