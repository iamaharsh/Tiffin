<script lang="ts">
  import { tx, txm } from './i18n.svelte';
  import Icon from './Icon.svelte';
  import type { Section } from './api';

  // The phone's main tabs; everything else (and the library views and Settings) is behind More, the sheet that rises from this bar.
  // Only a tap opens it: a swipe is no user gesture to Android, so the back guards (lib/back.ts) pushed after one are skipped and back would leave the app.
  let { section, onsection, onmore }: { section: Section; onsection: (s: Section) => void; onmore: () => void } = $props();

  const tabs: [Section, string, string][] = [
    ['home', txm('Home'), 'home'],
    ['diary', txm('Diary'), 'list'],
    ['recipes', txm('Recipes'), 'book'],
    ['groceries', txm('Groceries'), 'cart'],
  ];
  const onMore = $derived(!tabs.some(([id]) => id === section));
</script>

<nav class="bottom" aria-label={tx('Main tabs')}>
  {#each tabs as [id, name, icon] (id)}
    <button class:on={section === id} aria-current={section === id ? 'page' : undefined} onclick={() => onsection(id)}>
      <Icon name={icon} size={22} /><span>{tx(name)}</span>
    </button>
  {/each}
  <button class:on={onMore} onclick={onmore}><Icon name="grid" size={22} /><span>{tx('More')}</span></button>
</nav>

<style>
  .bottom {
    display: none;
    flex: none;
    background: var(--sidebar);
    border-top: 1px solid var(--rule);
    padding: 0 env(safe-area-inset-right) env(safe-area-inset-bottom) env(safe-area-inset-left);
  }
  @media (max-width: 720px) { .bottom { display: flex; } :global(html.typing) .bottom { display: none; } }
  button {
    flex: 1;
    min-width: 0;
    min-height: 56px;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 3px;
    font-size: min(0.75rem, 3.4vw); /* labels grow with the text size, but stop before five of them collide (as native tab bars do) */
    font-weight: var(--w-semi);
    color: var(--ink-2);
  }
  button.on { color: var(--accent-text); }
  button:active { background: var(--sidebar-hover); }
</style>
