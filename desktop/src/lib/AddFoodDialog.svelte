<script lang="ts">
  import Dialog from './Dialog.svelte';
  import FoodSearch from './FoodSearch.svelte';
  import Icon from './Icon.svelte';
  import * as api from './api';
  import type { DayView, FoodDetail as Info, MealType } from './api';

  // Add Food to {Meal}: the Foods search and detail, with one Add button that logs the amount and
  // unit chosen in the panel. The dialog stays open, so a whole meal goes in during one visit.
  let { day, today, slot, label, us, onclose, onlogged, onfailed, onerror }: {
    day: string;
    today: string;
    slot: MealType;
    label: string;
    us: boolean;
    onclose: () => void;
    /** the day as the crate now holds it, so the totals behind the dialog update at once */
    onlogged: (v: DayView, name: string) => void;
    /** a write failed: the page reloads the day from the crate */
    onfailed?: () => void;
    onerror: (m: string) => void;
  } = $props();

  let added = $state('');
  let failure = $state('');
  let busy = false;

  async function addFood(d: Info) {
    if (busy) return;
    busy = true;
    failure = '';
    try {
      const r = await api.logFood(day, today, slot, d.key, d.amount, d.unit);
      added = `Added ${r.name} to ${label}`;
      onlogged(r.view, r.name);
    } catch (e) {
      // the toast sits behind a modal, so the notice is inline
      failure = `Couldn't save that change: ${api.reason(e)}. Your diary is unchanged, so try again.`;
      added = '';
      onfailed?.();
    } finally {
      busy = false;
    }
  }
</script>

{#snippet add(d: Info)}
  <button type="button" class="btn primary" onclick={() => addFood(d)}>Add to {label}</button>
{/snippet}

<Dialog wide title="Add Food to {label}" {onclose}>
  <FoodSearch {us} {onerror} actions={add} />
  <p class="added fine" role="status" aria-live="polite">{#if added}<Icon name="check" size={16} />{added}{/if}</p>
  {#if failure}
    <p class="notice" role="alert"><Icon name="warn" size={16} />{failure}</p>
  {/if}
  {#snippet actions()}
    <button type="button" class="btn" onclick={onclose}>Done Adding</button>
  {/snippet}
</Dialog>

<style>
  .added { display: flex; align-items: center; gap: 8px; min-height: 24px; margin: 0; font-size: 13px; line-height: 1.4; color: var(--ink-2); }
  .added :global(svg) { flex: none; color: var(--ok); }
  .notice { display: flex; align-items: flex-start; gap: 8px; margin: 0; padding: 8px 16px; border-radius: 9px; background: var(--warn-wash); color: var(--warn); }
  .notice :global(svg) { flex: none; margin-top: 4px; }
</style>
