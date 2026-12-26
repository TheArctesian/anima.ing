<script lang="ts">
  import { pan } from './pan';
  import type { Block } from '../markdown';
  import InlineText from './InlineText.svelte';

  const { table }: { table: Extract<Block, { kind: 'table' }> } = $props();
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions (the keyboard can reach and pan the scroll container) -->
<div class="table-scroll" tabindex="0" role="group" aria-label="Scrollable table" data-own-keys onkeydown={pan}>
  <table>
    <thead>
      <tr>
        {#each table.head as cell, index (index)}
          <th scope="col" class={table.align[index]}><InlineText parts={cell} /></th>
        {/each}
      </tr>
    </thead>
    {#if table.rows.length > 0}
      <tbody>
        {#each table.rows as row, index (index)}
          <tr>
            {#each row as cell, column (column)}
              <td class={table.align[column]}><InlineText parts={cell} /></td>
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

  .center {
    text-align: center;
  }

  .end {
    text-align: end;
  }
</style>
