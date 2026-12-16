<script lang="ts">
  import AndroidRows from '../remote/AndroidRows.svelte';
  import type { AndroidHost } from '../remote/inventory.svelte';
  import type { Snippet } from 'svelte';
  import { resolve } from '$app/paths';
  import type { RoutesStore } from '$lib/application-routes/store.svelte';
  import { visibleInstalls } from './inventory';
  import BrandMark from '$lib/brands/BrandMark.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import type { ApplicationRow, PlaceGroup } from '../list';
  import type { HostingStore } from '../store.svelte';
  import ResourceUsage from '../usage/ResourceUsage.svelte';

  let { store, phones, routes, groups, groupHeader, inventoryRow, update, inventoryTable = $bindable() }: {
    store: HostingStore;
    phones: readonly AndroidHost[];
    routes: RoutesStore;
    groups: readonly PlaceGroup[];
    groupHeader: Snippet<[PlaceGroup]>;
    inventoryRow: Snippet<[PlaceGroup, ApplicationRow]>;
    update: (row: ApplicationRow) => string;
    inventoryTable: HTMLTableElement | undefined;
  } = $props();

  // A partial refresh never represents old container observations as current.
  const rows = $derived(groups.filter((group) => group.status === 'ready')
    .flatMap((group) => group.rows.map((row) => ({ group, row })))
    .sort((a, b) => (store.sort.value === 'state' ? Number(b.row.needsYou) - Number(a.row.needsYou) : 0)
      || a.row.name.localeCompare(b.row.name) || a.group.name.localeCompare(b.group.name)
      || a.row.key.localeCompare(b.row.key)));
  const unavailable = $derived(store.places.some((place) =>
    place.olderHub && (store.machine === '' || store.machine === place.id)));
  const summaries = $derived(groups.filter((group) => group.empty || group.status !== 'ready'
    || (store.installs.length > 0 && visibleInstalls(store.installs, store.places, group.id).length > 0)));
</script>

<table bind:this={inventoryTable} tabindex="-1" aria-label="Applications across machines">
  <thead>
    <tr><th scope="col">Application</th><th scope="col">Machine</th><th scope="col">State</th><th scope="col">{phones.length ? 'Route or controls' : 'Route'}</th></tr>
  </thead>
  <AndroidRows {store} {phones} fleet />
  {#each summaries as group (group.id)}
    <tbody>{@render groupHeader(group)}</tbody>
  {/each}
  {#each rows as { group, row } (row.key)}
    {@const open = store.open.includes(row.key)}
    {@const collision = store.places.some((place) => place.id !== group.id && place.name === group.name)}
    {@const machine = collision ? `${group.name} (${group.id})` : group.name}
    {@const matches = row.managedApplicationId === null || routes.status !== 'ready' ? [] :
      routes.routes.filter((route) => route.applicationId === row.managedApplicationId && route.deviceId === group.id)}
    <tbody>
      <tr class="summary" class:open id={`hosting-row-${row.key}`} data-selection-id={row.selectionId}>
        <th scope="row">
          <button type="button" aria-label="{row.name} on {machine}" aria-expanded={open} onclick={() => { store.toggle(row.key); }}>
            <BrandMark mark={row.mark} size="sm" />
            <span>{row.name}</span>
          </button>
          {#if store.usageVisible}<ResourceUsage rows={row.containers} />{/if}
          {#if row.newer !== null}<span class="secondary">{update(row)}</span>{/if}
        </th>
        <td><span title="{group.state} · {group.summary}">{machine}</span></td>
        <td><span class="state {row.tone}">{row.state}</span></td>
        <td>
          <div class="disclosure">
            <span>
              {#each matches as route (route.id)}
                <a href="{resolve('/hosting/routes')}?route={encodeURIComponent(route.id)}">{route.name}</a>
              {:else}
                <span class="secondary">{routes.status === 'failed' ? 'Unavailable' : routes.status === 'ready' ? '—' : 'Reading…'}</span>
              {/each}
            </span>
            <button type="button" class="toggle" aria-expanded={open} aria-label="Details for {row.name} on {machine}"
              onclick={() => { store.toggle(row.key); }}>
              <Icon name={open ? 'carbon:chevron-down' : 'carbon:chevron-right'} size="sm" />
            </button>
          </div>
        </td>
      </tr>
      {#if open}
        <tr class="details"><td colspan="4" class="expanded">
          <div class="context">
            <Icon name="carbon:bare-metal-server" />
            <strong>{machine}</strong>
            <span>{group.state} · {group.summary}</span>
            {#if row.grouped}<span class="origin">{row.managedApplicationId === null ? 'Not managed' : 'Managed'} · {row.what}</span>{/if}
          </div>
          <table aria-label="Details for {row.name} on {machine}">
            <thead class:labels={row.grouped}><tr><th scope="col">Application or container</th><th scope="col">State</th><th scope="col">Updates</th><th scope="col">Controls</th></tr></thead>
            <tbody>{@render inventoryRow(group, row)}</tbody>
          </table>
        </td></tr>
      {/if}
    </tbody>
  {:else}
    {#if store.status === 'ready' && summaries.length === 0 && phones.length === 0}
      <tbody><tr><td colspan="4" class="empty">
        {store.places.length === 0 && !store.android?.hosts.length ? 'No machines available.' : groups.length === 0 && unavailable
          ? 'Inventory unavailable for this selection.' : 'No matching applications.'}
      </td></tr></tbody>
    {/if}
  {/each}
</table>

<style>
  table {
    inline-size: 100%;
    border-collapse: collapse;
    table-layout: fixed;
    font-size: var(--text-md);
    overflow-wrap: anywhere;
    color: var(--text);
  }

  thead th, .summary > *, .empty {
    padding: var(--space-1) var(--space-2);
    text-align: start;
    border-block-end: var(--border-thin) solid var(--border-subtle);
    font-weight: var(--weight-regular);
  }

  thead th {
    color: var(--text-secondary);
    font-weight: var(--weight-medium);
    padding-block: var(--space-2);
  }

  thead th:first-child { inline-size: 26%; }
  thead th:nth-child(2) { inline-size: 25%; }
  thead th:nth-child(3) { inline-size: 17%; }
  .summary:hover { background: var(--surface-hover); }
  .summary.open { background: var(--accent-tint); }
  .summary.open th { box-shadow: inset var(--space-1) 0 var(--accent); }
  .expanded {
    padding: var(--space-4);
    background: var(--surface-raised);
    border-block-end: var(--border-thin) solid var(--border-strong);
  }

  .context {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    color: var(--text-secondary);
    font-size: var(--text-sm);
    margin-block-end: var(--space-2);
  }
  .context strong { color: var(--text); font-weight: var(--weight-medium); }
  .origin { margin-inline-start: auto; }
  .labels th {
    block-size: 0;
    padding-block: 0;
    font-size: 0;
    border: 0;
  }
  .expanded table { font-size: var(--text-sm); }
  .expanded thead th:last-child { inline-size: calc(var(--control-lg) * 4 + var(--space-8)); }
  .expanded thead th:nth-child(2) { inline-size: 17%; }
  .expanded thead th:first-child { inline-size: auto; }
  .secondary { color: var(--text-secondary); font-size: var(--text-sm); }
  .empty { padding-block: var(--space-4); }

  button, .disclosure, .state {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  button {
    color: var(--text);
    background: transparent;
    border: 0;
    border-radius: var(--radius-md);
    min-block-size: var(--control-md);
    max-inline-size: 100%;
    font: inherit;
    font-weight: var(--weight-medium);
    padding: 0;
    text-align: start;
    overflow-wrap: anywhere;
    cursor: pointer;
  }

  .disclosure { justify-content: space-between; }

  .toggle {
    flex: none;
    inline-size: var(--control-md);
    justify-content: center;
  }

  a { display: block; color: var(--accent); text-decoration: none; }
  a:hover { text-decoration: underline; }
  button:hover { color: var(--accent); }
  :is(button, a):focus-visible { outline: var(--border-focus) solid var(--focus-ring); }

  .state::before {
    content: '';
    flex: none;
    inline-size: var(--space-2);
    block-size: var(--space-2);
    border-radius: var(--radius-pill);
    background: var(--status-unknown);
  }

  .up::before { background: var(--status-up); }
  .down::before { background: var(--status-down); }
  .warning::before { background: var(--status-warning); }

  @container (max-width: 40rem) {
    table, tbody, .details, .expanded { display: block; box-sizing: border-box; inline-size: 100%; }
    thead { display: none; }
    .summary {
      display: grid;
      grid-template-columns: minmax(0, 1fr) minmax(0, max-content);
      border-block-end: var(--border-thin) solid var(--border-subtle);
      align-items: center;
    }
    .summary > * { display: block; min-inline-size: 0; padding-block: 0; border: 0; }
    .summary button span { min-inline-size: 0; }
    .summary button { min-block-size: var(--target-min-touch); }
    .summary td:last-child .disclosure > span { min-inline-size: 0; }
    .summary td:nth-child(2) { color: var(--text-secondary); grid-area: 2 / 1; }
    .summary td:last-child { grid-column: 1 / -1; }
    .summary td:nth-child(3) { grid-area: 1 / 2; }
    .expanded { padding: var(--space-3); }
    .context { gap: var(--space-1) var(--space-2); }
    .origin { margin-inline-start: 0; inline-size: 100%; }
  }
</style>
