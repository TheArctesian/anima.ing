<script lang="ts">
  import type { Block, Inline } from '../markdown';
  import InlineText from './InlineText.svelte';

  const { table }: { table: Extract<Block, { kind: 'table' }> } = $props();
  const linkOnly = (cell: readonly Inline[]) => cell.length === 1 && cell[0]?.kind === 'link';
  const PAN_STEP = 40;

  function onkeydown(event: KeyboardEvent & { currentTarget: HTMLDivElement }): void {
    const scroll = event.currentTarget;
    if (event.target !== scroll || event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
    if ((event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') || scroll.scrollWidth <= scroll.clientWidth) return;
    event.preventDefault();
    scroll.scrollBy({ left: event.key === 'ArrowLeft' ? -PAN_STEP : PAN_STEP, behavior: 'instant' });
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions (the keyboard can reach and pan the scroll container) -->
<div class="table-scroll" tabindex="0" role="group" aria-label="Scrollable table" data-own-keys {onkeydown}>
  <table>
    <thead>
      <tr>
        {#each table.head as cell, index (index)}
          <th scope="col" class={table.align[index]} class:action={linkOnly(cell)}><InlineText parts={cell} /></th>
        {/each}
      </tr>
    </thead>
    {#if table.rows.length > 0}
      <tbody>
        {#each table.rows as row, index (index)}
          <tr>
            {#each row as cell, column (column)}
              <td class={table.align[column]} class:action={linkOnly(cell)}><InlineText parts={cell} /></td>
            {/each}
          </tr>
        {/each}
      </tbody>
    {/if}
  </table>
</div>

<style>
  .table-scroll {
    min-inline-size: 0;
    max-inline-size: 100%;
    overflow-x: auto;
  }

  .table-scroll:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
  }

  table {
    inline-size: 100%;
    border-collapse: collapse;
  }

  th,
  td {
    min-inline-size: 8ch;
    padding: var(--space-2) var(--space-3);
    border: var(--border-thin) solid var(--border-subtle);
    text-align: start;
    vertical-align: top;
    word-break: normal;
    overflow-wrap: anywhere;
  }

  th {
    background: var(--surface-sunken);
  }

  /* A standalone link can use the cell as its touch target. Links in prose keep their natural line height. */
  @media (any-pointer: coarse) {
    /* Keep the last link above WebKit's overlay scrollbar while it is still visible. */
    .table-scroll:has(tbody tr:last-child .action) { padding-block-end: var(--space-4); }
    .action { padding: 0; }

    .action :global(a) {
      display: grid;
      align-items: center;
      min-inline-size: var(--target-min-touch);
      min-block-size: var(--target-min-touch);
      padding-inline: var(--space-3);
      outline-offset: calc(-1 * var(--border-focus));
    }
  }

  .center {
    text-align: center;
  }

  .end {
    text-align: end;
  }
</style>
