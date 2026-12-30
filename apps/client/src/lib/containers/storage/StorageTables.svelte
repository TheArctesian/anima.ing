<script lang="ts">
  import { tick } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import EmptyState from '$lib/states/EmptyState.svelte';
  import ErrorState from '$lib/states/ErrorState.svelte';
  import { countWords, imageRows, networkRows, usageLine, type StorageKind } from './rows';
  import type { StorageStore } from './storage.svelte';

  /**
   * HOST-020: the images or the networks of a device, read-only, with the size of each image, the containers that use
   * it, and the space that a clean-up can free. The volumes are in the section Storage of Hosting (HSE-015). Anima
   * removes nothing in stage 1.
   */
  const { store, kind }: { store: StorageStore; kind: StorageKind } = $props();

  const read = $derived(kind === 'networks' ? store.networks : store.storage);
  const table = $derived(
    kind === 'images' ? imageRows(store.storage.value?.images ?? []) : networkRows(store.networks.value ?? []),
  );
  const usage = $derived(kind === 'networks' ? '' : usageLine(store.storage.value?.usage ?? [], kind));

  let actions = $state<HTMLElement>();

  async function retry(): Promise<void> {
    const current = read;
    const focused = actions?.contains(document.activeElement);
    await current.load();
    await tick();
    // The loading state removes Try again. Keep the next action reachable unless focus moved elsewhere.
    if (focused && current === read && document.activeElement === document.body) {
      actions?.querySelector('button')?.focus();
    }
  }
</script>

{#if read.value === null && read.status === 'failed'}
  <div class="problem" bind:this={actions}>
    <ErrorState message={read.problem} onRetry={() => void retry()} />
  </div>
{:else if read.value === null}
  <p class="reading" role="status">Reading the {kind} of the device…</p>
{:else}
  <header class="bar" bind:this={actions}>
    <p class="count" aria-live="polite">{countWords(table.rows.length, kind)}{usage === '' ? '' : `. ${usage}`}</p>
    <FormButton size="sm" icon="carbon:renew" busy={read.status === 'loading'} onclick={() => void read.load()}>Refresh</FormButton>
  </header>
  {#if read.status === 'failed'}
    <!-- The last answer stays below; the reason says why it is not a new one. -->
    <p class="reading" role="alert">{read.problem} Showing the previous results.</p>
  {/if}
  {#if table.rows.length === 0}
    <EmptyState title="No {kind}" line="Docker on this device has none." />
  {:else}
    <table>
      <caption>The {kind} of Docker on this device</caption>
      <thead>
        <tr>{#each table.columns as column (column)}<th scope="col">{column}</th>{/each}</tr>
      </thead>
      <tbody>
        {#each table.rows as row (row.key)}
          <tr>
            <th scope="row" class="text mono" title={row.cells[0]}>{row.cells[0]}</th>
            {#each row.cells.slice(1) as cell, index (index)}<td class="text" data-label={table.columns[index + 1]} title={cell}>{cell}</td>{/each}
          </tr>
        {/each}
      </tbody>
    </table>
  {/if}
{/if}

<style>
  .bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
  }

  .count { flex: 1 1 14rem; }

  .count,
  .reading {
    overflow-wrap: anywhere;
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  table {
    inline-size: 100%;
    table-layout: fixed;
    border-collapse: separate;
    border-spacing: 0;
    color: var(--text);
    font-size: var(--text-sm);
  }

  caption {
    position: absolute;
    inline-size: 1px;
    block-size: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }

  th,
  td {
    box-sizing: border-box;
    block-size: var(--control-lg);
    padding: var(--space-2) var(--space-3);
    overflow-wrap: anywhere;
    border-block-end: var(--border-thin) solid var(--border-subtle);
    font-weight: var(--weight-regular);
    text-align: start;
    vertical-align: middle;
  }

  thead th {
    color: var(--text-secondary);
    font-weight: var(--weight-medium);
  }

  thead th:first-child {
    inline-size: 34%;
  }

  tbody tr:hover {
    background: var(--surface-hover);
  }

  .mono {
    font-family: var(--font-mono);
  }

  @container docker-inventory (max-width: 42rem) {
    .problem :global(button), .bar :global(button) {
      max-inline-size: 100%;
      min-block-size: var(--target-min-touch);
      block-size: auto;
      white-space: normal;
    }

    /* Keep the column headers for screen readers. Repeat each label visually at its value. */
    thead {
      position: absolute;
      inline-size: 1px;
      block-size: 1px;
      overflow: hidden;
      clip-path: inset(50%);
    }

    table, tbody { display: block; }
    tr {
      display: grid;
      grid-template-columns: repeat(auto-fit, minmax(min(100%, 9rem), 1fr));
      gap: var(--space-2) var(--space-3);
      padding-block: var(--space-3);
      border-block-end: var(--border-thin) solid var(--border-subtle);
    }

    .text {
      min-inline-size: 0;
      block-size: auto;
      border: 0;
      padding: 0;
    }

    .mono, td:last-child { grid-column: 1 / -1; }
    .mono { font-weight: var(--weight-medium); }

    td::before {
      display: block;
      content: attr(data-label) / '';
      color: var(--text-secondary);
      font-size: var(--text-xs);
    }
  }
</style>
