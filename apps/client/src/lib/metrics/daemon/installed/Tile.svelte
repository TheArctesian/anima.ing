<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    label: string;
    value: string;
    detail: string | Snippet;
    /** A change of what the tile says is read out. */
    live?: boolean;
    /** The one action of the tile, a button beside its words. */
    children?: Snippet;
  }

  const { label, value, detail, live = false, children }: Props = $props();
</script>

<div class="tile" role={live ? 'status' : undefined}>
  <span>{label}</span>
  <strong>{value}</strong>
  {#if typeof detail === 'string'}<span>{detail}</span>{:else}{@render detail()}{/if}
  {@render children?.()}
</div>

<style>
  .tile {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-content: start;
    gap: var(--space-1) var(--space-2);
    padding: var(--space-3) var(--space-4);
    background: var(--surface-raised);
    font-size: var(--text-sm);
    line-height: var(--leading-tight);
  }

  .tile > :global(span) {
    grid-column: 1;
    color: var(--text-secondary);
  }

  strong {
    grid-column: 1;
    font-size: var(--text-md);
    font-weight: var(--weight-medium);
  }

  .tile > :global(button) {
    grid-area: 1 / 2 / 4;
    align-self: center;
  }
</style>
