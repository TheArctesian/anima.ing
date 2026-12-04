<script lang="ts">
  import { resolve } from '$app/paths';
  import Icon from '$lib/icons/Icon.svelte';
  import type { IndexEntry } from '$lib/page/contents/PageIndex.svelte';
  import { matchingSections } from './search';

  const { entries, current, onselect }: {
    entries: readonly IndexEntry[];
    current: string;
    onselect: (id: string) => void;
  } = $props();
  let query = $state('');
  let collapsed = $state<readonly string[]>([]);
  const matches = $derived(matchingSections(entries, query));
  const groups = $derived([...new Set(matches.map((entry) => entry.group ?? 'Settings'))]);
  function toggle(group: string): void {
    collapsed = collapsed.includes(group) ? collapsed.filter((value) => value !== group) : [...collapsed, group];
  }
</script>

<nav aria-label="Settings sections">
  <label for="settings-search">Search settings</label>
  <div class="search">
    <Icon name="carbon:search" size="sm" />
    <input id="settings-search" type="search" placeholder="Search settings…" bind:value={query} />
  </div>
  {#if matches.length === 0}<p role="status">No settings match “{query}”.</p>{/if}
  {#each groups as group (group)}
    <div class="group">
      <button type="button" class="group-title" aria-expanded={query.trim() !== '' || !collapsed.includes(group)} onclick={() => toggle(group)}>
        {group}<Icon name={collapsed.includes(group) && query.trim() === '' ? 'carbon:chevron-right' : 'carbon:chevron-down'} size="sm" />
      </button>
      {#if query.trim() !== '' || !collapsed.includes(group)}
        {#each matches.filter((entry) => (entry.group ?? 'Settings') === group) as entry (entry.id)}
          <a href={entry.href === undefined ? `#${entry.id}` : resolve(entry.href)} aria-current={current === entry.id ? 'page' : undefined}
            onclick={(event) => { if (entry.href === undefined) { event.preventDefault(); onselect(entry.id); } }}>
            <Icon name={entry.icon} size="sm" />{entry.title}
          </a>
        {/each}
      {/if}
    </div>
  {/each}
</nav>

<style>
  nav { position: sticky; inset-block-start: var(--space-6); min-inline-size: 0; max-block-size: calc(100dvh - var(--space-12)); overflow-y: auto; }
  label { display: block; margin-block-end: var(--space-2); font-size: var(--text-sm); color: var(--text-secondary); }
  .search { display: flex; align-items: center; gap: var(--space-2); padding-inline: var(--space-2); border: var(--border-thin) solid var(--border-strong); border-radius: var(--radius-md); background: var(--surface-base); }
  input { min-inline-size: 0; inline-size: 100%; min-block-size: var(--target-min-touch); padding: 0; border: 0; background: transparent; color: var(--text); font: inherit; font-size: var(--text-sm); }
  .search:focus-within { outline: var(--border-focus) solid var(--focus-ring); }
  input:focus { outline: none; }
  .group { margin-block-start: var(--space-3); }
  .group-title { display: flex; align-items: center; justify-content: space-between; inline-size: 100%; min-block-size: var(--target-min-touch); padding: var(--space-2); border: 0; background: transparent; color: var(--text-secondary); font: inherit; font-size: var(--text-sm); cursor: pointer; }
  a { display: flex; align-items: center; gap: var(--space-2); min-block-size: var(--target-min-touch); padding-inline: var(--space-2); border-radius: var(--radius-md); color: var(--text-secondary); font-size: var(--text-sm); text-decoration: none; }
  a:hover, a[aria-current='page'] { background: var(--surface-hover); color: var(--text); }
  a:focus-visible, button:focus-visible { outline: var(--border-focus) solid var(--focus-ring); outline-offset: calc(-1 * var(--border-focus)); }
  p { font-size: var(--text-sm); color: var(--text-secondary); }
  @media (max-width: 1100.98px) {
    nav { position: static; max-block-size: 40dvh; }
  }
</style>
