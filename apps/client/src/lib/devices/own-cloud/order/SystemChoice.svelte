<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import type { Options } from '../api';
  import { firstImages, withChosen } from '../suggested/first';
  import { markOf, shortName } from './system';
  import Tile from './Tile.svelte';

  type Image = Options['images'][number];
  interface Props {
    images: readonly Image[];
    chosen: Image | undefined;
    onchoose: (id: string) => void;
  }

  const { images, chosen, onchoose }: Props = $props();
  const group = $props.id();
  let all = $state(false);
  const shown = $derived(all ? images : withChosen(firstImages(images), chosen));
</script>

<div class="systems" role="radiogroup" aria-label="System">
  {#each shown as image (image.id)}
    <Tile {group} value={image.id} chosen={image.id === chosen?.id} onchoose={() => { onchoose(image.id); }}><Icon name={markOf(image.name)} size="lg" />{shortName(image.name)}</Tile>
  {/each}
  {#if images.length > shown.length || all}<FormButton icon="carbon:list" tone="ghost" aria-expanded={all} onclick={() => { all = !all; }}>{all ? 'Fewer' : `All ${String(images.length)}`}</FormButton>{/if}
</div>

<style>
  .systems {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }
</style>
