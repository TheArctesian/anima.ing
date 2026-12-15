<script lang="ts">
  import { onMount } from 'svelte';
  import AtlasPin from './AtlasPin.svelte';
  import type { Globe } from './map/globe';
  import { MAX_ZOOM, MIN_ZOOM } from './map/zoom';
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { CardDevice } from '../api';
  import { pinsFor, placement, readPlacements, writePlacements, type MapPin, type Placement } from './placements';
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
  let places = $derived(readPlacements(storageKey));
  let selection = $state<MapPin | null>(null);
  let globe = $state.raw<Globe>();
  let zoom = $state(1);
  let unavailable = $state(false);
  let surface: HTMLDivElement;
  let locations: HTMLDetailsElement;
  let editing = $state(false);
  let picking = $state(false);
  let deviceId = $state('');
  let label = $state('');
  let latitude = $state<number>();
  let longitude = $state<number>();
  let message = $state('');
  const mapped = $derived(devices.filter((device) => Object.hasOwn(places, device.id)));
  const byId = $derived(new Map(devices.map((device) => [device.id, device])));
  const pins = $derived(pinsFor(mapped.map((device) => device.id), places, 2 ** Math.max(0, Math.floor(zoom) - 2)));
  const here = $derived(mapped.find((device) => device.id === currentId));
  const district = $derived(zoom < 9 ? null : districtAt(selection ?? undefined));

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
      next.observe((current) => { zoom = current; }, () => { unavailable = true; });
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
    editing = !editing;
    picking = false;
  }

  function reset(): void {
    selection = null;
    globe?.reset();
    onScope(null);
  }

  function select(pin: MapPin): void {
    selection = pin;
    const sites = new Set(pin.ids.map((id) => places[id]?.name));
    globe?.focus(pin, sites.size > 1);
    if (locations.contains(document.activeElement) || surface.contains(document.activeElement)) surface.focus({ preventScroll: true });
    locations.open = false;
  }

  function showCurrent(): void {
    if (here === undefined) return;
    const place = places[here.id];
    if (place !== undefined) select({ ...place, ids: [here.id] });
  }

  function edit(id: string): void {
    const known = Object.hasOwn(places, id) ? places[id] : undefined;
    picking = false;
    deviceId = id;
    label = known?.name ?? '';
    latitude = known?.latitude;
    longitude = known?.longitude;
    message = '';
  }

  function update(next: Placement | null): void {
    if (!devices.some((device) => device.id === deviceId)) return;
    const entries = Object.entries(places).filter(([id]) => id !== deviceId);
    if (next !== null) entries.push([deviceId, next]);
    const updated = Object.fromEntries(entries);
    if (!writePlacements(storageKey, updated)) {
      message = 'Location could not be saved on this computer.';
      return;
    }
    places = updated;
    reset();
    editing = false;
    picking = false;
  }

  function save(event: SubmitEvent): void {
    event.preventDefault();
    const next = placement(label, latitude ?? Number.NaN, longitude ?? Number.NaN);
    if (next !== null) update(next);
    else message = 'Enter a name and valid coordinates.';
  }

  function locationLabel(pin: MapPin): string {
    const names = new Set(pin.ids.map((id) => places[id]?.name));
    return names.size > 1 ? districtAt(pin)?.name ?? 'Nearby locations' : pin.name;
  }
</script>

<svelte:window onkeydown={(event) => { if (event.key === 'Escape') picking = false; }} />

<div class="atlas">
  <div class="atlas-toolbar">
    <div class="atlas-caption">
      <h2>{district?.name ?? 'Device map'}</h2>
      <span>{mapped.length} of {devices.length} mapped</span>
    </div>
    <div class="atlas-controls" role="group" aria-label="Map controls">
      {#if here !== undefined}
        <FormButton size="sm" tone="ghost" icon="carbon:location" label="Show this computer on the map" onclick={showCurrent} />
      {/if}
      <FormButton size="sm" tone="ghost" icon="carbon:subtract" label="Zoom out" aria-disabled={globe === undefined || zoom <= MIN_ZOOM} onclick={() => { globe?.zoomBy(-1); }} />
      <FormButton size="sm" tone="ghost" icon="carbon:add" label="Zoom in" aria-disabled={globe === undefined || zoom >= MAX_ZOOM} onclick={() => { globe?.zoomBy(1); }} />
      <FormButton size="sm" tone="ghost" onclick={reset}>World</FormButton>
      <details class="atlas-locations" bind:this={locations}>
        <summary>Locations</summary>
        <div>
          {#each pins as pin (pin.ids[0])}
            <FormButton size="sm" tone="ghost" onclick={() => { select(pin); }}>{locationLabel(pin)} · {pin.ids.length}</FormButton>
          {:else}
            <p>No mapped devices</p>
          {/each}
        </div>
      </details>
      <FormButton size="sm" tone="secondary" aria-expanded={editing} onclick={toggleEditor}>Set location</FormButton>
    </div>
  </div>
  <div class="atlas-surface" role="group" aria-label="3D device map" tabindex="-1" bind:this={surface}></div>
  {#if globe !== undefined}
    {@const map = globe}
    {#each pins as pin (pin.ids[0])}
      <AtlasPin {pin} label={locationLabel(pin)} attach={(element) => map.marker(element, pin)}
        current={currentId !== null && pin.ids.includes(currentId)} selected={selection?.name === pin.name}
        devices={byId} choose={select} />
    {/each}
  {/if}
  {#if unavailable}
    <p class="atlas-unavailable" role="status">The 3D map could not load. Devices are still available.</p>
  {/if}
  <div class="atlas-foot">
    {#if scoped}
      <FormButton size="sm" tone="ghost" onclick={() => { onScope(null); }}>Show all devices</FormButton>
    {:else if selection !== null}
      <FormButton size="sm" tone="ghost" onclick={() => { if (selection !== null) onScope(selection.ids); }}>
        Show {selection.ids.length} {selection.ids.length === 1 ? 'device' : 'devices'} here
      </FormButton>
    {:else if mapped.length === 0}
      <span>Set a location to place a device on the map.</span>
    {/if}
    <a href="https://www.naturalearthdata.com/" tabindex="0">Natural Earth</a>
    <a href="https://openfreemap.org/" tabindex="0">OpenFreeMap</a>
    <a href="https://openmaptiles.org/" tabindex="0">OpenMapTiles</a>
    <a href="https://www.openstreetmap.org/copyright" tabindex="0">© OpenStreetMap</a>
  </div>
  {#if editing}
    <form class="atlas-location" onsubmit={save}>
      <label><span>Device</span>
        <select aria-label="Device" value={deviceId} required onchange={(event) => { edit(event.currentTarget.value); }}>
          <option value="">Choose a device</option>
          {#each devices as device (device.id)}<option value={device.id}>{device.name}</option>{/each}
        </select>
      </label>
      <label>Location name <input bind:value={label} maxlength="80" required /></label>
      <label>Latitude <input type="number" bind:value={latitude} step="any" min="-85" max="85" required /></label>
      <label>Longitude <input type="number" bind:value={longitude} step="any" min="-180" max="180" required /></label>
      <div class="atlas-form-actions">
        <FormButton size="sm" type="submit">Save on this computer</FormButton>
        {#if globe !== undefined && !unavailable && deviceId !== ''}
          <FormButton size="sm" tone="ghost" aria-pressed={picking} onclick={() => { picking = !picking; }}>
            {picking ? 'Cancel picking' : 'Pick on map'}
          </FormButton>
        {/if}
        {#if Object.hasOwn(places, deviceId)}
          <FormButton size="sm" tone="ghost" onclick={() => { update(null); }}>Remove location</FormButton>
        {/if}
      </div>
      {#if picking}<p role="status">Click the map to fill the coordinates.</p>{/if}
      {#if message !== ''}<p role="alert">{message}</p>{/if}
    </form>
  {/if}
</div>
