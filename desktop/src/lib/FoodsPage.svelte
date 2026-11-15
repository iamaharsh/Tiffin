<script lang="ts">
  import Segmented from './Segmented.svelte';
  import FoodSearch from './FoodSearch.svelte';

  let { units = $bindable('metric'), onerror, onnote }: {
    units?: 'metric' | 'us';
    onerror: (m: string) => void;
    onnote: (m: string, action?: { label: string; run: () => void } | null) => void;
  } = $props();
</script>

<div class="foods">
  <header class="top">
    <h1>Foods</h1>
    <Segmented label="Units" options={['metric', 'us'] as ('metric' | 'us')[]} value={units} onchange={(v) => (units = v)}>
      {#snippet item(v)}{v === 'us' ? 'US' : 'Metric'}{/snippet}
    </Segmented>
  </header>
  <FoodSearch us={units === 'us'} {onerror} />
</div>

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
