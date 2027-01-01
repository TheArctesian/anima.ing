<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Field from '$lib/forms/field/Field.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import { withChosen } from '../suggested/first';
  import { byDistance, here, type Place } from '../suggested/near';
  import PlaceGlobe from './PlaceGlobe.svelte';
  import Tile from './Tile.svelte';

  interface Props {
    label: string;
    places: readonly Place[];
    chosen: string;
    onchoose: (id: string) => void;
  }

  const { label, places, chosen, onchoose }: Props = $props();
  /** The nearest ones; the globe and "All" have the others. */
  const NEAR = 3;
  const group = $props.id();
  let all = $state(false);
  const near = $derived(withChosen(byDistance(places, here()).slice(0, NEAR), places.find((place) => place.id === chosen)));
</script>

<div class="place">
  {#if places.length > 1}<PlaceGlobe {places} {chosen} {onchoose} />{/if}
  <div class="tiles" role="radiogroup" aria-label={label}>
    {#each near as place (place.id)}
      <Tile {group} value={place.id} chosen={place.id === chosen} onchoose={() => { onchoose(place.id); }}><Icon name="carbon:location" size="sm" />{place.name}</Tile>
    {/each}
    {#if places.length > near.length}<FormButton icon="carbon:earth" tone="ghost" aria-expanded={all} onclick={() => { all = !all; }}>All {places.length}</FormButton>{/if}
  </div>
  {#if all}
    <Field label="All places">
      {#snippet children(link)}
        <Select wrap {...link} value={chosen} onchange={(event) => { onchoose(event.currentTarget.value); }}>
          {#each places as place (place.id)}<option value={place.id}>{place.name}</option>{/each}
        </Select>
      {/snippet}
    </Field>
  {/if}
</div>

<style>
  .place {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-2);
  }

  .tiles {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }
</style>
