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
  import { usageOf } from '../usage/observations';
  import Workspace from '../workspace/Workspace.svelte';
  import ContainerPane from '$lib/containers/ContainerPane.svelte';
  import ApplicationHistory from '../history/ApplicationHistory.svelte';
  import FleetDetail from './FleetDetail.svelte';
  import Reading from './Reading.svelte';
  import CompactReadings from './CompactReadings.svelte';

  let { store, phones, routes, groups, groupHeader, inventoryRow, toolbar, controls, update, inventoryTable = $bindable() }: {
    store: HostingStore;
    phones: readonly AndroidHost[];
    routes: RoutesStore;
    groups: readonly PlaceGroup[];
    groupHeader: Snippet<[PlaceGroup]>;
    toolbar: Snippet;
    controls: Snippet<[PlaceGroup, ApplicationRow['containers'][number]]>;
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
  const containers = $derived(store.view === 'containers');
  const index = $derived(rows.findIndex(({ row }) => row.key === store.open.at(-1)));
  const selection = $derived(rows[index]);
  const pane = $derived(store.pane);
  function select(key?: string): void {
    store.open = key && key !== selection?.row.key ? [key] : [];
    store.pane?.store.close();
  }
  function closeRow(button: HTMLButtonElement): void {
    // This control disappears on close. The row heading remains in the tab order.
    button.closest('tr')?.querySelector<HTMLButtonElement>('th button')?.focus();
    select();
  }
  function move(step: number): void {
    select(rows[index + step]?.row.key);
  }
</script>

{#snippet activity()}
  {#if selection?.row.managedApplicationId}
    <ApplicationHistory calls={store.history} applicationId={selection.row.managedApplicationId} />
  {/if}
{/snippet}

{#snippet logs()}
  {#if selection}
    {@const { row, group } = selection}
    {#each row.containers as item (item.id)}
      <button type="button" onclick={() => void store.openLog(group.id, item.id, item.name)}>
        <Icon name="carbon:document" size="sm" />Read log for {item.name}
      </button>
    {/each}
    {#if pane?.machineId === group.id && row.containers.some((item) => item.id === pane.containerId)}
      <ContainerPane store={pane.store} name={pane.name} />
    {/if}
  {/if}
{/snippet}

{#if store.status === 'loading' && rows.length}
  <p role="status">Refreshing machines… Showing the previous inventory.</p>
{/if}
<Workspace open={!!selection} title={selection?.row.name ?? ''} identity={selection?.row.key}
  subtitle={selection ? `${selection.group.name} / ${selection.row.what}` : undefined}
  onclose={() => select()} previous={index > 0 ? () => move(-1) : undefined}
  next={index >= 0 && index + 1 < rows.length ? () => move(1) : undefined}
  activity={selection?.row.managedApplicationId ? activity : undefined} {logs}>
  {#snippet inspector(full: boolean, drawerOpen: boolean)}
    {#if selection}
      {#key selection.row.key}
        <FleetDetail row={selection.row} group={selection.group} {store} {routes} {inventoryRow} {full} {drawerOpen} />
      {/key}
    {/if}
  {/snippet}
  {@render toolbar()}
  <table bind:this={inventoryTable} tabindex="-1" aria-label="{containers ? 'Containers' : 'Applications'} across machines">
    <thead>
      <tr>
        <th scope="col">{containers ? 'Container' : 'Application'}</th>
        <th scope="col">Machine</th>
        <th scope="col">State</th>
        <th scope="col" class="reading">CPU</th>
        <th scope="col" class="reading">Memory</th>
        <th scope="col" class="links">{containers ? 'Controls' : phones.length ? 'Route or controls' : 'Route'}</th>
      </tr>
    </thead>
    <AndroidRows {store} {phones} fleet />
    {#each summaries as group (group.id)}
      <tbody>{@render groupHeader(group)}</tbody>
    {/each}
    {#each rows as { group, row } (row.key)}
      {@const open = row.key === selection?.row.key}
      {@const single = row.containers[0]}
      {@const collision = store.places.some((place) => place.id !== group.id && place.name === group.name)}
      {@const machine = collision ? `${group.name} (${group.id})` : group.name}
      {@const matches = row.managedApplicationId === null || routes.status !== 'ready' ? [] :
        routes.routes.filter((route) => route.applicationId === row.managedApplicationId && route.deviceId === group.id)}
      {@const sample = store.usageVisible ? usageOf(row.containers) : undefined}
      <tbody>
        <tr class="summary" class:open class:containers class:measured={sample !== undefined} id={`hosting-row-${row.key}`} data-selection-id={row.selectionId}>
          <th scope="row">
            <button type="button" aria-label="{row.name} on {machine}" aria-expanded={open} onclick={() => select(row.key)}>
              <BrandMark mark={row.mark} size="sm" /><span>{row.name}</span>
            </button>
            {#if sample && sample.at === null}
              <span class="secondary">{sample.mixed ? 'Different sample times' : 'No current reading'}</span>
            {/if}
            {#if row.newer !== null}<span class="secondary">{update(row)}</span>{/if}
          </th>
          <td title="{group.state} · {group.summary}">{machine}</td>
          <td><span class="state {row.tone}">{row.state}</span></td>
          <td class="reading" data-label="CPU"><Reading {sample} /></td>
          <td class="reading" data-label="Memory"><Reading {sample} memory /></td>
          <td class="links">
            {#if containers && open}
              <button type="button" aria-expanded="true" aria-label="Close details for {row.name} on {machine}"
                onclick={(event) => closeRow(event.currentTarget)}>Close details</button>
            {:else if containers && single}
              {@render controls(group, single)}
            {:else}
              <div class="disclosure">
                <span class="routes" class:none={matches.length === 0}>
                  {#each matches as route (route.id)}
                    <a href="{resolve('/hosting/routes')}?route={encodeURIComponent(route.id)}">{route.name}</a>
                  {:else}
                    <span class="secondary">{routes.status === 'failed' ? 'Unavailable' : routes.status === 'ready' ? '—' : 'Reading…'}</span>
                  {/each}
                </span>
                <button type="button" class="toggle" aria-expanded={open} aria-label="Details for {row.name} on {machine}"
                  onclick={() => select(row.key)}>
                  <Icon name={open ? 'carbon:chevron-down' : 'carbon:chevron-right'} size="sm" />
                </button>
              </div>
            {/if}
          </td>
        </tr>
        {#if sample && (sample.cpu.observed || sample.memory.observed)}
          <CompactReadings {sample} {open} label="{row.name} on {machine}" />
        {/if}
      </tbody>
    {:else}
      {#if store.status === 'ready' && summaries.length === 0 && phones.length === 0}
        <tbody><tr><td colspan="6" class="empty">
          {store.places.length === 0 && !store.android?.hosts.length ? 'No machines available.' : groups.length === 0 && unavailable
            ? 'Inventory unavailable for this selection.' : containers ? 'No matching containers.' : 'No matching applications.'}
        </td></tr></tbody>
      {/if}
    {/each}
  </table>
  {#if pane && containers && (!selection || selection.group.id !== pane.machineId || selection.row.containers[0]?.id !== pane.containerId)}
    <ContainerPane store={pane.store} name={pane.name} />
  {/if}
</Workspace>

<style>
  table {
    inline-size: 100%;
    border-collapse: collapse;
    table-layout: fixed;
    font-size: var(--text-sm);
    overflow-wrap: anywhere;
    color: var(--text);
  }
  thead th, .summary > *, .empty {
    padding: var(--space-3) var(--space-2);
    text-align: start;
    border-block-end: var(--border-thin) solid var(--border-subtle);
    font-weight: var(--weight-regular);
  }
  thead th { color: var(--text-secondary); font-weight: var(--weight-medium); }
  thead th:first-child { inline-size: 21%; }
  thead th:nth-child(2) { inline-size: 15%; }
  thead th:nth-child(3) { inline-size: 17%; }
  thead th.reading { inline-size: 13%; }
  .summary:hover { background: var(--surface-hover); }
  .summary.open { background: var(--accent-tint); }
  .summary.open th { box-shadow: inset var(--border-focus) 0 var(--accent); }
  .secondary { color: var(--text-secondary); font-size: var(--text-sm); }
  button, .disclosure, .state { display: flex; align-items: center; gap: var(--space-2); }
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
  .summary th > button { padding-inline-end: var(--space-2); }
  button span { min-inline-size: 0; }
  .disclosure { justify-content: space-between; }
  .toggle { flex: none; inline-size: var(--control-md); justify-content: center; }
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
  @container (max-width: 44rem) {
    .reading { display: none; }
    @media (min-width: 768px) {
      .summary:has(+ :global(.compact-readings)) > * { padding-block-end: 0; border-block-end: 0; }
    }
    /* Spanning rows still have six columns. Reserve the full width for the visible headers. */
    thead th.links { inline-size: 30%; }
    thead th:first-child { inline-size: 28%; }
    thead th:nth-child(2), thead th:nth-child(3) { inline-size: 21%; }
  }
  @container (max-width: 31rem) {
    .links { display: none; }
    thead th:first-child { inline-size: 37%; }
    thead th:nth-child(2) { inline-size: 28%; }
    thead th:nth-child(3) { inline-size: 35%; }
    .summary > *, thead th { padding: var(--space-2) var(--space-1); }
    .state, button { gap: var(--space-1); }
  }

  /* HSE-012: on a phone each row is a block: the name, its machine, its readings and its route beside its state. */
  @media (max-width: 767.98px) {
    table, table :global(tbody) { display: block; }
    thead { position: absolute; inline-size: 1px; block-size: 1px; overflow: hidden; clip-path: inset(50%); }
    .summary {
      --mark: var(--space-8);
      --under-name: calc(var(--mark) + var(--space-2));

      position: relative;
      display: grid;
      grid-template-columns: minmax(0, 1fr) minmax(0, 1fr) auto auto;
      align-items: center;
      column-gap: var(--space-2);
      padding-block: var(--space-2);
      border-block-end: var(--border-thin) solid var(--border-subtle);
    }
    .summary > * { padding: 0; border: 0; }
    .summary > th { grid-area: 1 / 1 / 2 / 3; }
    .summary > th button {
      --control-sm: var(--mark);

      gap: var(--space-2);
      min-block-size: var(--mark);
      font-size: var(--text-md);
    }
    /* A tap anywhere on the row opens it, except on its own links and controls. */
    .summary > th button::after { content: ''; position: absolute; inset: 0; }
    .summary > .links :global(:is(a, button)) { position: relative; }
    .summary > th .secondary { display: block; padding-inline-start: var(--under-name); }
    .summary > td:nth-child(2) { grid-area: 2 / 1 / 3 / 3; padding-inline-start: var(--under-name); color: var(--text-secondary); }
    .summary > td:nth-child(3) { grid-area: 1 / 3 / 3 / 4; }
    .summary > .links { display: contents; }
    .summary .disclosure { display: contents; }
    .summary .toggle { grid-area: 1 / 4 / 3 / 5; }
    .summary .routes { grid-area: 4 / 1 / 5 / 5; justify-self: start; padding-inline-start: var(--under-name); }
    .summary .routes a { display: flex; align-items: center; min-block-size: var(--target-min-touch); }
    .summary .routes.none, .summary > .reading { display: none; }
    .summary.measured > .reading { display: block; grid-area: 3 / 1 / 4 / 3; padding: var(--space-1) 0 var(--space-1) var(--under-name); }
    .summary.measured > .reading + .reading { grid-area: 3 / 3 / 4 / 5; padding-inline-start: 0; }
    .summary > .reading::before { content: attr(data-label) ' '; color: var(--text-secondary); }
    .summary.containers > .links { display: flex; grid-area: 1 / 4 / 3 / 5; }
    .summary.containers > .links :global(button) { min-inline-size: var(--target-min-touch); }
    .empty { display: block; }
  }
</style>
