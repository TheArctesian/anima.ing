<script lang="ts">
  import Segmented from '$lib/forms/segmented/Segmented.svelte';
  import ComposeApply from '$lib/hosting/compose/ComposeApply.svelte';
  import type { View } from '$lib/hosting/list';
  import { usePage } from '$lib/page/workspace/context';
  const page = usePage();
  import { tick, untrack } from 'svelte';
  import { routesApi } from '$lib/application-routes/api';
  import { RoutesStore } from '$lib/application-routes/store.svelte';
  import { catalogueApi } from '$lib/catalogue/api';
  import CataloguePicker from '$lib/catalogue/CataloguePicker.svelte';
  import { CatalogueStore } from '$lib/catalogue/store.svelte';
  import { hostingApi } from '$lib/hosting/api';
  import HostingList from '$lib/hosting/HostingList.svelte';
  import { useHead } from '$lib/hosting/sections/head.svelte';
  import HostingOverview from '$lib/hosting/overview/HostingOverview.svelte';
  import { HostingStore } from '$lib/hosting/store.svelte';
  import { hubIsHosted } from '$lib/hosted/mark';
  import { isAndroid } from '$lib/platform/mobile';
  import { AndroidInventory } from '$lib/hosting/remote/inventory.svelte';
  import { remoteApps } from '$lib/hosting/remote/api';
  import AndroidApplications from '$lib/hosting/remote/AndroidApplications.svelte';
  import { useHub } from '$lib/hub/context';

  // Applications (HSE-002): the one list of applications and containers of all machines (task H42, stage 1, read only).
  const hub = useHub();
  const remote = remoteApps(hub);
  const store = new HostingStore(hostingApi(hub), new AndroidInventory(remote));
  // HSE-022: Install from the catalogue on a machine opens the Catalogue as a picker with that machine chosen.
  const catalogue = new CatalogueStore(catalogueApi(hub));
  let picking = $state(false);
  let machine = $state('');
  // HSE-019: the overview at the top counts the routes too, from a read of its own.
  const routes = new RoutesStore(routesApi(hub), hubIsHosted(hub.address.origin));
  /** A line of the overview opens the selected row and focuses its first control. */
  async function show(id: string, row: string): Promise<void> {
    store.machine = id;
    store.view = 'applications';
    store.search = '';
    store.show = 'needs-you';
    store.open = [row];
    await tick();
    document.getElementById(`hosting-row-${row}`)?.querySelector('button')?.focus();
  }
  const phones = $derived(store.android?.hosts ?? []);
  const androidOnly = $derived(phones.some((host) => host.machine.id === store.machine)
    || (phones.length > 0 && !store.places.length));
  const views = [{ value: 'applications' as View, label: 'Applications' }, { value: 'containers' as View, label: 'Containers' }];
  const head = useHead();
  $effect(() => {
    store.show = page.url.searchParams.get('show') === 'needs-you' ? 'needs-you' : 'all';
  });
  $effect(() => {
    // Snapshot reads during loading must not subscribe this effect to its own results.
    untrack(() => {
      void store.load();
      void routes.load();
    });
    head.inventory = store;
    head.actions = install;
    return () => {
      head.inventory = undefined;
      head.actions = undefined;
    };
  });
</script>

<!-- The catalogue is the page below Applications (HSE-004); an install from it waits for task H6. -->
{#snippet install()}
  <div class="actions">
    {#if !androidOnly || store.view === 'containers'}
      <Segmented label="List" size="sm" options={views} value={store.view}
        onchange={(value) => { store.open = []; store.pane?.store.close(); store.view = value; }} />
    {/if}
    {#if !androidOnly && store.status !== 'failed'}
      <ComposeApply calls={store.apply} onlyId={null} preferredId={store.machine}
        onApplied={(id) => store.applied(id)} onQueued={(apply, name) => { store.follow(apply, name); }} />
    {/if}
  </div>
{/snippet}

{#if typeof navigator !== 'undefined' && isAndroid(navigator)}
  <AndroidApplications origin={hub.address.origin} />
{/if}
<HostingOverview hosting={store} {routes} now={new Date()} onshow={(id, row) => void show(id, row)} />
<HostingList canReadUsage {store} {routes} showConnections showConfiguration oninstall={(id) => { machine = id; picking = true; }} />
<CataloguePicker store={catalogue} machines={store.places} bind:machine open={picking} onClose={() => { picking = false; }} />

<style>
  .actions { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-3); }

  @media (min-width: 768px) {
    @container (width < 15rem) {
      .actions { inline-size: 100%; gap: var(--space-2); }
      .actions > :global(.segmented) {
        inline-size: 100%;
        block-size: auto;
        flex-wrap: wrap;
      }
      .actions > :global(button), .actions > :global(.segmented button) {
        inline-size: 100%;
        block-size: auto;
        min-block-size: var(--control-sm);
        justify-content: center;
        padding: var(--space-1);
        white-space: normal;
        overflow-wrap: anywhere;
      }
    }
  }

  @media (max-width: 767.98px) {
    .actions { gap: var(--space-2); }
    .actions > :global(*) { flex: 1 1 auto; }
    .actions :global(.segmented button) { flex: 1; justify-content: center; }
  }
</style>
