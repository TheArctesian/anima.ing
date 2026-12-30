<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    label: string;
    value: string;
    detail?: string | Snippet;
    /** A change of what the tile says is read out. */
    live?: boolean;
    /** Takes the whole row where the card is too narrow for all its tiles. */
    wide?: boolean;
    /** The one action of the tile, beside its words. */
    children?: Snippet;
  }

  const { label, value, detail, live = false, wide = false, children }: Props = $props();
</script>

<div class="tile" class:wide role={live ? 'status' : undefined}>
  <div class="words">
    <span>{label}</span>
    <span class="value">{value}</span>
    {#if typeof detail === 'string'}<span>{detail}</span>{:else}{@render detail?.()}{/if}
  </div>
  {@render children?.()}
</div>

<style>
  .tile {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    min-inline-size: 0;
    padding: var(--space-3) var(--space-4);
    background: var(--surface-raised);
    color: var(--text-secondary);
    font-size: var(--text-sm);
    line-height: var(--leading-tight);
    overflow-wrap: anywhere;
  }

  .words {
    display: flex;
    flex-direction: column;
    align-self: start;
    gap: var(--space-1);
    min-inline-size: 0;
  }

  .value {
    color: var(--text);
    font-size: var(--text-md);
    font-weight: var(--weight-medium);
    font-variant-numeric: tabular-nums;
  }

  @container (inline-size < 34rem) {
    .wide {
      grid-column: 1 / -1;
    }
  }
</style>
