<script lang="ts">
  import { resolve } from '$app/paths';
  import Icon from '$lib/icons/Icon.svelte';
  import type { IndexEntry } from '$lib/page/contents/PageIndex.svelte';
  import { matchingSections } from './search';

  const { entries, current, onselect, query }: {
    entries: readonly IndexEntry[];
    current: string;
    onselect: (id: string) => void;
    /** What the search field of the page holds (SET-004). */
    query: string;
  } = $props();
  let collapsed = $state<readonly string[]>([]);
  // An entry that only points to another page (Routes, now in Hosting: H47) shows when a search finds it, not in the list,
  // unless it is `listed` (Logs on a phone, MOB-013).
  const matches = $derived(matchingSections(entries, query).filter((entry) => query.trim() !== '' || entry.href === undefined || entry.listed === true));
  const groups = $derived([...new Set(matches.map((entry) => entry.group ?? 'Settings'))]);
  let compact = $state(false);

  // Entries can arrive after the selected link. Re-measure on list changes and when fonts or layout resize.
  function observeLayout(strip: HTMLElement): (() => void) | undefined {
    const nav = strip.closest('nav');
    if (!nav || typeof ResizeObserver === 'undefined') return;
    // Where this code last put the row, and for which link. A different place means that the person moved the row.
    let placed: { link: Element; left: number } | undefined;
    const observer = new ResizeObserver(() => {
      compact = getComputedStyle(strip).display === 'flex';
      // A focused chip can wrap and resize. Keep keyboard focus in view until a section is chosen.
      const selected = strip.querySelector('[aria-current="page"]');
      const link = compact ? strip.querySelector('a:focus-visible') ?? selected : selected;
      if (!link) return;
      const item = link.getBoundingClientRect();
      // Scroll only the navigation so the selected panel stays in place.
      if (compact) {
        // A chip that changes its size, as when its font comes late, must not take the row from under a finger.
        if (placed?.link === link && Math.abs(strip.scrollLeft - Math.min(placed.left, strip.scrollWidth - strip.clientWidth)) > 1) return;
        const row = strip.getBoundingClientRect();
        strip.scrollLeft += item.left - row.left + (item.width - row.width) / 2;
        placed = { link, left: strip.scrollLeft };
      } else {
        placed = undefined;
        const panel = nav.getBoundingClientRect();
        if (item.top < panel.top) nav.scrollTop += item.top - panel.top;
        else if (item.bottom > panel.bottom) nav.scrollTop += item.bottom - panel.bottom;
      }
    });
    function measure(): void {
      observer.disconnect();
      observer.observe(strip);
      if (nav) observer.observe(nav);
      for (const link of strip.querySelectorAll('a')) observer.observe(link);
    }
    measure();
    strip.addEventListener('focusin', measure);
    const changes = new MutationObserver(measure);
    changes.observe(strip, { childList: true, subtree: true, attributeFilter: ['aria-current'] });
    return () => {
      strip.removeEventListener('focusin', measure);
      observer.disconnect();
      changes.disconnect();
    };
  }

  function toggle(group: string): void {
    collapsed = collapsed.includes(group) ? collapsed.filter((value) => value !== group) : [...collapsed, group];
  }
</script>

<nav aria-label="Settings sections">
  {#if matches.length === 0}<p role="status">No settings match “{query}”.</p>{/if}
  <div class="groups" {@attach observeLayout}>
  {#each groups as group (group)}
    <div class="group">
      <button type="button" class="group-title" aria-expanded={query.trim() !== '' || !collapsed.includes(group)} onclick={() => toggle(group)}>
        {group}<Icon name={collapsed.includes(group) && query.trim() === '' ? 'carbon:chevron-right' : 'carbon:chevron-down'} size="sm" />
      </button>
      {#if compact || query.trim() !== '' || !collapsed.includes(group)}
        {#each matches.filter((entry) => (entry.group ?? 'Settings') === group) as entry (entry.id)}
          <a href={entry.href === undefined ? `#${entry.id}` : resolve(entry.href)} aria-current={current === entry.id ? 'page' : undefined}
            onclick={(event) => { if (entry.href === undefined) { event.preventDefault(); onselect(entry.id); } }}>
            <Icon name={entry.icon} size="sm" />{entry.title}
          </a>
        {/each}
      {/if}
    </div>
  {/each}
  </div>
</nav>

<style>
  nav { position: sticky; inset-block-start: var(--space-6); min-inline-size: 0; max-block-size: calc(100dvh - var(--space-12)); overflow-y: auto; }
  .group + .group { margin-block-start: var(--space-4); }
  .group-title { display: flex; align-items: center; justify-content: space-between; inline-size: 100%; min-block-size: var(--control-sm); padding: 0 var(--space-2); border: 0; background: transparent; color: var(--text-tertiary); font: inherit; font-size: var(--text-sm); cursor: pointer; }
  a { display: flex; align-items: center; gap: var(--space-2); min-block-size: var(--control-md); padding-inline: var(--space-2); border-radius: var(--radius-control); color: var(--text-secondary); font-size: var(--text-sm); text-decoration: none; transition: background-color var(--duration-fast) var(--ease-enter); }
  a[aria-current='page'] { background: var(--accent-tint); color: var(--accent); font-weight: var(--weight-medium); }
  a:hover:not([aria-current]) { background: var(--surface-hover); color: var(--text); }
  a:focus-visible, button:focus-visible { outline: var(--border-focus) solid var(--focus-ring); outline-offset: calc(-1 * var(--border-focus)); }
  p { font-size: var(--text-sm); color: var(--text-secondary); }
  /* A finger needs the touch size (UI-013); a pointer gets the denser list. */
  @media (pointer: coarse) {
    .group-title, a { min-block-size: var(--target-min-touch); }
  }
  /* Narrow, the sections are one row of chips that scrolls sideways, closed off from the section below by a line. */
  @container settings (max-inline-size: 600px) {
    nav { position: static; max-block-size: none; overflow: visible; padding-block-end: min(var(--space-3), 12px); border-block-end: var(--border-thin) solid var(--border-subtle); }
    .groups {
      --edge: min(var(--space-2), 8px);
      --icon-sm: min(1rem, 24px);

      display: flex;
      align-items: center;
      gap: var(--edge);
      overflow-x: auto;
      scrollbar-width: none;
      mask-image: linear-gradient(to right, transparent, var(--text) var(--edge), var(--text) calc(100% - var(--edge)), transparent);
    }

    .groups::before, .groups::after { content: ''; flex: none; }
    .group { display: contents; }
    .group-title { display: none; }

    /* Allow selected and keyboard-focused labels to wrap clear of the fades. Offscreen links stay on one line. */
    a {
      flex: none;
      box-sizing: border-box;
      gap: var(--edge);
      min-block-size: var(--target-min-touch);
      padding-inline: min(var(--space-3), 10px);
      border: var(--border-thin) solid var(--border-subtle);
      border-radius: min(var(--radius-pill), 24px);
    }

    a[aria-current='page'], a:focus-visible {
      max-inline-size: calc(100% - 2 * var(--edge));
      overflow-wrap: anywhere;
    }

    a[aria-current='page'] { border-color: var(--accent); background: var(--accent-tint); }
  }
</style>
