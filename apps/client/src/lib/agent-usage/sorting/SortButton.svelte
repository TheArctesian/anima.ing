<script lang="ts" generics="Column extends string">
  import Icon from '$lib/icons/Icon.svelte';
  import type { SortColumn, SortOrder } from './sorting';

  interface Props {
    column: SortColumn<Column>;
    order: SortOrder<Column> | null;
    onSort: (column: SortColumn<Column>) => void;
  }

  const { column, order, onSort }: Props = $props();
  const way = $derived(order?.column === column.column ? order.way : null);
</script>

<!-- The words of a heading that sorts its table on a click (AU-13); the heading cell holds `aria-sort`. The arrow stands in
     the padding of the cell, beside the words, so it takes no width and a heading does not move when its table sorts. -->
<button type="button" class:numeric={column.numeric} onclick={() => { onSort(column); }}>
  <span>{column.label}</span>
  <span class="arrow" class:shown={way !== null} class:down={way === 'descending'} aria-hidden="true"><Icon name="carbon:arrow-up" size="sm" /></span>
</button>

<style>
  button {
    position: relative;
    padding: 0;
    border: 0;
    background: transparent;
    color: inherit;
    font: inherit;
    letter-spacing: inherit;
    text-align: inherit;
    cursor: pointer;
  }

  .arrow {
    display: inline-flex;
    position: absolute;
    inset-block-start: 50%;
    inset-inline-start: calc(100% + var(--space-1) / 2);
    translate: 0 -50%;
    visibility: hidden;
    pointer-events: none;
  }

  /* A number heading stands at the end of its cell, so its arrow goes before its words. */
  button.numeric .arrow {
    inset-inline: auto calc(100% + var(--space-1) / 2);
  }

  button:hover {
    color: var(--text);
  }

  button:focus-visible {
    outline: var(--border-focus) solid var(--accent);
    outline-offset: var(--border-focus);
  }

  .arrow.shown,
  button:hover .arrow {
    visibility: visible;
  }

  button:hover .arrow:not(.shown) {
    opacity: var(--opacity-disabled);
  }

  .arrow.down {
    rotate: 180deg;
  }
</style>
