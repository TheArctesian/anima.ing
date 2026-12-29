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
  import ManagedAvailability from '../cloud/ManagedAvailability.svelte';
  import Protection from './Protection.svelte';
  import Profiles from './Profiles.svelte';
  import CloudExit from './CloudExit.svelte';
  import ExitGlobe from './ExitGlobe.svelte';
  import { displayNode, locationOf, mapLocations, nodeRegion, nodeType, type Location } from './locations';
  import './browser.css';
  import './window.css';

  let { onback, nodesReady, nodes, profiles, save, traffic, connect, active, activeName, held, enroll, created, locked, header, ordering = $bindable(false) }: {
    onback?: () => void;
    nodesReady: boolean;
    nodes: readonly LinkDevice[];
    profiles: Record<string, string>;
    save: (profiles: Record<string, string>) => void;
    traffic: import('svelte').Snippet;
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
  const locations = mapLocations();
  let selected = $state<Location>();
  let tab = $state<'Nodes' | 'Locations' | 'Profiles' | 'Orders'>('Nodes');
  let query = $state('');
  let direct = $state(false);
  let directLocations = $state<Location[]>([]);
  let protection = $state(false);
  let width = $state(0);
  let hidden = $state(false);
  let mapOnly = $state(false);
  const narrow = $derived(width < 680);
  const showMap = $derived(narrow ? mapOnly : !hidden);
  let failed = $state(false);
  let loading = $state(false);
  const match = (text: string): boolean => text.toLowerCase().includes(query.trim().toLowerCase());
  const cities = $derived(locations.filter((row) => match([row.city, row.nation, row.country, row.id].join(' '))).sort((a, b) => Number(favourite(b)) - Number(favourite(a))));
  const region = (item: LinkDevice): string | undefined => nodeRegion(item.name) ?? profiles[item.fingerprint];
  const current = $derived(nodes.find((item) => item.key === active));
  const activeRegion = $derived(current ? region(current) : nodeRegion(activeName));
  const visible = $derived(nodes.filter((node) => match(node.name + ' ' + typeOf(node) + ' ' + (locations.find((place) => place.id === region(node))?.city ?? ''))));
  const counts = $derived.by(() => {
    const result: Record<string, number> = {};
    for (const node of nodes) {
      const id = region(node);
      if (id) result[id] = (result[id] ?? 0) + 1;
    }
    return result;
  });
  const here = $derived(nodes.filter((node) => selected && region(node) === selected.id));

  async function load(): Promise<void> {
    loading = true;
    failed = false;
    try {
      const rows = await cloud<Region[]>({ action: 'regions' });
      directLocations = rows.map(locationOf).sort((a, b) => a.nation.localeCompare(b.nation) || a.city.localeCompare(b.city));
    } catch {
      failed = true;
    } finally {
      loading = false;
    }
  }
  onMount(() => { void loadKinds(); });

  function browse(next: typeof tab): void {
    if (ordering) return;
    mapOnly = false;
    protection = false;
    direct = false;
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
  {@const city = locations.find((place) => place.id === region(item))}
  {@const name = displayNode(item.name)}
  {@const namedForCity = city && city.city.toLowerCase() === name.toLowerCase()}
  <button class="exit-row" aria-current={active === item.key ? 'true' : undefined} title={[item.path, (item.streams ?? 0) + ' streams'].filter(Boolean).join(' · ')} disabled={locked || active === item.key} onclick={() => void connect(item.key)}>
    <span class="node-symbol" aria-hidden="true">
      {#if city?.flag}{city.flag}{:else}<Icon name={typeOf(item) === 'Workstation' ? 'carbon:screen' : 'carbon:bare-metal-server'} />{/if}
    </span>
    <span>{namedForCity ? city.city : name}<small>{namedForCity ? city.nation : city?.city ?? item.address}{#if rtt} · {rtt} ms{/if}</small></span>
    {#if active === item.key}<small>Connected</small>{:else}<span class="verb">{active ? 'Switch' : 'Connect'}</span>{/if}
  </button>
{/snippet}

<div class="vpn-browser" data-window-page bind:clientWidth={width}>
  <div class="exit-content" class:single={!showMap || narrow}>
    <div class="exit-panel" class:material-panel={showMap && !narrow}>
      <div class="exit-head">
        <div class="vpn-nav">
          {#if onback}<FormButton tone="ghost" icon="carbon:arrow-left" label="Back to Extensions" onclick={onback} />{/if}
        </div>
        {@render header()}
        <div class="map-toggle">
          <FormButton tone="ghost" icon="carbon:earth" label={showMap ? 'Hide map' : 'Show map'} aria-pressed={showMap}
            onclick={() => { if (narrow) mapOnly = !mapOnly; else hidden = !hidden; }} />
        </div>
      </div>
      <div class="exit-list" hidden={narrow && showMap}>
        <div class="exit-tabs">
          {#each ['Nodes', 'Locations'] as name (name)}
            <button aria-pressed={!protection && tab === name} disabled={ordering} onclick={() => browse(name as typeof tab)}>{name}</button>
          {/each}
        </div>
        {#if !protection && !selected && (tab === 'Nodes' || tab === 'Locations')}
          <div class="exit-search">
            <Input type="search" icon="carbon:search" aria-label="Search" placeholder={tab === 'Nodes' ? 'Search nodes' : 'Search country or city'} bind:value={query} />
            {#if tab === 'Nodes'}<FormButton icon="carbon:add" label="Add node" onclick={() => browse('Locations')} />{/if}
          </div>
        {:else}
          <div></div>
        {/if}
        <div class="exit-scroll">
          {#if tab === 'Locations' && !selected && !protection}<ManagedAvailability {origin} {nodes} {connect} {active} locked={locked || held} />{/if}
          {#if protection}
            <Protection {profiles} {save} locked={held || locked} />
          {:else if tab === 'Profiles'}
            <Profiles {inventory} {nodes} {locations} {profiles} {save} locked={held || locked} />
          {:else if tab === 'Orders' && direct}
            <FormButton tone="ghost" icon="carbon:arrow-left" aria-disabled={ordering} onclick={() => browse('Orders')}>Back to orders</FormButton>
            <p>Direct orders are billed to your own account, separately from Anima Cloud.</p>
            {#if !held && !locked && !selected}
              {#if loading}
                <p>Loading locations…</p>
              {:else if failed}
                <p>Could not load locations.</p><FormButton onclick={() => void load()}>Retry</FormButton>
              {:else if directLocations.length}
                {#each directLocations as city (city.id)}
                  <button class="exit-row" onclick={() => { selected = city; }}>{city.flag} {city.city}, {city.nation}</button>
                {/each}
              {:else}
                <FormButton onclick={() => void load()}>Browse direct rentals</FormButton>
              {/if}
            {/if}
            {#key selected?.id}
              <CloudExit {selected} bind:ordering canRent={!locked && !held} {enroll} {created} />
            {/key}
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
              <ManagedAvailability {origin} {nodes} {connect} {active} locked={locked || held} region={city.id} />
            {:else}
              <ManagedAvailability {origin} {nodes} {connect} {active} locked={locked || held} />
              <FormButton tone="ghost" onclick={() => { direct = true; }}>Manage direct orders</FormButton>
            {/if}
          {:else}
            {#if tab === 'Nodes'}
              {@const recent = query ? [] : read(origin, '.recent').split(',').flatMap((id) => visible.filter((n) => n.key === id)).slice(0, 3)}
              {@const rest = visible.filter((node) => !recent.includes(node))}
              {#if recent.length}
                <p>Recent connections</p>
                {#each recent as item (item.key)}{@render nodeRow(item)}{/each}
                {#if rest.length}<p>Other nodes</p>{/if}
              {/if}
              {#each rest as item (item.key)}{@render nodeRow(item)}{/each}
              {#if nodesReady && !visible.length}<p>{query ? 'No matching nodes.' : 'No nodes available. Open Locations for connection options.'}</p>{/if}
            {:else}
              {#each cities as city (city.id)}
                <button class="exit-row" onclick={() => choose(city)}>
                  <span class="node-symbol" aria-hidden="true">{city.flag}</span>
                  <span>{favourite(city) ? '★ ' : ''}{city.nation}<small>{city.city}</small></span>
                  <small>{counts[city.id] ? counts[city.id] === 1 ? '1 node' : counts[city.id] + ' nodes' : 'View'}</small><Icon name="carbon:chevron-right" size="sm" />
                </button>
              {:else}<p>No matching cities.</p>{/each}
            {/if}
          {/if}
        </div>
        <div class="exit-tabs utilities">
          {#each ['Profiles', 'Orders'] as name (name)}
            <button aria-pressed={!protection && tab === name} disabled={ordering} onclick={() => browse(name as typeof tab)}>
              <Icon name={name === 'Profiles' ? 'carbon:user' : 'carbon:document'} size="sm" />{name}
            </button>
          {/each}
          <button aria-pressed={protection} disabled={ordering} onclick={() => { protection = !protection; }}><Icon name="carbon:settings" size="sm" />Settings</button>
        </div>
      </div>
    </div>
    {#if showMap}
      <ExitGlobe stars={profiles.stars !== 'off'} {locations} {counts} {choose} selected={selected ?? locations.find((city) => city.id === activeRegion)} active={activeRegion} />
    {/if}
  </div>
  {@render traffic()}
</div>
