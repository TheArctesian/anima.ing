<script lang="ts">
  import Odometer from '$lib/motion/odometer/Odometer.svelte';
  import { onDestroy, onMount } from 'svelte';
  import { capabilities } from '$lib/platform/platform';
  import { useHub } from '$lib/hub/context';
  import { SiteLocations } from './location/sources.svelte';
  import SiteAssignment from './location/SiteAssignment.svelte';
  import AtlasPin from './AtlasPin.svelte';
  import { resolve } from '$app/paths';
  import { streetsDisclosure, worldwideStreets } from './streets/streets.svelte';
  import type { Globe } from './map/globe';
  import { MIN_ZOOM } from './map/zoom';
  import { facing } from './map/facing';
  import ZoomControls from './map/ZoomControls.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { CardDevice } from '../api';
  import { reporter } from './location/reporter.svelte';
  import { SharedMap } from './location/shared.svelte';
  import Background from './location/sharing/Background.svelte';
  import Grouping from './location/Grouping.svelte';
  import Locations from './location/Locations.svelte';
  import { clustersFor, groupsFor } from './location/groups';
  import { categories } from './location/category';
  import { placement, settlePins, type MapPin, type Placement } from './placements';
  import { districtAt } from './projection';
  import './atlas.css';

  interface Props {
    readonly devices: readonly CardDevice[];
    readonly currentId: string | null;
    readonly hubOrigin: string;
    readonly active?: boolean;
    readonly scoped: boolean;
    readonly onScope: (ids: readonly string[] | null) => void;
  }

  let { devices, currentId, hubOrigin, active = true, scoped, onScope }: Props = $props();
  const sites = new SiteLocations(useHub());

  const shared = new SharedMap(useHub());
  const overrides = $derived(shared.overrides);
  let category = $state('');
  onMount(() => shared.watch(() => active));
  const streets = $derived(worldwideStreets(hubOrigin));
  let tileError = $state(false);
  const reports = $derived(shared.reports((id) => byId.get(id)?.name ?? 'Reported position'));
  const measured = $derived(Object.fromEntries(Object.entries(reports).filter(([, point]) => !point.approximate)));
  const places = $derived({ ...reports, ...sites.inherited(devices), ...measured, ...settlePins(overrides, reports) });
  const selectedSite = $derived(devices.find((device) => device.id === deviceId)?.site);
  $effect(() => { globe?.worldwide(streets.on); });
  $effect(() => { globe?.face(facing(clustersFor(groups, MIN_ZOOM))); });
  function toggleTiles(): void {
    tileError = false;
    streets.set(!streets.on);
  }
  let selection = $state<MapPin | null>(null);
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
  const here = $derived(mapped.find((device) => device.id === currentId));
  const district = $derived(zoom < 9 ? null : districtAt(selection ?? undefined));

  onMount(() => {
    void sites.refresh();
    const refresh = (): void => { if (active) void sites.refresh(); };
    const missing = (): void => { if (streets.on) tileError = true; };
    window.addEventListener('anima-tile-missing', missing);
    window.addEventListener('focus', refresh);
    return () => { window.removeEventListener('anima-tile-missing', missing); window.removeEventListener('focus', refresh); };
  });

  // A retained page can switch back to desktop while hidden. Starting the camera
  // in that zero-width surface gives it an invalid zoom. Keep an existing map.
  onDestroy(() => globe?.dispose());
  $effect(() => {
    if (!active || globe || unavailable) return;
    if (!('WebGL2RenderingContext' in globalThis)) {
      unavailable = true;
      return;
    }
    let pending = true;
    void import('./map/globe').then(({ Globe: Map }) => {
      if (!pending || !active) return;
      const next = new Map(surface);
      globe = next;
      next.observe((current) => { zoom = current; }, (remote) => {
        if (remote) { tileError = true; streets.fail(); }
        else unavailable = true;
      });
    }).catch(() => { if (pending) unavailable = true; });
    return () => { pending = false; };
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
    editing = !editing;
    picking = false;
  }

  function reset(): void {
    selection = null;
    globe?.reset();
    onScope(null);
  }

  function select(pin: MapPin, multiple = false): void {
    selection = pin;
    globe?.focus(pin, multiple);
    surface.focus({ preventScroll: true });
  }

  function applyRules(): void {
    grouping = false;
    selection = null;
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
    if (next !== null || (!label && latitude == null && longitude == null)) void update(next);
    else message = 'Enter a name and valid coordinates.';
  }

</script>

<svelte:window onkeydown={(event) => { if (event.key === 'Escape') picking = false; }} />

<div class="atlas">
  <div class="atlas-surface" role="group" aria-label="3D device map" tabindex="-1" bind:this={surface}></div>
  <div class="atlas-tools">
    <div class="atlas-toolbar">
      <div class="atlas-caption">
        <h2>{district?.name ?? 'Device map'}</h2>
        <span><Odometer value={mapped.length} /> of <Odometer value={devices.length} /> mapped</span>
      </div>
      <div class="atlas-controls" role="group" aria-label="Map controls">
        {#if here !== undefined}
          <FormButton size="sm" tone="ghost" icon="carbon:location" label="Show this computer on the map" onclick={showCurrent} />
        {/if}
        <Locations {pins} {select} deviceName={(id) => byId.get(id)?.name ?? id} edit={() => { editing = false; picking = false; grouping = !grouping; }} />
        <FormButton size="sm" tone="secondary" aria-expanded={editing} onclick={toggleEditor}>Set location</FormButton>
      </div>
    </div>
    {#if unavailable}
      <p class="atlas-unavailable" role="status">The 3D map could not load. Devices are still available.</p>
    {/if}
    {#if grouping}
      <Grouping {shared} {groups} {devices} apply={applyRules} close={() => { grouping = false; }} />
    {:else if editing}
      <form class="atlas-location" onsubmit={save}>
        <div class="atlas-form-actions">
          <label><input type="checkbox" checked={streets.on} onchange={toggleTiles} /> Worldwide streets and 3D buildings</label>
          <span>{streetsDisclosure(capabilities().thisMachine)}</span>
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
          <select aria-label="Device" value={deviceId} required onchange={(event) => { edit(event.currentTarget.value); }}>
            <option value="">Choose a device</option>
            {#each devices as device (device.id)}<option value={device.id}>{device.name}</option>{/each}
          </select>
        </label>
        {#if deviceId}
          {#key deviceId}<Background {shared} device={deviceId} />{/key}
        {/if}
        <label>Category
          <select bind:value={category}>
            <option value="">Automatic</option>
            {#each Object.entries(categories) as [value, item] (value)}<option {value}>{item.label}</option>{/each}
          </select>
        </label>
        {#if reports[deviceId]}
          {@const entry = shared.entries.find((row) => row.deviceId === deviceId)}
          <p>Reported by this device · {entry?.source ?? 'system'} ·
            {#if reports[deviceId]?.approximate}Approximate region{:else}±{Math.ceil(entry?.accuracy ?? 0)} m{/if} · {entry?.observedAt}
            {#if places[deviceId] !== reports[deviceId]} · Using {overrides[deviceId] ? 'shared pin' : 'site'}{:else if overrides[deviceId]} · Away from its shared pin{/if}</p>
        {/if}
        {#if selectedSite}
          {#key selectedSite.id}<SiteAssignment {sites} site={selectedSite} />{/key}
        {/if}
        <label>Location name <input bind:value={label} maxlength="80" /></label>
        <label>Latitude <input type="number" bind:value={latitude} step="any" min="-85" max="85" /></label>
        <label>Longitude <input type="number" bind:value={longitude} step="any" min="-180" max="180" /></label>
        <div class="atlas-form-actions">
          <FormButton size="sm" type="submit">Save to hub</FormButton>
          {#if globe !== undefined && !unavailable && deviceId !== ''}
            <FormButton size="sm" tone="ghost" aria-pressed={picking} onclick={() => { picking = !picking; }}>
              {picking ? 'Cancel picking' : 'Pick on map'}
            </FormButton>
          {/if}
          {#if Object.hasOwn(overrides, deviceId)}
            <FormButton size="sm" tone="ghost" onclick={() => { void update(null); }}>Remove location</FormButton>
          {/if}
        </div>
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
  {#if globe !== undefined}
    {@const map = globe}
    {#each pins as pin (pin.ids[0])}
      <AtlasPin {pin} label={pin.name} attach={(element) => map.marker(element, pin)}
        current={currentId !== null && pin.ids.includes(currentId)} selected={selection !== null && pin.ids.some((id) => selection?.ids.includes(id))}
        devices={byId} {shared} choose={() => { select(pin, pin.groups.length > 1); }} />
    {/each}
  {/if}
  <ZoomControls {globe} {zoom} {reset} />
  <div class="atlas-foot">
    {#if shared.unavailable}<span role="status">Hub map unavailable</span>{/if}
    {#if tileError}<span role="status">Some tiles unavailable. Cached areas still work.</span>{/if}
    {#if selection && !streets.on && !districtAt(selection)}
      <FormButton size="sm" tone="ghost" onclick={() => { grouping = false; editing = true; }}>Enable worldwide detail…</FormButton>
    {/if}
    {#if scoped}
      <FormButton size="sm" tone="ghost" onclick={() => { onScope(null); }}>Show all devices</FormButton>
    {:else if selection !== null}
      <FormButton size="sm" tone="ghost" onclick={() => { if (selection !== null) onScope(selection.ids); }}>
        Show <Odometer value={selection.ids.length} /> {selection.ids.length === 1 ? 'device' : 'devices'} here
      </FormButton>
    {:else if mapped.length === 0}
      <span>Set a location to place a device on the map.</span>
    {/if}
    <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the path comes from resolve(); only the hash is added -->
    <a class="atlas-outside" href="{resolve('/settings')}#settings-outside-connections" tabindex="0">Outside map: {streets.on ? 'on' : 'off'}</a>
    <a href="https://www.naturalearthdata.com/" tabindex="0">Natural Earth</a>
    <a href="https://openfreemap.org/" tabindex="0">OpenFreeMap</a>
    <a href="https://openmaptiles.org/" tabindex="0">OpenMapTiles</a>
    <a href="https://www.openstreetmap.org/copyright" tabindex="0">© OpenStreetMap</a>
  </div>
</div>
