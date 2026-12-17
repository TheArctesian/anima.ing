<script lang="ts">
  import { untrack } from 'svelte';
  import { useHub } from '$lib/hub/context';
  import { createShelf } from '../api';
  import type { Shelf } from '../catalogue';
  let {
    places,
    created,
    busy = $bindable(),
    error = $bindable(),
  }: { places: Shelf[]; created: (s: Shelf) => void; busy: boolean; error: string } = $props();
  const hub = useHub();
  let name = $state('');
  let parent = $state(untrack(() => places[0]?.id ?? ''));
  let latitude = $state<number>();
  let longitude = $state<number>();
  let radius = $state(50);
  let open = $state(false);
  const valid = $derived(
    parent ||
      (latitude != null &&
        latitude >= -90 &&
        latitude <= 90 &&
        longitude != null &&
        longitude >= -180 &&
        longitude <= 180 &&
        Number.isInteger(radius) &&
        radius > 0 &&
        radius <= 100000),
  );
  async function add() {
    if (busy || !valid || !name.trim()) return;
    busy = true;
    const location = parent ? { parentId: parent } : { latitude, longitude, radiusM: radius };
    const result = await hub.request(createShelf, { input: { name: name.trim(), category: 'storage', icon: 'pin', ...location } });
    busy = false;
    if (!result.ok) {
      error = result.error.message;
      return;
    }
    created(result.value.createPlace);
    if (!parent) parent = result.value.createPlace.id;
    name = error = '';
    open = false;
  }
</script>

<details bind:open>
  <summary>Add a place or shelf</summary>
  {#if open}
    <label>New place<input bind:value={name} maxlength="120" /></label>
    <label>
      Inside<select bind:value={parent}>
        <option value="">New top-level place</option>
        {#each places as place (place.id)}<option value={place.id}>{place.title}</option>{/each}
      </select>
    </label>
    {#if !parent}
      <p>Enter the location once. Shelves inside this place use the same coordinates.</p>
      <label>Latitude<input type="number" min="-90" max="90" step="any" bind:value={latitude} /></label>
      <label>Longitude<input type="number" min="-180" max="180" step="any" bind:value={longitude} /></label>
      <label>Radius in metres<input type="number" min="1" max="100000" bind:value={radius} /></label>
    {/if}
    <button type="button" disabled={!valid || !name.trim() || busy} onclick={add}>Create place</button>
  {/if}
</details>
