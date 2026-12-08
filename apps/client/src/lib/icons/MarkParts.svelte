<svelte:options namespace="svg" />

<script lang="ts">
  import IconParts from './IconParts.svelte';
  import { tileShown, type IconShape } from './icons';

  interface Props {
    shape: IconShape;
  }

  const { shape }: Props = $props();
</script>

<!-- The parts of one icon inside its svg. A colour mark under 3:1 on the surface sits on a tile in that appearance, and
     shrinks to leave the tile a margin (UI-014). -->
{#if shape.tile}
  <g style:--tile-shown={tileShown(shape.tile)}>
    <rect class="tile tile-{shape.tile.shade}" width={shape.width} height={shape.height} rx={shape.width / 5} />
    <g class="on-tile">
      <IconParts parts={shape.parts} />
    </g>
  </g>
{:else}
  <IconParts parts={shape.parts} />
{/if}

<style>
  .tile {
    opacity: var(--tile-shown);
  }

  .tile-light {
    fill: var(--mark-tile-light);
  }

  .tile-dark {
    fill: var(--mark-tile-dark);
  }

  .on-tile {
    transform-box: view-box;
    transform-origin: center;
    transform: scale(calc(1 - 0.25 * var(--tile-shown)));
  }
</style>
