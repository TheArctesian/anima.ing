<script lang="ts">
  import { resolve } from '$app/paths';
  import type { RoutesStore } from '$lib/application-routes/store.svelte';
  import Segmented from '$lib/forms/segmented/Segmented.svelte';
  import ComposeApply from '../compose/ComposeApply.svelte';
  import HostingToolbar from './HostingToolbar.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import { inventoryCounts, placeGroups, type Place, type Show, type View } from '../list';
  import type { HostingStore } from '../store.svelte';

  const { store, routes, inventory, canReadUsage, readInventory }: {
    store: HostingStore; routes?: RoutesStore; inventory: readonly Place[]; canReadUsage: boolean; readInventory: () => Promise<void>;
  } = $props();

  const all = $derived(placeGroups(inventory, { search: store.search, machine: store.machine, show: 'all', view: store.view }));
  /** HOST-034: the same list, with each container of each machine as its own row. */
  const VIEWS = [
    { value: 'applications' as View, label: 'Applications' },
    { value: 'containers' as View, label: 'Containers' },
  ];
  const phones = $derived(store.android?.hosts ?? []);
  const androidOnly = $derived(store.only?.androidNode || phones.some((host) => host.machine.id === store.machine)
    || (phones.length > 0 && !store.places.length));
  const mobile = $derived(store.view === 'applications' ? phones
    .filter((host) => !store.machine || host.machine.id === store.machine)
    .map((host) => ({ rows: host.filtered(store.search).length, attention: host.attention }))
    .filter((host) => !store.search.trim() || host.rows > 0) : []);
  const counts = $derived(inventoryCounts(all, mobile));
  const options = $derived([
    { value: 'all' as Show, label: 'All', count: counts.all },
    { value: 'needs-you' as Show, label: 'Needs you', count: counts.needs },
    { value: 'not-managed' as Show, label: routes === undefined ? 'Not managed' : 'Unmanaged', count: counts.unmanaged },
  ]);
</script>

<HostingToolbar fleet={routes !== undefined} find={store.only === null && !routes ? 'Find on all machines' : store.view === 'applications' && (routes || androidOnly) ? 'Find an application' : 'Find a container'} bind:search={store.search} pills={options} bind:pill={store.show}
  machines={store.only === null ? [...store.places, ...phones.map((host) => host.machine)] : undefined} bind:machine={store.machine} sorts={store.sort.choices} bind:sort={store.sort.value}
  readAt={store.readAt} busy={store.status === 'loading' || store.usageReading || store.android?.changing} onrefresh={() => { void readInventory(); void routes?.load(); }}>
  {#snippet switcher()}
    {#if !routes && (!androidOnly || store.view === 'containers')}
      <Segmented label="List" size="sm" options={VIEWS} bind:value={store.view} />
    {/if}
  {/snippet}
  {#snippet extra()}
    {#if routes}
      <a href={resolve(store.machine === '' ? '/hosting/install-history' : `/hosting/install-history?device=${encodeURIComponent(store.machine)}`)}>Recover installs</a>
      <a href={resolve('/hosting/catalogue')}>Install from catalogue</a>
    {/if}
    {#if !androidOnly || store.view === 'containers'}
      {#if canReadUsage}
        <FormButton size="sm" tone={store.usageVisible ? 'secondary' : 'ghost'} aria-pressed={store.usageVisible}
          busy={store.usageReading && !store.usageVisible} onclick={() => void store.toggleUsage(readInventory)}>Resource use</FormButton>
      {/if}
      <FormButton size="sm" tone="ghost" icon="carbon:update-now" busy={store.updatesStatus === 'loading'} onclick={() => void store.checkUpdates()}>Look for newer images</FormButton>
    {/if}
  {/snippet}
  {#snippet action()}
    {#if !routes && store.view === 'applications' && !androidOnly}
      <ComposeApply calls={store.apply} onlyId={store.only?.id ?? null} preferredId={store.only?.id ?? store.machine} onApplied={(id) => store.applied(id)} onQueued={(apply, name) => { store.follow(apply, name); }} />
    {/if}
  {/snippet}
</HostingToolbar>
{#if store.updatesStatus === 'failed'}<p class="note problem" role="alert">{store.updatesProblem}</p>{/if}

<style>
  a { color: var(--accent); font-size: var(--text-sm); text-underline-offset: var(--space-1); }
  @media (max-width: 767.98px) {
    a {
      box-sizing: border-box;
      display: inline-flex;
      align-items: center;
      justify-content: center;
      padding-inline: var(--space-2);
      border: var(--border-thin) solid var(--border-subtle);
      border-radius: var(--radius-md);
      background: var(--surface-raised);
      color: var(--text);
      text-decoration: none;
    }
  }
  .note {
    margin: var(--space-2) 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }
</style>
