<script lang="ts">
  import { latency, read } from '../runtime/preferences';
  import { readDeviceKinds } from '$lib/devices/address/api';
  import { useHub } from '$lib/hub/context';
  import { onMount } from 'svelte';
  import { cloud, type Region } from '$lib/desktop/link/exit';
  import type { LinkDevice } from '$lib/link/api';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import Protection from './Protection.svelte';
  import Profiles from './Profiles.svelte';
  import CloudExit from './CloudExit.svelte';
  import ExitGlobe from './ExitGlobe.svelte';
  import { displayNode, locationOf, nodeRegion, nodeType, cityTypes, typesByCity, type Location } from './locations';
  import './browser.css';

  let { nodes, profiles, save, status, connect, active, activeName, held, enroll, created, locked, header, ordering = $bindable(false) }: {
    nodes: readonly LinkDevice[];
    profiles: Record<string, string>;
    save: (profiles: Record<string, string>) => void;
    status: string;
    active: string;
    activeName: string;
    held: boolean;
    locked: boolean;
    ordering: boolean;
    connect: (key: string) => Promise<void>;
    enroll: (name: string) => Promise<string>;
    created: (name: string) => void;
    header: import('svelte').Snippet;
  } = $props();

  const hub = useHub();
  const origin = hub.address.origin;
  let inventory = $state.raw<ReadonlyMap<string, string>>(new Map());
  const typeOf = (node: LinkDevice) => nodeType(node, profiles, inventory);
  async function loadKinds(): Promise<void> {
    try {
      const result = await readDeviceKinds(hub);
      if (result.ok) inventory = new Map(result.value.map(({ host, kind }) => [host, kind]));
    } catch { /* Profiles and rental names still work without inventory access. */ }
  }
  const favourite = (city: Location) => !!(profiles['city.' + city.id] === 'on' || profiles['country.' + city.country] === 'on');
  let locations = $state<Location[]>([]);
  let selected = $state<Location>();
  let tab = $state<'Nodes' | 'Locations' | 'Profiles' | 'Orders'>('Nodes');
  let query = $state('');
  let another = $state(false);
  let protection = $state(false);
  let hidden = $state(false);
  let failed = $state(false);
  let loading = $state(true);
  const match = (text: string): boolean => text.toLowerCase().includes(query.trim().toLowerCase());
  const cities = $derived(locations.filter((row) => match([row.city, row.nation, row.country, row.id].join(' '))).sort((a, b) => Number(favourite(b)) - Number(favourite(a))));
  const region = (item: LinkDevice): string | undefined => nodeRegion(item.name) ?? profiles[item.fingerprint];
  const current = $derived(nodes.find((item) => item.key === active));
  const activeRegion = $derived(current ? region(current) : nodeRegion(activeName));
  const visible = $derived(nodes.filter((node) => match(node.name + ' ' + typeOf(node) + ' ' + (locations.find((place) => place.id === region(node))?.city ?? ''))));
  const types = $derived(typesByCity(nodes, region, typeOf));
  const here = $derived(nodes.filter((node) => selected && region(node) === selected.id));

  async function load(): Promise<void> {
    loading = true;
    failed = false;
    try {
      const rows = await cloud<Region[]>({ action: 'regions' });
      locations = rows.map(locationOf).sort((a, b) => a.nation.localeCompare(b.nation) || a.city.localeCompare(b.city));
    } catch {
      failed = true;
    } finally {
      loading = false;
    }
  }
  onMount(() => { void load(); void loadKinds(); });

  function browse(next: typeof tab): void {
    if (ordering) return;
    protection = false;
    another = false;
    tab = next;
    query = '';
    selected = undefined;
  }

  function choose(city: Location): void {
    if (ordering) return;
    browse('Locations');
    selected = city;
  }
</script>

{#snippet nodeRow(item: LinkDevice)}
  {@const rtt = latency(origin, item.key)}
  {@const kind = typeOf(item)}
  <button class="exit-row" disabled={locked || active === item.key} onclick={() => void connect(item.key)}>
    <Icon name={kind === 'Workstation' ? 'carbon:screen' : kind === 'Local server' ? 'carbon:bare-metal-server' : 'carbon:server-dns'} />
    <span>{displayNode(item.name)}<small>{kind} · {locations.find((place) => place.id === region(item))?.city ?? item.address}</small>
      <small>{rtt ? rtt + ' ms last measured' : item.path} · {item.streams ?? 0} streams</small></span>
    {#if active === item.key}<small>Connected</small>{:else}<span class="verb">{active ? 'Switch' : 'Connect'}</span>{/if}
  </button>
{/snippet}

<div class="vpn-browser" class:compact={hidden}>
  <div class="exit-list">
    <div class="exit-head">
      {@render header()}
      <div class="tools">
        <FormButton size="sm" icon="carbon:settings" aria-pressed={protection} aria-disabled={ordering} onclick={() => { protection = !protection; }}>Settings</FormButton>
        <FormButton size="sm" tone="ghost" onclick={() => { hidden = !hidden; }} icon="carbon:earth">{hidden ? 'Show map' : 'Hide map'}</FormButton>
      </div>
    </div>
    <div class="exit-tabs">
      {#each ['Nodes', 'Locations', 'Profiles', 'Orders'] as name (name)}
        <button aria-pressed={!protection && tab === name} disabled={ordering} onclick={() => browse(name as typeof tab)}>{name}</button>
      {/each}
    </div>
    <div class="exit-scroll">
      {#if protection}
        <Protection {profiles} {save} locked={held || locked} />
      {:else if tab === 'Profiles'}
        <Profiles {inventory} {nodes} {locations} {profiles} {save} locked={held || locked} />
      {:else if tab === 'Orders' || selected}
        {#if selected}
          {@const city = selected}
          <div class="tools">
            {#each [['city.' + city.id, city.city], ['country.' + city.country, city.nation]] as choice (choice[0])}
              <FormButton size="sm" aria-pressed={profiles[choice[0]] === 'on'}
                onclick={() => save({ ...profiles, [choice[0]]: profiles[choice[0]] === 'on' ? 'off' : 'on' })}>
                {profiles[choice[0]] === 'on' ? '★' : '☆'} {choice[1]}
              </FormButton>
            {/each}
          </div>
          <FormButton tone="ghost" size="sm" icon="carbon:arrow-left" aria-disabled={ordering} onclick={() => browse('Locations')}>All locations</FormButton>
          {#each here as item (item.key)}{@render nodeRow(item)}{/each}
        {:else}
          <b>Manage a cloud server order</b>
        {/if}
        {#if selected && here.length && !another}
          {#if !held && !locked}<FormButton tone="ghost" onclick={() => { another = true; }}>Rent another cloud server</FormButton>{/if}
        {:else}
          {#key selected?.id}
            <CloudExit {selected} bind:ordering canRent={!locked && !held} {enroll} {created} />
          {/key}
        {/if}
        {#if selected && held}<p>Disconnect to rent a cloud server.</p>{/if}
      {:else}
        <Input type="search" icon="carbon:search" aria-label="Search" placeholder={tab === 'Nodes' ? 'Search nodes' : 'Search country or city'} bind:value={query} />
        {#if tab === 'Nodes'}
          {@const recent = read(origin, '.recent').split(',').flatMap((id) => visible.filter((n) => n.key === id))}
          {#if !query && recent.length}
            <p>Recent connections</p>
            {#each recent.slice(0, 3) as item (item.key)}{@render nodeRow(item)}{/each}
          {/if}
          <p>Available nodes ({visible.length})</p>
          {#each visible as item (item.key)}{@render nodeRow(item)}
          {:else}<p>{query ? 'No matching nodes.' : 'No other nodes available.'}</p>{/each}
          <FormButton fill tone="ghost" icon="carbon:add" onclick={() => browse('Locations')}>Rent a cloud server</FormButton>
        {:else if failed}
          <p>Could not load locations.</p><FormButton onclick={() => void load()}>Retry</FormButton>
        {:else if loading}
          <p>Loading locations…</p>
        {:else}
          <p>Locations ({cities.length})</p>
          {#each cities as city (city.id)}
            <button class="exit-row" onclick={() => choose(city)}>
              <span aria-hidden="true">{city.flag}</span>
              <span>{favourite(city) ? '★ ' : ''}{city.nation}<small>{city.city} · {cityTypes(types.get(city.id)).join(' / ')}</small></span>
              <small>{types.has(city.id) ? 'View' : 'Rent'}</small><Icon name="carbon:chevron-right" size="sm" />
            </button>
          {:else}<p>No matching cities.</p>{/each}
        {/if}
      {/if}
    </div>
  </div>
  {#if !hidden}
    <ExitGlobe {locations} {types} {choose} {status} selected={selected ?? locations.find((city) => city.id === activeRegion)} active={activeRegion} />
  {/if}
</div>
