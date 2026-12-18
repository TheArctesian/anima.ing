<script lang="ts">
  import { starfield } from './starfield';
  import { onMount } from 'svelte';
  import type { Globe } from '$lib/devices/atlas/map/globe';
  import { type Location } from './locations';
  import FormButton from '$lib/forms/FormButton.svelte';

  let { provider, stars, locations, selected, counts, active, choose }: {
    provider: boolean;
    stars: boolean;
    locations: Location[];
    selected: Location | undefined;
    counts: Record<string, number>;
    active: string | undefined;
    choose: (location: Location) => void;
  } = $props();
  let surface: HTMLDivElement;
  let globe = $state.raw<Globe>();
  let unavailable = $state(false);
  let zoom = $state(1);

  onMount(() => {
    let closed = false;
    if (typeof WebGL2RenderingContext === 'undefined') {
      unavailable = true;
      return;
    }
    void import('$lib/devices/atlas/map/globe').then(({ Globe: Atlas }) => {
      if (closed) return;
      globe = new Atlas(surface, true);
      globe.observe((value) => { zoom = value; }, () => { unavailable = true; });
    }).catch(() => { unavailable = true; });
    return () => { closed = true; globe?.dispose(); };
  });

  $effect(() => {
    const place = selected?.place;
    if (place) globe?.focus(place);
  });

  function marker(city: Location) {
    return (element: HTMLElement) => city.place ? globe?.marker(element, city.place) : undefined;
  }
</script>

<div class="atlas">
  {#if stars && !unavailable}<canvas aria-hidden="true" {@attach starfield}></canvas>{/if}
  <div class="surface" bind:this={surface}></div>
  {#if unavailable}
    <p class="fallback">3D map unavailable. Use the location list to choose a node.</p>
  {:else}
    {#if globe}
      {#each locations as city (city.id)}
        {#if city.place}
          {@const description = city.city + ', ' + city.nation + (counts[city.id] ? ' · View nodes' : provider ? ' · Rent' : ' · View location')}
          <button class="pin" class:rent={!counts[city.id]} class:chosen={selected?.id === city.id || active === city.id}
            aria-label={description} title={description} onclick={() => choose(city)} {@attach marker(city)}>
            <i></i><span>{city.city}</span>
          </button>
        {/if}
      {/each}
    {/if}
    <div class="zoom">
      <FormButton icon="carbon:add" label="Zoom in" aria-disabled={zoom >= 19} onclick={() => globe?.zoomBy(1)} />
      <FormButton icon="carbon:subtract" label="Zoom out" aria-disabled={zoom <= 1} onclick={() => globe?.zoomBy(-1)} />
      <FormButton icon="carbon:earth" label="Reset globe" onclick={() => globe?.reset()} />
    </div>
    <div class="legend">
      <span><i></i>Nodes</span><span class="rent"><i></i>{provider ? 'Rent' : 'Locations'}</span>
    </div>
    {#if zoom >= 5}
      <a class="credit" href="https://www.openstreetmap.org/copyright" target="_blank" rel="noreferrer">© OpenStreetMap contributors</a>
    {/if}
  {/if}
</div>

<style>
  .atlas { --pin-base: var(--surface-base); position: relative; overflow: hidden; background: var(--surface-sunken); min-block-size: 0; }
  canvas { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; }
  .surface { position: absolute; inset: 0 0 0 var(--map-inset, 0px); }
  .pin { display: flex; align-items: center; border: 0; background: transparent; cursor: pointer; padding: var(--space-1); }
  i { display: block; inline-size: 0.62rem; block-size: 0.62rem; border-radius: 50%; background: var(--accent); border: 2px solid var(--pin-base); }
  .rent i { background: var(--pin-base); border-color: var(--accent); }
  .legend span { display: flex; align-items: center; gap: var(--space-2); }
  .pin span { display: none; position: absolute; bottom: 100%; left: 50%; transform: translateX(-50%); }
  .chosen, .pin:hover, .pin:focus-visible { z-index: var(--layer-popover); }
  .chosen span, .pin:hover span, .pin:focus-visible span { display: block; }
  .pin span, .legend { color: var(--text); background: var(--surface-overlay); padding: var(--space-2) var(--space-3); border-radius: var(--radius-md); font-size: var(--text-sm); white-space: nowrap; }
  .zoom, .legend { position: absolute; display: flex; gap: var(--space-2); bottom: var(--space-4); }
  .zoom { right: var(--space-4); flex-direction: column; }
  .legend { left: calc(var(--map-inset, 0px) + var(--space-4)); right: var(--space-4); width: fit-content; max-width: calc(100% - 6rem); flex-wrap: wrap; gap: var(--space-3); font-size: var(--text-xs); }
  .credit { position: absolute; right: var(--space-3); top: var(--space-1); background: var(--surface-base); font-size: var(--text-xs); }
  .fallback { position: absolute; top: 40%; inset-inline: var(--map-inset, 0px) 0; text-align: center; }
</style>
