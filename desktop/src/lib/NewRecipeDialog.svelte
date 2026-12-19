<script lang="ts">
  import { tx } from './i18n.svelte';
  // On a phone the Import page is tucked away in More, so "New recipe" asks how first: read a web link or pasted text right here, or start from a blank recipe.
  import { slide } from 'svelte/transition';
  import Dialog from './Dialog.svelte';
  import * as api from './api';
  import type { Review } from './api';

  let { onwrite, onreview, onclose }: {
    /** open the blank editor */
    onwrite: () => void;
    onreview: (rv: Review) => void;
    onclose: () => void;
  } = $props();

  let url = $state('');
  let paste = $state('');
  let pasting = $state(false);
  let busy: 'link' | 'text' | null = $state(null);
  let problem: { how: 'link' | 'text'; text: string } | null = $state(null); // shown under the form that failed
  let closed = false; // closing the sheet while a page is still being read cancels it: the recipe isn't pushed in afterwards
  $effect(() => () => (closed = true));

  async function read(how: 'link' | 'text') {
    const text = (how === 'link' ? url : paste).trim();
    if (!text || busy) return;
    busy = how;
    problem = null;
    try {
      const rv = how === 'link' ? await api.importUrl(text) : await api.importText(text);
      if (!closed) onreview(rv);
    } catch (e) {
      problem = { how, text: String(e) };
    }
    busy = null;
  }
</script>

<Dialog title={tx('New Recipe')} {onclose}>
  <form class="opt" onsubmit={(e) => { e.preventDefault(); read('link'); }}>
    <label class="label" for="new-link">{tx('Import from a web link')}</label>
    <div class="row">
      <input id="new-link" inputmode="url" bind:value={url} placeholder={tx('https://…')} aria-label={tx('Recipe web address')} autocomplete="off" spellcheck="false" />
      <button class="btn primary" disabled={!url.trim() || !!busy}>{busy === 'link' ? tx('Reading…') : tx('Import')}</button>
    </div>
    <p class="fine">{tx('Recipe sites, food blogs and Substack posts.')}</p>
    {#if problem?.how === 'link'}<p class="fine warn" role="alert">{problem.text}</p>{/if}
  </form>

  {#if pasting}
    <form class="opt" onsubmit={(e) => { e.preventDefault(); read('text'); }} transition:slide={{ duration: 180 }}>
      <label class="label" for="new-paste">{tx('Paste a recipe')}</label>
      <textarea id="new-paste" rows="5" bind:value={paste} placeholder={tx('Title on the first line, then Ingredients and Directions.')}></textarea>
      <p class="fine">{tx('Copied from Instagram, TikTok, YouTube, a message or a note.')}</p>
      {#if problem?.how === 'text'}<p class="fine warn" role="alert">{problem.text}</p>{/if}
      <div class="right"><button class="btn primary" disabled={!paste.trim() || !!busy}>{busy === 'text' ? tx('Reading…') : tx('Read Pasted Recipe')}</button></div>
    </form>
  {:else}
    <button type="button" class="more" onclick={() => (pasting = true)}>{tx('Paste a recipe instead')}</button>
  {/if}

  {#snippet actions()}
    <!-- focus starts here, not on the link field: that would raise the keyboard over the sheet before anyone chose to type -->
    <!-- svelte-ignore a11y_autofocus -->
    <button class="btn" autofocus onclick={onwrite}>{tx('Write It Yourself')}</button>
  {/snippet}
</Dialog>

<style>
  .opt { display: flex; flex-direction: column; gap: 8px; }
  .label { font-size: 0.9375rem; font-weight: var(--w-semi); color: var(--ink); }
  .row { display: flex; gap: 8px; }
  .row :global(input) { flex: 1; min-width: 0; min-height: 44px; }
  .row :global(.btn) { min-height: 44px; }
  textarea {
    width: 100%;
    min-height: 110px;
    padding: 10px;
    border: 0;
    border-radius: 9px;
    resize: vertical;
    background: var(--well);
    box-shadow: inset 0 0 0 1px var(--rule);
    color: var(--ink);
    font: inherit;
    font-size: 0.875rem;
    outline: none;
    -webkit-user-select: text;
    user-select: text;
  }
  textarea:focus { box-shadow: 0 0 0 3px var(--focus), inset 0 0 0 1px var(--accent); }
  .right { display: flex; justify-content: flex-end; }
  .right :global(.btn) { min-height: 44px; }
  .more { align-self: flex-start; min-height: 44px; padding: 0; font-size: 0.9375rem; font-weight: var(--w-med); color: var(--accent-text); }
  .more:hover { text-decoration: underline; }
</style>
