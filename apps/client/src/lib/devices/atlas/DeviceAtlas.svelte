<script lang="ts">
  import { onMount } from 'svelte';
  import { capabilities } from '$lib/platform/platform';
  import { useHub } from '$lib/hub/context';
  import { SiteLocations } from './location/sources.svelte';
  import SiteAssignment from './location/SiteAssignment.svelte';
  import AtlasPin from './AtlasPin.svelte';
  import type { Globe } from './map/globe';
  import { MAX_ZOOM, MIN_ZOOM } from './map/zoom';
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { CardDevice } from '../api';
  import { reporter } from './location/reporter.svelte';
  import { SharedMap } from './location/shared.svelte';
  import Preview from './location/evidence/Preview.svelte';
  import RemovePins from './location/evidence/RemovePins.svelte';
  import { words } from './location/evidence/words';
  import Background from './location/sharing/Background.svelte';
  import Grouping from './location/Grouping.svelte';
  import Locations from './location/Locations.svelte';
  import { clustersFor, groupsFor } from './location/groups';
  import { categories } from './location/category';
  import { placement, type MapPin, type Placement, type Placements } from './placements';
  import { districtAt } from './projection';
  import './atlas.css';

  interface Props {
    readonly devices: readonly CardDevice[];
    readonly currentId: string | null;
    readonly hubOrigin: string;
    readonly scoped: boolean;
    readonly onScope: (ids: readonly string[] | null) => void;
  }

  let { devices, currentId, hubOrigin, scoped, onScope }: Props = $props();
  const storageKey = $derived(`anima.device-placements.${hubOrigin}`);
  const sites = new SiteLocations(useHub());

  const shared = new SharedMap(useHub());
  const overrides = $derived(shared.overrides);
  let category = $state('');
  onMount(() => shared.watch());
  const desktop = capabilities().thisMachine;
  let online = $state(false);
  let tileError = $state(false);
  const reports = $derived(shared.reports((id) => byId.get(id)?.name ?? 'Reported position'));
  const inherited = $derived(sites.inherited(devices.filter(({ id }) => !shared.byId.has(id))));
  const places: Placements = $derived(shared.loading || shared.unavailable ? {} : { ...inherited, ...reports, ...overrides });
  const selectedSite = $derived(devices.find((device) => device.id === deviceId)?.site);
  $effect(() => { globe?.worldwide(online); });
  function toggleTiles(): void {
    tileError = false;
    online = !online;
    try { localStorage.setItem(storageKey + '.online', String(online)); } catch { /* Session only. */ }
  }
  let selectedId = $state('');
  let selectedGroup = $state(false);
  let globe = $state.raw<Globe>();
  let zoom = $state(1);
  let unavailable = $state(false);
  let surface: HTMLDivElement;
  let grouping = $state(false);
  let editing = $state(false);
  let picking = $state(false);
  let deviceId = $state('');
  let label = $state('');
  let latitude = $state<number>();
  let longitude = $state<number>();
  let message = $state('');
  const mapped = $derived(devices.filter((device) => Object.hasOwn(places, device.id)));
  const byId = $derived(new Map(devices.map((device) => [device.id, device])));
  const groups = $derived(groupsFor(mapped.map((device) => device.id), places, shared.rules));
  const level = $derived(Math.floor(zoom));
  const pins = $derived(clustersFor(groups, level));
  const selection = $derived((selectedGroup ? groups : pins).find((pin) => pin.ids.includes(selectedId)) ?? null);
  const here = $derived(mapped.find((device) => device.id === currentId));
  const district = $derived(zoom < 9 ? null : districtAt(selection ?? undefined));

  onMount(() => {
    void sites.refresh();
    try { online = localStorage.getItem(storageKey + '.online') === 'true'; } catch { /* Offline. */ }
    const refresh = (): void => { void sites.refresh(); };
    const missing = (): void => { if (online) tileError = true; };
    window.addEventListener('anima-tile-missing', missing);
    window.addEventListener('focus', refresh);
    return () => { window.removeEventListener('anima-tile-missing', missing); window.removeEventListener('focus', refresh); };
  });

  onMount(() => {
    if (!('WebGL2RenderingContext' in globalThis)) {
      unavailable = true;
      return;
    }
    let mounted = true;
    void import('./map/globe').then(({ Globe: Map }) => {
      if (!mounted) return;
      const next = new Map(surface);
      globe = next;
      next.observe((current) => { zoom = current; }, (remote) => {
        if (remote) { tileError = true; online = false; }
        else unavailable = true;
      });
    }).catch(() => { if (mounted) unavailable = true; });
    return () => {
      mounted = false;
      globe?.dispose();
    };
  });

  $effect(() => {
    if (picking && globe !== undefined) {
      return globe.pick((lat, lng) => {
        latitude = lat;
        longitude = lng;
        picking = false;
      });
    }
  });

  function toggleEditor(): void {
    grouping = false;
    if (!editing) edit('');
    editing = !editing;
    picking = false;
  }

  function reset(): void {
    selectedId = '';
    globe?.reset();
    onScope(null);
  }

  function select(pin: MapPin, multiple = false): void {
    selectedId = pin.ids[0] ?? '';
    selectedGroup = !multiple;
    globe?.focus(pin, multiple);
    surface.focus({ preventScroll: true });
  }

  function applyRules(): void {
    grouping = false;
    selectedId = '';
    onScope(null);
  }

  function showCurrent(): void {
    if (here === undefined) return;
    const place = places[here.id];
    if (place !== undefined) select({ ...place, ids: [here.id] });
  }

  function edit(id: string): void {
    const known = Object.hasOwn(overrides, id) ? overrides[id] : undefined;
    picking = false;
    deviceId = id;
    category = shared.entries.find((entry) => entry.deviceId === id)?.category ?? '';
    label = known?.name ?? '';
    latitude = known?.latitude;
    longitude = known?.longitude;
    message = '';
  }

  async function update(next: Placement | null): Promise<void> {
    if (!devices.some((device) => device.id === deviceId)) return;
    if (!await shared.place(deviceId, next, category)) {
      message = 'The hub could not save this placement.';
      return;
    }
    reset();
    editing = false;
    picking = false;
  }

  function save(event: SubmitEvent): void {
    event.preventDefault();
    const next = placement(label, latitude ?? Number.NaN, longitude ?? Number.NaN);
    if (!next && !label && latitude == null && longitude == null && overrides[deviceId]) {
      message = words.pinRequired;
      return;
    }
    if (next !== null || (!label && latitude == null && longitude == null)) void update(next);
    else message = 'Enter a name and valid coordinates.';
  }

</script>

<svelte:window onkeydown={(event) => { if (event.key === 'Escape') picking = false; }} />

<div class="atlas">
  <div class="atlas-toolbar">
    <div class="atlas-caption">
      <h2>{district?.name ?? 'Device map'}</h2>
      <span role="status">{#if shared.loading}{words.loading}{:else if !shared.unavailable}{mapped.length} of {devices.length} mapped{/if}</span>
    </div>
    <div class="atlas-controls" role="group" aria-label="Map controls">
      {#if here !== undefined}
        <FormButton size="sm" tone="ghost" icon="carbon:location" label="Show this computer on the map" onclick={showCurrent} />
      {/if}
      <FormButton size="sm" tone="ghost" icon="carbon:subtract" label="Zoom out" aria-disabled={globe === undefined || zoom <= MIN_ZOOM} onclick={() => { globe?.zoomBy(-1); }} />
      <FormButton size="sm" tone="ghost" icon="carbon:add" label="Zoom in" aria-disabled={globe === undefined || zoom >= MAX_ZOOM} onclick={() => { globe?.zoomBy(1); }} />
      <FormButton size="sm" tone="ghost" onclick={reset}>World</FormButton>
      <Locations {pins} {shared} {select} deviceName={(id) => byId.get(id)?.name ?? id} edit={() => { editing = false; picking = false; grouping = !grouping; }} />
      <FormButton size="sm" tone="secondary" aria-expanded={editing} onclick={toggleEditor}>Set location</FormButton>
    </div>
  </div>
  <div class="atlas-surface" role="group" aria-label="3D device map" tabindex="-1" bind:this={surface}></div>
  {#if globe !== undefined}
    {@const map = globe}
    {#each pins as pin (pin.ids[0])}
      <AtlasPin {pin} label={pin.name} attach={(element) => map.marker(element, pin)}
        current={currentId !== null && pin.ids.includes(currentId)} selected={selection !== null && pin.ids.some((id) => selection?.ids.includes(id))}
        devices={byId} {shared} choose={() => { select(pin, pin.groups.length > 1); }} />
    {/each}
  {/if}
  {#if unavailable}
    <p class="atlas-unavailable" role="status">The 3D map could not load. Devices are still available.</p>
  {/if}
  <div class="atlas-foot">
    {#if shared.unavailable}<span role="status">{words.offline}</span>{/if}
    {#if tileError}<span role="status">Some tiles unavailable. Cached areas still work.</span>{/if}
    {#if selection && !online && !districtAt(selection)}
      <FormButton size="sm" tone="ghost" onclick={() => { grouping = false; editing = true; }}>Enable worldwide detail…</FormButton>
    {/if}
    {#if scoped}
      <FormButton size="sm" tone="ghost" onclick={() => { onScope(null); }}>Show all devices</FormButton>
    {:else if selection !== null}
      <FormButton size="sm" tone="ghost" onclick={() => { if (selection !== null) onScope(selection.ids); }}>
        Show {selection.ids.length} {selection.ids.length === 1 ? 'device' : 'devices'} here
      </FormButton>
    {:else if !shared.loading && !shared.unavailable && mapped.length === 0}
      <span>Set a location to place a device on the map.</span>
    {/if}
    <a href="https://www.naturalearthdata.com/" tabindex="0">Natural Earth</a>
    <a href="https://openfreemap.org/" tabindex="0">OpenFreeMap</a>
    <a href="https://openmaptiles.org/" tabindex="0">OpenMapTiles</a>
    <a href="https://www.openstreetmap.org/copyright" tabindex="0">© OpenStreetMap</a>
  </div>
  {#if grouping}
    <Grouping {shared} {groups} {devices} apply={applyRules} close={() => { grouping = false; }} />
  {:else if editing}
    <form class="atlas-location" onsubmit={save}>
      <div class="atlas-form-actions">
        <label><input type="checkbox" checked={online} onchange={toggleTiles} /> Worldwide streets and 3D buildings</label>
        <span>OpenFreeMap receives {desktop ? 'your IP' : 'the hub’s IP'} and the areas viewed. Recent tiles stay on this device until evicted or switched off.</span>
      </div>
      {#if capabilities().daemonLocation && (currentId || reporter.device)}
        <div class="atlas-form-actions">
          <label><input type="checkbox" checked={reporter.device !== null}
            onchange={() => {
              if (reporter.device) reporter.disable(hubOrigin);
              else if (currentId) reporter.enable(hubOrigin, currentId);
            }} /> Share this computer’s precise location with the hub</label>
          <span>Once a minute while signed in, including other screens. Reports expire after five minutes.</span>
          <span role="status">{reporter.status}</span>
        </div>
      {/if}
      <label><span>Device</span>
        <select disabled={shared.loading || shared.unavailable} aria-label="Device" value={deviceId} required onchange={(event) => { edit(event.currentTarget.value); }}>
          <option value="">Choose a device</option>
          {#each devices as device (device.id)}<option value={device.id}>{device.name}</option>{/each}
        </select>
      </label>
      {#if deviceId}
        <div class="atlas-form-actions" role="status"><Preview {shared} device={deviceId} /></div>
        {#key deviceId}<Background {shared} device={deviceId} />{/key}
      {/if}
      <label>Category
        <select bind:value={category}>
          <option value="">Automatic</option>
          {#each Object.entries(categories) as [value, item] (value)}<option {value}>{item.label}</option>{/each}
        </select>
      </label>
      {#if selectedSite}
        {#key selectedSite.id}<SiteAssignment {sites} site={selectedSite} />{/key}
      {/if}
      <label>Location name <input bind:value={label} maxlength="80" /></label>
      <label>Latitude <input type="number" bind:value={latitude} step="any" min="-85" max="85" /></label>
      <label>Longitude <input type="number" bind:value={longitude} step="any" min="-180" max="180" /></label>
      <div class="atlas-form-actions">
        <FormButton size="sm" type="submit" aria-disabled={shared.loading || shared.unavailable || !deviceId}>Save to hub</FormButton>
        {#if globe !== undefined && !unavailable && deviceId !== ''}
          <FormButton size="sm" tone="ghost" aria-pressed={picking} onclick={() => { picking = !picking; }}>
            {picking ? 'Cancel picking' : 'Pick on map'}
          </FormButton>
        {/if}
      </div>
      <RemovePins {shared} {devices} device={deviceId} cleared={(ids) => {
        if (ids.includes(deviceId)) edit(deviceId);
        reset();
      }} />
      {#if selectedSite}
        {@const point = placement(label, latitude ?? Number.NaN, longitude ?? Number.NaN)}
        <div class="atlas-form-actions">
          <FormButton size="sm" tone="secondary" aria-disabled={!point || sites.busy}
            onclick={() => { if (point) void sites.create(point); }}>Create shared place</FormButton>
          <span>Saves this name and position to the hub with a 100 m radius.</span>
        </div>
      {/if}
      {#if picking}<p role="status">Click the map to fill the coordinates.</p>{/if}
      {#if message !== ''}<p role="alert">{message}</p>{/if}
    </form>
  {/if}
</div>
