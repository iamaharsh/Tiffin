<script lang="ts" module>
  export type MenuItem = { label: string; icon?: string; run: () => void; danger?: boolean; disabled?: boolean; checked?: boolean } | 'sep'; // checked given: one of a set of choices

  /** Where a right-click's menu opens, and the browser's own menu kept away. The keyboard's menu key reports 0,0: then
   *  the menu opens under the element. Nested targets only get the innermost menu. Null on selected text inside the
   *  element: that right-click is the browser's Copy menu, so the caller opens nothing. */
  export function menuAt(e: MouseEvent): { x: number; y: number } | null {
    const sel = getSelection();
    if (sel && !sel.isCollapsed && sel.toString().trim() && (e.currentTarget as Node).contains(sel.anchorNode)) return null;
    e.preventDefault();
    e.stopPropagation();
    if (e.clientX === 0 && e.clientY === 0) {
      const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
      return { x: r.left + 24, y: r.top + Math.min(r.height, 40) };
    }
    return { x: e.clientX, y: e.clientY };
  }
</script>

<script lang="ts">
  import Icon from './Icon.svelte';
  import { pushLayer } from './back';

  // A context menu at a point (right-click) or under a button. Arrow keys move, Enter picks,
  // Esc or a click elsewhere closes (so does the phone's back key); focus returns to where it was.
  let { x, y, items, onclose }: { x: number; y: number; items: MenuItem[]; onclose: () => void } = $props();

  let el: HTMLDivElement;
  let pos = $state({ left: 0, top: 0 });
  const opener = document.activeElement as HTMLElement | null;
  $effect(() => pushLayer(() => onclose()));

  $effect(() => {
    // keep it inside the window
    const r = el.getBoundingClientRect();
    pos = { left: Math.min(x, innerWidth - r.width - 8), top: y + r.height > innerHeight - 8 ? Math.max(8, y - r.height) : y };
    (el.querySelector<HTMLButtonElement>('[aria-checked="true"]') ?? buttons()[0])?.focus();
    return () => opener?.focus();
  });

  const buttons = () => [...el.querySelectorAll<HTMLButtonElement>('button:not(:disabled)')];
  function keys(e: KeyboardEvent) {
    const b = buttons();
    const i = b.indexOf(document.activeElement as HTMLButtonElement);
    if (e.key === 'ArrowDown') b[(i + 1) % b.length]?.focus();
    else if (e.key === 'ArrowUp') b[(i - 1 + b.length) % b.length]?.focus();
    else if (e.key === 'Escape' || e.key === 'Tab') onclose();
    else return;
    e.preventDefault();
    e.stopPropagation();
  }
  function pick(it: Exclude<MenuItem, 'sep'>) {
    onclose();
    it.run();
  }
</script>

<svelte:window onpointerdown={(e) => { if (!el.contains(e.target as Node)) onclose(); }} onblur={onclose} onresize={onclose} />

<div class="menu" role="menu" tabindex="-1" bind:this={el} style:left="{pos.left}px" style:top="{pos.top}px" onkeydown={keys}>
  {#each items as it}
    {#if it === 'sep'}
      <hr />
    {:else}
      <button role={it.checked === undefined ? 'menuitem' : 'menuitemradio'} aria-checked={it.checked} class:danger={it.danger} disabled={it.disabled} onclick={() => pick(it)}>
        <span class="ic">{#if it.checked}<Icon name="check" size={15} />{:else if it.icon}<Icon name={it.icon} size={15} />{/if}</span>{it.label}
      </button>
    {/if}
  {/each}
</div>

<style>
  .menu {
    position: fixed;
    z-index: 50;
    min-width: 210px;
    padding: 5px;
    border-radius: 11px;
    background: color-mix(in srgb, var(--card) 88%, transparent);
    backdrop-filter: blur(24px) saturate(180%);
    box-shadow: var(--shadow-float), inset 0 0 0 1px var(--rule);
    transform-origin: top left;
    animation: menu-in 140ms var(--ease-out);
    outline: none;
  }
  @keyframes menu-in { from { opacity: 0; transform: scale(0.96); } }
  button {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    min-height: 28px;
    padding-block: 0 0; padding-inline: 6px 10px;
    border-radius: 6px;
    font-size: 0.84375rem;
    text-align: start;
    outline: none;
  }
  @media (pointer: coarse) { button { min-height: 44px; } } /* a finger, not a pointer: the phone's tab menu opens from a long press */
  button:hover:not(:disabled), button:focus-visible { background: var(--accent); color: #fff; }
  button:disabled { color: var(--ink-3); }
  .danger { color: var(--heart); }
  .danger:hover, .danger:focus-visible { background: var(--heart) !important; color: var(--on-heart) !important; }
  .ic { display: grid; place-items: center; width: 18px; color: inherit; opacity: 0.85; }
  hr { margin: 4px 6px; border: 0; border-top: 1px solid var(--rule); }
</style>
