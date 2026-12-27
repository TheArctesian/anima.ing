<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { HostingStore } from '../store.svelte';

  const { store, inventoryTable, clearSelection, unavailable }: {
    store: HostingStore;
    inventoryTable: HTMLTableElement | undefined;
    clearSelection: () => void;
    unavailable: boolean;
  } = $props();

  const noMachines = $derived(store.places.length === 0 && !store.android?.hosts.length);
  const filtered = $derived(store.search.trim() !== '' || store.machine !== '' || store.show !== 'all');

  function clearFilters() {
    // Otherwise restoring the hidden row can reopen its inspector over the search.
    if (store.open.length) clearSelection();
    store.search = '';
    store.machine = '';
    store.show = 'all';
    // Several workspaces can stay mounted. Return to the toolbar of this inventory.
    inventoryTable?.parentElement?.querySelector<HTMLInputElement>('[role="toolbar"] input[type="search"]')?.focus();
  }
</script>

<div>
  <span role="status">
    {noMachines ? 'No machines available.' : unavailable ? 'Inventory unavailable for this selection.'
      : store.view === 'containers' ? 'No matching containers.' : 'No matching applications.'}
  </span>
  {#if !noMachines && !unavailable && filtered}
    <FormButton size="sm" onclick={clearFilters}>Clear filters</FormButton>
  {/if}
</div>

<style>
  div {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-3);
    color: var(--text-secondary);
  }

  @media (max-width: 767.98px) {
    div :global(button) { min-block-size: var(--target-min-touch); }
  }
</style>
