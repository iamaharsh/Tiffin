<script lang="ts">
  import { tx } from './i18n.svelte';
  import type { Snippet } from 'svelte';
  import Icon from './Icon.svelte';
  import { pushLayer } from './back';

  // A sheet over the window: the browser's own modal <dialog>, so focus stays inside, Esc
  // closes it and the page behind can't be clicked. Four ways out, all `onclose`: the X in the corner, a tap outside, Esc, and the
  // phone's back key (back.ts).
  /** `oncancel` is what Esc does when that differs from clicking outside (the Add Food dialog undoes typed text first) */
  /** `closable` false is a sheet that has to be answered: no X (its `onclose` does nothing, so the other three don't leave it either) */
  let { title, onclose, oncancel, children, actions, wide = false, large = false, closable = true }: { title: string; onclose: () => void; oncancel?: () => void; children: Snippet; actions: Snippet; wide?: boolean; large?: boolean; closable?: boolean } = $props();

  let el: HTMLDialogElement;
  $effect(() => {
    el.showModal();
    // `onclose` is read when back is pressed, not here: Log Weight swaps it after a save, and reading it here would reopen the sheet
    const unlayer = pushLayer(() => onclose());
    return () => { unlayer(); el.close(); };
  });
</script>

<dialog
  bind:this={el}
  class:wide
  class:large
  aria-label={title}
  oncancel={(e) => { e.preventDefault(); (oncancel ?? onclose)(); }}
  onclick={(e) => { if (e.target === el) onclose(); }}
>
  <div class="sheet" class:closable>
    <h2>{title}</h2>
    <div class="body">{@render children()}</div>
    <div class="actions">{@render actions()}</div>
    <!-- last in the order, so opening the sheet still focuses its first field, not this -->
    {#if closable}<button type="button" class="x" aria-label={tx('Close')} onclick={() => onclose()}><Icon name="close" size={20} /></button>{/if}
  </div>
</dialog>

<style>
  dialog {
    width: min(440px, calc(100vw - 32px));
    max-height: calc(100dvh - 48px);
    padding: 0;
    border: 0;
    border-radius: 16px;
    background: var(--card);
    color: var(--ink);
    box-shadow: var(--shadow-float), inset 0 0 0 1px var(--rule);
    overscroll-behavior: contain;
    animation: sheet-in 260ms var(--ease-out);
  }
  dialog.wide { width: min(560px, calc(100vw - 32px)); }
  dialog.large { width: min(760px, calc(100vw - 32px)); }
  /* phone: a sheet that nearly fills the width, clear of the notch and gesture bar, and short enough to leave a strip of the page
     above and below it to tap (that is how a tap outside closes it); with the keyboard up or turned sideways there is no room for the strip */
  @media (max-width: 720px) {
    dialog, dialog.wide, dialog.large { width: calc(100vw - 16px); max-height: calc(100dvh - 96px - env(safe-area-inset-top) - env(safe-area-inset-bottom)); }
    .sheet { padding: 18px 16px calc(16px + env(safe-area-inset-bottom)); }
  }
  @media (max-width: 720px) and (max-height: 640px) {
    dialog, dialog.wide, dialog.large { max-height: calc(100dvh - 16px - env(safe-area-inset-top) - env(safe-area-inset-bottom)); }
  }
  dialog::backdrop { background: rgba(20, 14, 8, 0.32); animation: fade-in 200ms ease-out; }
  @keyframes sheet-in { from { opacity: 0; transform: translateY(12px) scale(0.98); } }
  @keyframes fade-in { from { opacity: 0; } }
  /* the sheet takes the dialog's own height limit, so the title and buttons stay put and only the body scrolls */
  .sheet { position: relative; display: flex; flex-direction: column; gap: 14px; max-height: inherit; padding: 22px 24px 20px; }
  h2 { margin: 0; font: var(--w-bold) 1.1875rem/1.25 var(--font-display); letter-spacing: -0.01em; }
  .closable h2 { padding-inline-end: 36px; } /* a long title wraps before it reaches the X */
  /* the X sits in the corner, outside the scrolling body, so it never moves; 44px is a thumb's size on a phone */
  .x { position: absolute; top: 10px; inset-inline-end: 10px; display: grid; place-items: center; width: 36px; height: 36px; border-radius: 50%; color: var(--ink-2); transition: background-color 120ms ease-out, transform 100ms ease-out; }
  .x:hover { background: var(--well); color: var(--ink); }
  .x:active { background: var(--rule); transform: scale(0.94); }
  @media (max-width: 720px), (pointer: coarse) { .x { top: 6px; inset-inline-end: 6px; width: 44px; height: 44px; } .closable h2 { padding-inline-end: 44px; } }
  .body { display: flex; flex-direction: column; gap: 12px; min-height: 0; overflow-y: auto; font-size: 0.875rem; color: var(--ink-2); }
  .actions { display: flex; justify-content: flex-end; gap: 8px; margin-top: 6px; }

  /* fields used inside every sheet (the buttons are global, in app.css) */
  .sheet :global(input:not([type='checkbox'], [type='radio'])), .sheet :global(select) {
    width: 100%;
    min-height: 34px;
    padding: 0 10px;
    border: 0;
    border-radius: 9px;
    background: var(--well);
    box-shadow: inset 0 0 0 1px var(--rule);
    color: var(--ink);
    font: inherit;
    font-size: 0.875rem;
    outline: none;
    -webkit-user-select: text;
    user-select: text;
  }
  .sheet :global(input:focus), .sheet :global(select:focus) { box-shadow: 0 0 0 3px var(--focus), inset 0 0 0 1px var(--accent); }
  .sheet :global(input[type='checkbox']), .sheet :global(input[type='radio']) { accent-color: var(--accent); width: 16px; height: 16px; margin: 0; }
  .sheet :global(.check) { display: flex; align-items: center; gap: 9px; color: var(--ink); }
  .sheet :global(.label) { display: flex; flex-direction: column; gap: 5px; font-size: 0.78125rem; }
  .sheet :global(.fine) { margin: 0; font-size: 0.78125rem; color: var(--ink-3); }
  /* a warning stays a warning inside a sheet: the plain-hint grey above out-ranks a component's own .warn, or ties with it and wins on stylesheet order */
  .sheet :global(.fine.warn) { color: var(--warn); }
</style>
