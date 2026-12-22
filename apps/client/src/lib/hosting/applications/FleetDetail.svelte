<script lang="ts">
  import { resolve } from '$app/paths';
  import type { Snippet } from 'svelte';
  import type { RoutesStore } from '$lib/application-routes/store.svelte';
  import ContainerPane from '$lib/containers/ContainerPane.svelte';
  import type { ApplicationRow, PlaceGroup } from '../list';
  import type { HostingStore } from '../store.svelte';
  import ResourceUsage from '../usage/ResourceUsage.svelte';
  import CatalogueUpdate from '../catalogue-updates/CatalogueUpdate.svelte';

  const { row, group, store, routes, inventoryRow, full, drawerOpen }: {
    row: ApplicationRow; group: PlaceGroup; store: HostingStore; routes: RoutesStore; full: boolean; drawerOpen: boolean;
    inventoryRow: Snippet<[PlaceGroup, ApplicationRow]>;
  } = $props();

  const matches = $derived(row.managedApplicationId === null || routes.status !== 'ready' ? [] :
    routes.routes.filter((r) => r.applicationId === row.managedApplicationId && r.deviceId === group.id));
  const pane = $derived(store.pane);
  const installed = $derived(store.catalogue.of(group.id, row.managedApplicationId));
</script>

<div class="detail" class:full>
  <div class="signal" class:attention={row.needsYou}>
    <strong>{row.state}</strong>
    {#if !row.grouped && row.containers[0]?.status}<span>{row.containers[0].status}</span>
    {:else}<span>{row.managedApplicationId === null ? 'Not managed' : 'Managed'}</span>{/if}
  </div>
  <div class="facts">
    <section>
      <h3>Resource use</h3>
      {#if store.usageVisible}<ResourceUsage rows={row.containers} />
      {:else}<p>Choose “Resource use” above the list to read a current sample.</p>{/if}
    </section>
    <section>
      <h3>Connections</h3>
      <a href={resolve('/hosting/machines/[machine]', { machine: group.id })}>{group.name} · {group.state}</a>
      {#each matches as route (route.id)}
        <a href="{resolve('/hosting/routes')}?route={encodeURIComponent(route.id)}">Inspect {route.name}</a>
      {:else}
        <p>{routes.status === 'ready' ? 'No linked route in this inventory.' : 'Route information unavailable.'}</p>
      {/each}
    </section>
    {#if installed !== null}
      <section>
        <h3>Catalogue</h3>
        <p>{installed.name} {installed.version}, revision {installed.revision}</p>
        <CatalogueUpdate updates={store.catalogue} machineId={group.id} machineName={group.name} applicationId={row.managedApplicationId} />
      </section>
    {/if}
  </div>
  <h3>Runtime</h3>

  <table aria-label="Details for {row.name} on {group.name}">
    <tbody>{@render inventoryRow(group, row)}</tbody>
  </table>
  {#if !drawerOpen && pane?.machineId === group.id && row.containers.some((item) => item.id === pane.containerId)}
    <ContainerPane store={pane.store} name={pane.name} />
  {/if}
</div>

<style>
  .detail { container-type: inline-size; min-inline-size: 0; overflow-wrap: anywhere; font-size: var(--text-sm); }
  .signal {
    display: flex;
    align-items: baseline;
    flex-wrap: wrap;
    gap: var(--space-2);
    padding-block: var(--space-3);
  }
  .attention {
    background: var(--status-degraded-wash);
    border-inline-start: var(--border-focus) solid var(--status-warning);
    padding-inline: var(--space-3);
  }
  .facts { display: grid; gap: var(--space-3); margin-block: var(--space-3); }
  section, .detail > h3 { padding-block-start: var(--space-4); border-block-start: var(--border-thin) solid var(--border-subtle); }
  h3 { font-size: var(--text-md); font-weight: var(--weight-medium); margin: 0 0 var(--space-2); }
  p, a { margin: var(--space-2) 0; color: var(--text-secondary); }
  a { display: block; color: var(--accent); text-underline-offset: var(--space-1); }
  table { inline-size: 100%; table-layout: fixed; border-collapse: collapse; }
  @container (min-width: 40rem) {
    .full .facts { grid-template-columns: minmax(0, 1.5fr) minmax(0, 1fr); gap: var(--space-8); }
  }
  @container (max-width: 40rem) {
    table, tbody { display: block; }
  }
</style>
