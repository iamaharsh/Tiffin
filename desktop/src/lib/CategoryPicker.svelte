<script lang="ts">
  import { tx } from './i18n.svelte';
  // Pick categories without a wall of chips: the chosen ones show as chips (tap to remove) and a search box lists the rest, all of them
  // while it is empty. The list opens under the box, in the page, so no sheet or scrolling area can cut it off.
  import type { Category } from './api';
  import * as api from './api';
  import Icon from './Icon.svelte';

  let { categories, value = $bindable() }: { categories: Category[]; value: string[] } = $props();

  const uid = $props.id();
  const shown = (path: string) => path.split('/').join(' › ');
  const colour = (path: string) => api.labelVar(categories.find((c) => c.path === path.split('/')[0])?.label ?? null);

  let q = $state('');
  let open = $state(false);
  let active = $state(0);
  let root: HTMLElement | undefined = $state();
  let list: HTMLElement | undefined = $state();

  const hits = $derived.by(() => {
    const words = q.toLowerCase().split(/\s+/).filter(Boolean);
    return categories.filter((c) => { const t = shown(c.path).toLowerCase(); return words.every((w) => t.includes(w)); });
  });
  $effect(() => { hits; active = 0; });
  // opening brings the box and its list into view (on a phone the keyboard has just taken half the screen)
  $effect(() => { if (open) requestAnimationFrame(() => root?.scrollIntoView({ block: 'nearest' })); });
  // keyboard moves keep the highlighted row inside the list (scrollIntoView could scroll the whole page too)
  $effect(() => {
    const row = open ? (list?.children[active] as HTMLElement | undefined) : undefined;
    if (!row || !list) return;
    if (row.offsetTop < list.scrollTop) list.scrollTop = row.offsetTop;
    else if (row.offsetTop + row.offsetHeight > list.scrollTop + list.clientHeight) list.scrollTop = row.offsetTop + row.offsetHeight - list.clientHeight;
  });

  function toggle(path: string) {
    value = value.includes(path) ? value.filter((p) => p !== path) : [...value, path];
    q = '';
  }
  function keys(e: KeyboardEvent) {
    if (e.key === 'Enter') {
      e.preventDefault(); // a form around the box must not save
      if (open && hits[active]) toggle(hits[active].path);
      else open = true;
    } else if (e.key === 'ArrowDown') {
      e.preventDefault();
      if (open) active = Math.min(active + 1, hits.length - 1);
      else open = true;
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      active = Math.max(active - 1, 0);
    } else if (e.key === 'Escape' && open) {
      e.preventDefault();
      e.stopPropagation(); // closes the list, not the editor around it
      open = false;
    }
  }
</script>

<div class="picker" bind:this={root} onfocusout={(e) => { if (!root?.contains(e.relatedTarget as Node | null)) open = false; }}>
  {#if value.length}
    <div class="chosen">
      {#each value as p (p)}
        <button type="button" class="chip" style:--l={colour(p)} aria-label={tx('Remove {shown}', { shown: shown(p) })} onclick={() => toggle(p)}>
          {shown(p)}<Icon name="close" size={12} />
        </button>
      {/each}
    </div>
  {/if}
  <div class="box">
    <Icon name="search" size={16} />
    <input
      role="combobox"
      aria-expanded={open}
      aria-controls="{uid}-list"
      aria-autocomplete="list"
      aria-activedescendant={open && hits[active] ? `${uid}-${active}` : undefined}
      aria-label={tx('Search categories')}
      placeholder={tx('Search categories')}
      autocomplete="off"
      spellcheck="false"
      enterkeyhint="done"
      bind:value={q}
      onfocus={() => (open = true)}
      onclick={() => (open = true)}
      oninput={() => (open = true)}
      onkeydown={keys}
    />
    <button type="button" class="toggle" class:open aria-label={open ? tx('Hide the category list') : tx('Show all categories')} tabindex="-1" onclick={() => (open = !open)}>
      <Icon name="chevron" size={14} />
    </button>
  </div>
  {#if open}
    <ul id="{uid}-list" class="list" role="listbox" aria-multiselectable="true" aria-label={tx('Categories')} bind:this={list}>
      {#each hits as c, i (c.path)}
        {@const on = value.includes(c.path)}
        <!-- the list keeps the search box focused while a row is pressed, or the box would lose focus and close it first -->
        <li
          id="{uid}-{i}"
          role="option"
          aria-selected={on}
          class:on
          class:cur={i === active}
          style:--l={colour(c.path)}
          onpointerdown={(e) => e.preventDefault()}
          onmousedown={(e) => e.preventDefault()}
          onclick={() => toggle(c.path)}
          onkeydown={() => {}}
        >
          <span class="tick"><Icon name="check" size={12} /></span>{shown(c.path)}
        </li>
      {:else}
        <li class="none">{tx('Nothing called “{trim}”.', { trim: q.trim() })}</li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .picker { display: flex; flex-direction: column; gap: 10px; min-width: 0; }
  .chosen { display: flex; flex-wrap: wrap; gap: 6px; }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
    padding-block: 0 0; padding-inline: 12px 10px;
    border-radius: 16px;
    font-size: 0.84375rem;
    font-weight: var(--w-med);
    background: color-mix(in srgb, var(--l) 14%, var(--card));
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--l) 45%, transparent);
    transition: transform 100ms var(--ease-out);
  }
  .chip :global(svg) { color: var(--ink-3); }
  .chip:hover :global(svg) { color: var(--ink); }
  .chip:active { transform: scale(0.96); }

  .box {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 44px;
    padding-block: 0 0; padding-inline: 12px 4px;
    border-radius: 12px;
    color: var(--ink-3);
    background: var(--well);
    box-shadow: inset 0 0 0 1px var(--rule);
  }
  .box:focus-within { background: var(--card); box-shadow: 0 0 0 3px var(--focus), inset 0 0 0 1px var(--accent); }
  input { flex: 1; min-width: 0; min-height: 40px; padding: 0; border: 0; border-radius: 0; background: transparent; box-shadow: none; color: var(--ink); font: inherit; outline: none; }
  input::placeholder { color: var(--ink-3); }
  .toggle { display: grid; place-items: center; width: 40px; height: 40px; border-radius: 10px; color: var(--ink-3); }
  .toggle :global(svg) { transform: rotate(90deg); transition: transform 160ms var(--ease-out); }
  .toggle.open :global(svg) { transform: rotate(-90deg); }
  .toggle:hover { color: var(--ink); }

  .list {
    position: relative; /* the rows' offsetTop is measured from here, for keeping the highlighted row in view */
    list-style: none;
    margin: 0;
    padding: 4px;
    max-height: min(40dvh, 280px);
    overflow-y: auto;
    overscroll-behavior: contain;
    border-radius: 12px;
    background: var(--card);
    box-shadow: inset 0 0 0 1px var(--rule), var(--shadow-card);
  }
  li[role='option'] { display: flex; align-items: center; gap: 10px; min-height: 42px; padding: 0 10px; border-radius: 8px; font-size: 0.9375rem; cursor: default; }
  li.cur { background: var(--well); }
  li.on { font-weight: var(--w-semi); }
  .tick { display: grid; place-items: center; flex: none; width: 18px; height: 18px; border-radius: 50%; color: transparent; box-shadow: inset 0 0 0 1.5px var(--l); }
  li.on .tick { background: var(--l); color: #fff; }
  .tick :global(svg) { stroke-width: 2.6; }
  .none { padding: 12px 10px; color: var(--ink-3); }

  @media (prefers-reduced-motion: reduce) { .toggle :global(svg), .chip { transition: none; } }
</style>
