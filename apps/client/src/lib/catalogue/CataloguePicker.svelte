<script lang="ts">
  import Select from '$lib/forms/input/Select.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import CatalogueView from './CatalogueView.svelte';
  import type { CatalogueMachine } from './runs';
  import type { CatalogueStore } from './store.svelte';

  /**
   * HSE-022, task H55: the Catalogue as a picker from Install here, with that machine chosen. The search has the focus;
   * the arrow keys move from it into the list and from row to row, and Enter opens an entry. Install stays off with
   * the reason of the hub for an entry that it refuses; else it queues the entry on the chosen machine (task H60).
   */
  let {
    store,
    machines,
    machine = $bindable(),
    open,
    onClose,
  }: { store: CatalogueStore; machines: readonly CatalogueMachine[]; machine: string; open: boolean; onClose: () => void } = $props();

  const chosen = $derived(machines.find((each) => each.id === machine) ?? null);
  $effect(() => {
    if (open) void store.open();
  });
</script>

<Modal {open} reflow dismissible solid title={chosen === null ? 'Install from the catalogue' : `Install on ${chosen.name}`} {onClose} preset="lg">
  <label class="machine">Machine
    <Select wrap bind:value={machine}>
      {#each machines as each (each.id)}<option value={each.id}>{each.name}</option>{/each}
    </Select>
  </label>
  <CatalogueView {store} {machines} picker installOn={chosen === null ? null : { id: chosen.id, name: chosen.name }} />
</Modal>

<style>
  .machine {
    display: flex;
    flex-wrap: wrap;
    flex: none;
    align-items: center;
    gap: var(--space-2);
    margin-block-end: var(--space-3);
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }
</style>
