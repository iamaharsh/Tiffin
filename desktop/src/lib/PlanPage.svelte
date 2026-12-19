<script lang="ts">
  import { tx } from './i18n.svelte';
  // One tab for planning meals: the plan is the calendar, Menus are the saved sets of meals that can be put on it.
  import Segmented from './Segmented.svelte';
  import MealsPage from './MealsPage.svelte';
  import MenusPage from './MenusPage.svelte';
  import type { Category } from './api';

  let { today, categories, onopen, onplan, onerror, onnote }: {
    today: number;
    categories: Category[];
    onopen: (recipeId: number) => void;
    /** make a grocery list for these days */
    onplan: (from: number, to: number) => void;
    onerror: (m: string) => void;
    onnote: (m: string, action?: { label: string; run: () => void } | null) => void;
  } = $props();

  type Tab = 'plan' | 'menus';
  // always opens on the plan; the page you leave is dropped, so it comes back fresh (today, current data)
  let tab: Tab = $state('plan');
</script>

<div class="plan">
  <div class="bar">
    <Segmented label={tx('Meal planning')} options={['plan', 'menus'] as Tab[]} value={tab} onchange={(v) => (tab = v)}>
      {#snippet item(v)}{v === 'plan' ? tx('Meal Plan') : tx('Menus')}{/snippet}
    </Segmented>
  </div>
  {#if tab === 'plan'}
    <MealsPage {today} {categories} {onopen} {onplan} {onerror} {onnote} />
  {:else}
    <MenusPage {today} {onopen} {onerror} {onnote} />
  {/if}
</div>

<style>
  .plan { display: flex; flex-direction: column; min-height: 100%; }
  /* the two pages were built to fill the window by themselves (min-height: 100%); under the switch they share it */
  .plan > :global(.meals), .plan > :global(.menus) { flex: 1; min-height: 0; }
  .bar { padding: 14px 32px 0; }
  @media (max-width: 1300px) { .bar { padding-inline-start: 20px; } }
  @media (max-width: 720px) { .bar { padding: 12px max(14px, env(safe-area-inset-right)) 0 max(14px, env(safe-area-inset-left)); } }
</style>
