<script lang="ts">
  import { onMount } from 'svelte';
  import type { Globe } from '$lib/devices/atlas/map/globe';
  import type { Point } from '../suggested/cities';
  import { pointOfPlace, type Place } from '../suggested/near';

  interface Props {
    places: readonly Place[];
    chosen: string;
    onchoose: (id: string) => void;
  }

  /**
   * The globe of Devices with a pin on each place. It turns to the chosen one by itself and takes no drag, so a finger
   * scrolls the page over it. The tiles below have the same places, so the pins are only for a pointer.
   */
  const { places, chosen, onchoose }: Props = $props();
  let surface = $state<HTMLDivElement>();
  let globe = $state.raw<Globe>();
  let shown = $state(typeof WebGL2RenderingContext !== 'undefined');
  const pins = $derived(places.flatMap((place) => {
    const point = pointOfPlace(place);
    return point === null ? [] : [{ ...place, point }];
  }));
  const facing = $derived(pins.find((pin) => pin.id === chosen) ?? pins[0]);
  const placed = (name: string, [latitude, longitude]: Point) => ({ name, latitude, longitude });

  onMount(() => {
    let closed = false;
    if (shown) {
      void import('$lib/devices/atlas/map/globe').then(({ Globe: Atlas }) => {
        if (closed || surface === undefined) return;
        globe = new Atlas(surface, true);
        globe.observe(() => undefined, () => { shown = false; });
      }).catch(() => { shown = false; });
    }
    return () => { closed = true; globe?.dispose(); };
  });

  $effect(() => { if (facing !== undefined) globe?.face({ latitude: facing.point[0], longitude: facing.point[1] }); });

  const marker = (name: string, point: Point) => (element: HTMLElement) => globe?.marker(element, placed(name, point));
</script>

{#if shown && pins.length > 0}
  <div class="globe" aria-hidden="true">
    <div class="surface" bind:this={surface}></div>
    {#if globe !== undefined}
      {#each pins as pin (pin.id)}
        <button type="button" tabindex="-1" class:chosen={pin.id === chosen} title={pin.name} onclick={() => { onchoose(pin.id); }} {@attach marker(pin.name, pin.point)}><i></i></button>
      {/each}
    {/if}
  </div>
{/if}

<style>
  .globe {
    position: relative;
    /* A pin never comes over the price bar. */
    isolation: isolate;
    block-size: calc(var(--space-16) * 3);
    overflow: hidden;
    border-radius: var(--radius-panel);
    background: var(--surface-sunken);
  }

  @container (max-width: 22rem) {
    .globe {
      block-size: calc(var(--space-16) * 2.25);
    }
  }

  .surface {
    position: absolute;
    inset: 0;
    pointer-events: none;
  }

  .surface :global(*) {
    pointer-events: none;
  }

  button {
    display: grid;
    place-items: center;
    inline-size: var(--target-min-desktop);
    block-size: var(--target-min-desktop);
    padding: 0;
    border: 0;
    background: none;
    cursor: pointer;
    pointer-events: auto;
  }

  i {
    inline-size: var(--space-3);
    block-size: var(--space-3);
    border: var(--border-focus) solid var(--accent);
    border-radius: var(--radius-pill);
    background: var(--surface-base);
    transition: scale var(--duration-fast) var(--ease-enter);
  }

  button:hover i {
    scale: 1.2;
  }

  .chosen {
    z-index: var(--layer-sticky);
  }

  .chosen i {
    inline-size: var(--space-4);
    block-size: var(--space-4);
    background: var(--accent);
    box-shadow: 0 0 0 var(--space-1) var(--accent-tint);
  }
</style>
