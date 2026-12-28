<script lang="ts">
  import BrandMark from '$lib/brands/BrandMark.svelte';
  import InventorySummaryLink from '$lib/containers/summary/InventorySummaryLink.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import type { ApplicationRow } from './list';

  /**
   * The first cell of a row of Applications (HSE-002): the mark of its program (HSE-020), its name, which opens an
   * application of several containers, Not managed, and what it is.
   */
  const { row, machineId, open, ontoggle }: { row: ApplicationRow; machineId: string; open: boolean; ontoggle: () => void } = $props();
  const opens = $derived(row.grouped);
  const containers = $derived(`${String(row.containers.length)} container${row.containers.length === 1 ? '' : 's'}`);
  const what = $derived(row.grouped ? `${row.what} · ${containers}` : row.what);
</script>

<span class="who">
  <BrandMark mark={row.mark} size="sm" />
  <span class="identity">
    {#if opens}
      <button type="button" class="open" aria-expanded={open} onclick={ontoggle}>
        <Icon name={open ? 'carbon:chevron-down' : 'carbon:chevron-right'} size="sm" />
        <span>{row.name}</span>
      </button>
    {:else if row.containers[0] !== undefined}
      <span class="lone"><InventorySummaryLink machine={machineId} container={row.containers[0].id} name={row.name} title={row.selectionId} /></span>
    {:else}<span class="lone" title={row.selectionId}>{row.name}</span>{/if}
    <span class="mark">{row.managedApplicationId === null ? 'Not managed' : 'Managed'}</span> <span class="sub" class:image={!opens}>{what}</span>
  </span>
</span>

<style>
  .who {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }

  .identity {
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  .open,
  .lone {
    padding: 0;
    background: none;
    border: 0;
    color: var(--text);
    font: inherit;
    font-weight: var(--weight-medium);
  }

  .open {
    display: inline-flex;
    align-items: center;
    vertical-align: middle;
    gap: var(--space-1);
    min-block-size: var(--target-min-desktop);
    max-inline-size: 100%;
    text-align: start;
    border-radius: var(--radius-sm);
    cursor: pointer;
  }

  .open:hover { color: var(--accent); }
  .open:focus-visible { outline: var(--border-focus) solid var(--focus-ring); }

  @media (width < 48rem), (pointer: coarse) {
    .open {
      min-block-size: var(--target-min-touch);
      min-inline-size: var(--target-min-touch);
    }
  }

  .sub {
    display: block;
    color: var(--text-secondary);
  }

  .image {
    overflow-wrap: anywhere;
  }

  /* The mark is a word with a border that repeats it (MAT-005). */
  .mark {
    display: inline-block;
    white-space: nowrap;
    margin-inline-start: var(--space-2);
    padding: 0 var(--space-2);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-pill);
    color: var(--text-secondary);
  }
</style>
