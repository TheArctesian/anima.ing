<script lang="ts">
  import { resolve } from '$app/paths';
  import { usePage } from '$lib/page/workspace/context';
  const page = usePage();
  import { tick } from 'svelte';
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
    if (!store.open.includes(row)) store.toggle(row);
    await tick();
    document.getElementById(`hosting-row-${row}`)?.querySelector('button')?.focus();
  }
  const head = useHead();
  $effect(() => {
    store.show = page.url.searchParams.get('show') === 'needs-you' ? 'needs-you' : 'all';
  });
  $effect(() => {
    void store.load();
    void routes.load();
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
    <a class="install" href={resolve(store.machine === '' ? '/hosting/install-history' : `/hosting/install-history?device=${encodeURIComponent(store.machine)}`)}>Recover installs</a>
    <a class="install primary" href={resolve('/hosting/catalogue')}>Install from catalogue</a>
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

  .install {
    display: inline-flex;
    align-items: center;
    min-block-size: var(--control-md);
    padding-inline: var(--space-4);
    background: var(--surface-raised);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    color: var(--text);
    font-size: var(--text-md);
    font-weight: var(--weight-medium);
    text-decoration: none;
  }

  .install:hover { background: var(--surface-hover); }
  .install.primary {
    background: var(--accent);
    border-color: transparent;
    color: var(--on-accent);
  }
  .install.primary:hover { background: var(--accent-hover); }
  .install:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }
</style>
