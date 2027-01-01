<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Field from '$lib/forms/field/Field.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import { memoryOf, type Size } from '../offer';
  import { firstSizes, withChosen } from '../suggested/first';
  import Tile from './Tile.svelte';

  interface Props {
    /** The cheapest first. */
    sizes: readonly Size[];
    chosen: Size | undefined;
    currency: string;
    onchoose: (id: string) => void;
  }

  const { sizes, chosen, currency, onchoose }: Props = $props();
  const NAMES = ['Small', 'Medium', 'Large'];
  const group = $props.id();
  let all = $state(false);
  const first = $derived(firstSizes(sizes));
  const shown = $derived(withChosen(first, chosen));
</script>

<div class="sizes" class:single={shown.length === 1} role="radiogroup" aria-label="Size">
  {#each shown as size, index (size.id)}
    <Tile {group} value={size.id} chosen={size.id === chosen?.id} onchoose={() => { onchoose(size.id); }}>
      <span class="card">
        <span class="head"><span class="rack" aria-hidden="true">{#each [0, 1, 2].slice(0, index + 1) as unit (unit)}<i></i>{/each}</span><span class="name"><b>{index < first.length ? NAMES[index] : size.id}</b>{#if index < first.length && NAMES[index] !== size.id}<small>{size.id}</small>{/if}</span></span>
        <span class="parts"><span class="part"><Icon name="carbon:chip" size="sm" />{size.cores} CPU</span>
        <span class="part"><Icon name="carbon:sim-card" size="sm" />{memoryOf(size.memoryMb)} RAM</span>
        {#if size.diskGb > 0}<span class="part"><Icon name="carbon:vmdk-disk" size="sm" />{size.diskGb} GB disk</span>{/if}</span>
        {#if size.monthly !== null}<span class="price">{currency} {size.monthly.toFixed(2)}</span>{/if}
      </span>
    </Tile>
  {/each}
</div>
{#if sizes.length > shown.length}
  <div><FormButton icon="carbon:list" size="sm" tone="ghost" aria-expanded={all} onclick={() => { all = !all; }}>All {sizes.length} sizes</FormButton></div>
{/if}
{#if all}
  <Field label="All sizes">
    {#snippet children(link)}
      <Select wrap {...link} value={chosen?.id} onchange={(event) => { onchoose(event.currentTarget.value); }}>
        {#each sizes as one (one.id)}<option value={one.id}>{one.words}</option>{/each}
      </Select>
    {/snippet}
  </Field>
{/if}

<style>
  .sizes {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-2);
  }

  /* A row for each size: its rack, what it is made of, and its price at the end. */
  .card {
    flex: 1;
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--space-1) var(--space-3);
  }

  .head {
    display: contents;
  }

  /* One unit for small, three for large. */
  .rack {
    grid-row: 1 / 3;
    display: flex;
    flex-direction: column;
    justify-content: end;
    gap: var(--border-focus);
    inline-size: var(--space-8);
    block-size: var(--space-6);
  }

  i {
    block-size: var(--space-1);
    border-radius: var(--radius-sm);
    background: var(--accent);
  }

  .name {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0 var(--space-2);
  }

  small {
    color: var(--text-secondary);
    font-size: var(--text-xs);
  }

  b,
  .price {
    font-weight: var(--weight-medium);
  }

  .parts {
    grid-column: 2;
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1) var(--space-3);
  }

  .part {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    color: var(--text-secondary);
    font-variant-numeric: tabular-nums;
  }

  .price {
    grid-column: 3;
    grid-row: 1 / 3;
    font-variant-numeric: tabular-nums;
  }

  /* With room, a card for each. */
  @container (min-width: 23rem) {
    .sizes:not(.single) {
      grid-template-columns: repeat(auto-fit, minmax(calc(var(--space-16) * 1.75), 1fr));
    }

    .sizes:not(.single) .card {
      grid-template-columns: minmax(0, 1fr);
      gap: var(--space-2);
      padding-block: var(--space-1);
    }

    .sizes:not(.single) .parts {
      flex-direction: column;
    }

    .sizes:not(.single) :is(.rack, .parts, .price) {
      grid-area: auto;
    }
  }
</style>
