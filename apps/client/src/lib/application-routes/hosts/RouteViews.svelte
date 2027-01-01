<script lang="ts">
  import type { DomainsStore } from '../domains/store.svelte';
  import type { RoutesStore } from '../store.svelte';
  import { VIEW_TITLES, inView, type RouteView } from './views';

  const { store, dns }: { store: RoutesStore; dns?: DomainsStore } = $props();
  const views = $derived((Object.keys(VIEW_TITLES) as RouteView[]).filter((view) => view !== 'domains' || dns !== undefined));

  function count(view: RouteView): number | null {
    if (view === 'domains') return dns?.status === 'ready' && dns.accounts.length > 0 && !dns.stopped ? dns.domains.length : null;
    return store.status === 'ready' ? inView(store.routes, view).length : null;
  }
</script>

<div class="views" role="group" aria-label="Lists of Routes">
  {#each views as view (view)}
    {@const held = count(view)}
    <button type="button" tabindex="0" aria-pressed={store.view === view} onclick={() => { store.show(view); if (dns) dns.zone = null; }}>
      {VIEW_TITLES[view]}
      {#if held !== null}<span class="count">{held}</span>{/if}
      {#if view === 'domains' && dns?.stopped}<span class="stopped" title="A DNS account needs you"></span>{/if}
    </button>
  {/each}
</div>

<style>
  .views { display: flex; flex-wrap: wrap; gap: var(--space-1); }

  button {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    min-block-size: calc(var(--control-md) + var(--space-1));
    padding-inline: var(--space-3);
    border: 0;
    border-radius: var(--radius-control);
    background: none;
    color: var(--text-secondary);
    font: inherit;
    white-space: nowrap;
    cursor: pointer;
  }

  button:hover { background: var(--surface-hover); }
  button[aria-pressed='true'] { background: var(--surface-selected); color: var(--text); font-weight: var(--weight-medium); }
  button:focus-visible { outline: var(--border-focus) solid var(--focus-ring); outline-offset: calc(var(--border-focus) * -1); }
  .count { color: var(--text-secondary); font-size: var(--text-sm); font-weight: var(--weight-regular); }
  .stopped { inline-size: var(--space-2); aspect-ratio: 1; border-radius: var(--radius-pill); background: var(--status-degraded); }

  @media (max-width: 767.98px) {
    .views { flex-wrap: nowrap; overflow-x: auto; min-inline-size: 0; }
    button { min-block-size: var(--target-min-touch); }
  }
</style>
