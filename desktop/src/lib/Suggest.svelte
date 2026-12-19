<script lang="ts">
  import { tx } from './i18n.svelte';
  import * as api from './api';

  // One or two completions under a box where a food or an item is typed ("2 cups mi" -> "2 cups milk"). The box stays a
  // plain input: this makes it a combobox. Down and Up pick a suggestion, Enter takes it (with none picked, Enter does
  // what the box always did), Esc closes the list only, a click takes one. In a textarea (`lines`) the caret's line is
  // completed and the other lines are kept.
  let { input, value, onpick, lines = false, source = api.suggestItems }: {
    input: HTMLInputElement | HTMLTextAreaElement | undefined;
    value: string;
    /** the box's whole new value */
    onpick: (value: string) => void;
    lines?: boolean;
    /** where completions come from: food and item names unless told otherwise */
    source?: (text: string) => Promise<string[]>;
  } = $props();

  const id = $props.id();
  let items: string[] = $state([]);
  let active = $state(-1);
  let open = $state(false);
  let seq = 0;

  /** what is being completed: the whole value, or the caret's line */
  function part(): { text: string; from: number; to: number } {
    if (!lines || !input) return { text: value, from: 0, to: value.length };
    const at = input.selectionStart ?? value.length;
    const from = value.lastIndexOf('\n', at - 1) + 1;
    const end = value.indexOf('\n', at);
    const to = end < 0 ? value.length : end;
    return { text: value.slice(from, to), from, to };
  }

  async function look() {
    const mine = ++seq; // a slower older answer never replaces a newer one
    const p = part();
    if (p.text.trim().length < 2) { items = []; return; }
    try {
      const found = await source(p.text);
      if (mine !== seq) return;
      items = found;
      active = -1;
      open = found.length > 0;
    } catch {
      /* suggestions are optional: the box works the same without them */
    }
  }

  function pick(i: number) {
    const p = part();
    const s = items[i];
    if (s == null) return;
    const next = value.slice(0, p.from) + s + value.slice(p.to);
    onpick(next);
    open = false;
    items = [];
    const caret = p.from + s.length;
    queueMicrotask(() => { input?.focus(); input?.setSelectionRange(caret, caret); });
  }

  function keys(e: KeyboardEvent) {
    if (!open || !items.length || e.isComposing) return;
    if (e.key === 'ArrowDown') active = (active + 1) % items.length;
    else if (e.key === 'ArrowUp') active = active <= 0 ? items.length - 1 : active - 1;
    else if (e.key === 'Enter' && active >= 0) pick(active);
    else if (e.key === 'Escape') open = false;
    else return;
    e.preventDefault();
    e.stopImmediatePropagation();
  }

  // The box becomes the combobox; capture-phase keys run before the box's own handlers (Enter to add, Esc to close).
  $effect(() => {
    const el: HTMLElement | undefined = input;
    if (!el) return;
    el.setAttribute('role', 'combobox');
    el.setAttribute('aria-autocomplete', 'list');
    el.setAttribute('aria-controls', id);
    const typed = () => look();
    // a box that loses focus because its page is being torn down: close after the teardown, never during it
    const closed = () => queueMicrotask(() => (open = false));
    el.addEventListener('input', typed);
    el.addEventListener('keydown', keys, true);
    el.addEventListener('blur', closed);
    return () => {
      el.removeEventListener('input', typed);
      el.removeEventListener('keydown', keys, true);
      el.removeEventListener('blur', closed);
      for (const a of ['role', 'aria-autocomplete', 'aria-controls', 'aria-expanded', 'aria-activedescendant']) el.removeAttribute(a);
    };
  });
  $effect(() => {
    if (!input) return;
    input.setAttribute('aria-expanded', String(open && items.length > 0));
    if (open && active >= 0) input.setAttribute('aria-activedescendant', `${id}-${active}`);
    else input.removeAttribute('aria-activedescendant');
  });
</script>

{#if open && items.length}
  <ul class="suggest" role="listbox" {id} aria-label={tx('Suggestions')}>
    {#each items as s, i (s)}
      <!-- the box keeps focus (pointerdown, not click), so the list is still there when the press lands -->
      <li role="option" id="{id}-{i}" aria-selected={i === active} class:active={i === active} onpointerdown={(e) => { e.preventDefault(); pick(i); }}>{s}</li>
    {/each}
  </ul>
{/if}

<style>
  .suggest { list-style: none; margin: 4px 0 0; padding: 4px; border-radius: 10px; background: var(--card); box-shadow: var(--shadow-float); }
  li { padding: 6px 10px; border-radius: 7px; color: var(--ink); cursor: pointer; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; user-select: none; }
  li:hover { background: var(--sidebar-hover); }
  li.active { background: var(--accent); color: #fff; }
  @media (pointer: coarse) { li { min-height: 44px; display: flex; align-items: center; } }
</style>
