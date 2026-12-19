<script lang="ts">
  import type { Snippet } from 'svelte';
  import { tx, pick } from './i18n.svelte';

  // A translated sentence with markup inside it. {name} in the message marks where the snippet of that name goes, so a language can
  // reorder the parts; the pieces are rendered as text and snippets, never as HTML, so a recipe name inside a sentence stays text.
  // With plural and count the message is the singular and plural the English counts with (msg is the one for 1).
  let { msg, plural, count = 0, ...slots }: { msg: string; plural?: string; count?: number; [slot: string]: Snippet | string | number | undefined } = $props();
  const parts = $derived((plural === undefined ? tx(msg) : pick(msg, plural, count)).split(/(\{\w+\})/));
</script>

{#each parts as part}{#if /^\{\w+\}$/.test(part)}{@const s = slots[part.slice(1, -1)]}{#if typeof s === 'function'}{@render s()}{:else}{s ?? part}{/if}{:else}{part}{/if}{/each}
