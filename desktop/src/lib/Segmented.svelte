<script lang="ts" generics="T extends string | number">
  import type { Snippet } from 'svelte';
  import { Spring, prefersReducedMotion } from 'svelte/motion';
  // A Mac-style segmented control: the selected pill slides to the new choice on a spring.
  let {
    options, value, onchange, label, item,
  }: { options: T[]; value: T; onchange: (v: T) => void; label: string; item: Snippet<[T]> } = $props();

  let buttons: HTMLButtonElement[] = $state([]);
  const pill = new Spring({ x: 0, w: 0 }, { stiffness: 0.2, damping: 0.75 });
  let ready = $state(false);

  $effect(() => {
    const b = buttons[options.indexOf(value)];
    if (!b) return;
    const target = { x: b.offsetLeft, w: b.offsetWidth };
    pill.set(target, { instant: !ready || prefersReducedMotion.current });
    ready = true;
  });

  function keys(e: KeyboardEvent) {
    const i = options.indexOf(value);
    const d = e.key === 'ArrowRight' ? 1 : e.key === 'ArrowLeft' ? -1 : 0;
    if (!d) return;
    e.preventDefault();
    const next = options[(i + d + options.length) % options.length];
    onchange(next);
    buttons[options.indexOf(next)]?.focus();
  }
</script>

<div class="seg" role="radiogroup" aria-label={label} tabindex="-1" onkeydown={keys}>
  <span class="pill" class:ready style:transform="translateX({pill.current.x}px)" style:width="{pill.current.w}px"></span>
  {#each options as o, i}
    <button
      bind:this={buttons[i]}
      role="radio"
      aria-checked={o === value}
      tabindex={o === value ? 0 : -1}
      class:sel={o === value}
      onclick={() => onchange(o)}>{@render item(o)}</button
    >
  {/each}
</div>

<style>
  .seg {
    position: relative;
    display: inline-flex;
    padding: 2px;
    border-radius: 9px;
    background: var(--well);
    box-shadow: inset 0 0 0 1px var(--rule);
  }
  .pill {
    position: absolute;
    top: 2px;
    bottom: 2px;
    left: 0;
    border-radius: 7px;
    background: var(--card);
    box-shadow: 0 1px 2px rgba(0, 0, 0, 0.12), 0 0 0 0.5px var(--rule-strong);
    opacity: 0;
  }
  .pill.ready { opacity: 1; }
  button {
    position: relative;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 26px;
    padding: 0 10px;
    border-radius: 7px;
    color: var(--ink-2);
    font-size: 13px;
    transition: color 120ms ease-out;
  }
  button:hover { color: var(--ink); }
  button.sel { color: var(--ink); font-weight: 600; }
  button:active { transform: scale(0.96); }
</style>
