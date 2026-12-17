<script lang="ts">
  import Odometer from '$lib/motion/odometer/Odometer.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import ConfirmModal from '$lib/forms/modal/ConfirmModal.svelte';
  import HostingToolbar from '$lib/hosting/toolbar/HostingToolbar.svelte';
  import ErrorState from '$lib/states/ErrorState.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import CopyKeep from './CopyKeep.svelte';
  import CopyDetail from './CopyDetail.svelte';
  import PullCopy from './PullCopy.svelte';
  import RuntimeValidation from './RuntimeValidation.svelte';
  import { copyPills, machineGroups, shownCopies, type CopyRow } from './rows';
  import type { CopiesStore } from './store.svelte';

  /**
   * HSE-013: the copies of the models in one list, one group for each machine as HSE-002; each row names its place
   * (HSE-014). A row has its state, the progress of a pull that runs (PULL-007), the reason of a failure, and Remove
   * (PULL-009). The selected copy's details show its observed load and memory policy controls (FIT-022, FIT-023).
   */
  const { store, machineDetail = false }: { store: CopiesStore; machineDetail?: boolean } = $props();

  const groups = $derived(machineGroups(shownCopies(store.copies, store.search, store.show), store.machine, store.sort.value));
  const places = $derived(machineGroups(store.copies, ''));
  const instance = $props.id();
  const detailsId = `${instance}-copy-details`;
  let selected = $state('');
  const copy = $derived(store.copies.find((entry) => entry.id === selected));
  let removalCycle = $state(0);
  let removing = $state.raw<{ readonly id: string; readonly address: string; readonly machine: string } | null>(null);
  const removalCopy = $derived(store.copies.find((entry) => entry.id === removing?.id));
  const removalMessage = $derived(removalCopy?.origin === 'FOUND'
    ? 'Anima releases its reference to this copy. The source files and the library entry stay available.'
    : 'The machine cancels any active download and removes the files of this copy. The library entry and copies on other machines stay available.');

  function closeRemoval(): void {
    removing = null;
    removalCycle += 1;
  }

  async function confirmRemoval() {
    const target = removing;
    if (target === null) return { ok: false as const, error: { code: 'NOT_FOUND' as const, message: 'Select a copy to remove.' } };
    const result = await store.remove(target.id);
    if (result.ok && removing === target) closeRemoval();
    return result;
  }
</script>

{#if store.status === 'failed'}
  <ErrorState message={store.problem} onRetry={() => void store.load()} />
{:else}
  <HostingToolbar find="Find a model" bind:search={store.search} pills={copyPills(store.copies)} bind:pill={store.show} machines={machineDetail ? undefined : places} bind:machine={store.machine}
    sorts={store.sort.choices} bind:sort={store.sort.value} readAt={store.readAt} busy={store.status === 'loading'} onrefresh={() => void store.load()}>
    {#snippet action()}{#if !machineDetail}<PullCopy {store} />{/if}{/snippet}
  </HostingToolbar>
  {#if store.keepRefusal !== ''}<p class="failure" role="alert">{store.keepRefusal}</p>{/if}
  {#if store.removalNotice !== ''}<p class="notice" role="status">{store.removalNotice}</p>{/if}
  {#if store.status === 'ready' && store.copies.length === 0}
    <p class="empty">{machineDetail ? 'This machine has no model copies.' : 'No machine has a model. Pull one: the machine downloads it from its source and checks each file.'}</p>
  {:else if store.status === 'ready' && groups.length === 0}
    <p class="empty">No model matches the search and the choice.</p>
  {:else}
    <div class="copies">
    <table>
      <caption>The models on each machine</caption>
      <thead>
        <tr><th scope="col">Model</th><th scope="col">State</th><th scope="col"><span class="hidden">Actions</span></th></tr>
      </thead>
      {#each groups as group (group.id)}
        <tbody>
          <tr class="group">
            <th scope="rowgroup" colspan="3"><span class="name"><Icon name="carbon:bare-metal-server" /> {group.name}</span> <span class="summary">{group.summary}</span></th>
          </tr>
          {#each group.rows as row (row.id)}
            <tr class:chosen={selected === row.id} class:wash={row.tone === 'down'} class={row.tone}>
              <th scope="row">
                <button type="button" class="address" aria-expanded={selected === row.id} aria-controls={selected === row.id ? detailsId : undefined}
                  aria-label="Details for {row.address} on {group.name}" onclick={() => { selected = selected === row.id ? '' : row.id; }}>
                  <span>{row.address}</span><Icon name={selected === row.id ? 'carbon:chevron-down' : 'carbon:chevron-right'} size="sm" />
                </button> <span class="sub">{row.what}</span>
              </th>
              <td>{@render state(row)}</td>
              <td class="action">
                {#if !row.removing}
                  <FormButton size="sm" tone="ghost" aria-label="Remove {row.address} from {group.name}" onclick={() => { removing = { id: row.id, address: row.address, machine: group.name }; }}>Remove</FormButton>
                {/if}
              </td>
            </tr>
            {#if copy?.id === row.id}
              <tr class="detail" id={detailsId}><td colspan="3">
                <CopyDetail {copy} id={`${detailsId}-overview`} />
                {#if copy.state === 'DOWNLOADED' || copy.state === 'VALIDATING' || copy.state === 'VALIDATED'}
                  <RuntimeValidation {copy} {store} />
                {/if}
                <CopyKeep {copy} {store} />
              </td></tr>
            {/if}
          {/each}
        </tbody>
      {/each}
    </table>
    </div>
  {/if}
{/if}

{#snippet state(row: CopyRow)}
  <span class="state {row.tone}"><span class="dot" aria-hidden="true"></span>{row.state}</span>
  {#if row.percent !== null}
    <progress max="100" value={row.percent} aria-label="Download of {row.address}"></progress>
    <span class="sub"><Odometer value={row.progress} /></span>
  {/if}
  {#if row.reason !== ''}<span class="sub reason">{row.reason}</span>{/if}
  {#if row.load !== ''}<span class="sub load">{row.load}</span>{/if}
{/snippet}

{#key removalCycle}
  <ConfirmModal
    solid
    open={removing !== null}
    title="Remove {removing?.address ?? ''} from {removing?.machine ?? ''}?"
    body={removalMessage}
    confirmLabel="Remove"
    onConfirm={confirmRemoval}
    onCancel={closeRemoval}
  />
{/key}

<style>
  .empty {
    margin: var(--space-4) 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  table {
    inline-size: 100%;
    table-layout: fixed;
    margin-block-start: var(--space-3);
    border-collapse: separate;
    border-spacing: 0;
    color: var(--text);
    font-size: var(--text-sm);
  }

  caption,
  .hidden {
    position: absolute;
    inline-size: 1px;
    block-size: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }

  th,
  td {
    box-sizing: border-box;
    padding: var(--space-2) var(--space-3);
    border-block-end: var(--border-thin) solid var(--border-subtle);
    font-weight: var(--weight-regular);
    text-align: start;
    vertical-align: middle;
  }

  thead th {
    color: var(--text-secondary);
    font-weight: var(--weight-medium);
  }

  thead th:nth-child(2) {
    inline-size: 40%;
  }

  thead th:nth-child(3) {
    inline-size: calc(var(--control-lg) * 4);
  }

  .action {
    text-align: end;
    white-space: nowrap;
  }

  .chosen > * { background: var(--accent-tint); }
  .chosen > th { box-shadow: inset var(--space-1) 0 var(--accent); }
  .detail > td { background: var(--surface-raised); padding: var(--space-4); }
  .group th {
    background: var(--surface-sunken);
    color: var(--text-secondary);
    font-weight: var(--weight-medium);
  }

  .name {
    color: var(--text);
  }

  .summary {
    margin-inline-start: var(--space-3);
    font-weight: var(--weight-regular);
  }

  .address {
    display: inline-flex;
    gap: var(--space-1);
    align-items: center;
    max-inline-size: 100%;
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--text);
    font-family: var(--font-mono);
    font-size: inherit;
    font-weight: var(--weight-medium);
    text-align: start;
    cursor: pointer;
  }

  .address span {
    overflow-wrap: anywhere;
  }

  .address:hover span {
    text-decoration: underline;
  }

  .copies { container-type: inline-size; }

  .sub {
    display: block;
    color: var(--text-secondary);
  }

  .reason,
  .failure {
    color: var(--status-down);
  }

  .failure,
  .notice {
    margin: var(--space-3) 0 0;
    font-size: var(--text-sm);
  }

  /* A copy that failed has the wash of its status, as in Applications (HSE-002). */
  .wash.down {
    background: var(--status-down-wash);
  }

  progress {
    display: block;
    inline-size: 100%;
    block-size: var(--space-1);
    margin-block: var(--space-1);
    accent-color: var(--accent);
  }

  .state {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    white-space: nowrap;
  }

  /* The dot repeats the word beside it; colour is never the only sign (MAT-005). */
  .dot {
    inline-size: var(--space-2);
    block-size: var(--space-2);
    border-radius: var(--radius-pill);
    background: var(--status-unknown);
  }

  .up .dot {
    background: var(--status-up);
  }

  .down .dot {
    background: var(--status-down);
  }

  .warning .dot {
    background: var(--status-warning);
  }
  @container (max-width: 36rem) {
    table, tbody, .detail, .detail > td { display: block; }
    thead { display: none; }
    tr:not(.detail) {
      display: grid;
      grid-template-columns: minmax(0, 1fr) auto;
      align-items: center;
      border-block-end: var(--border-thin) solid var(--border-subtle);
    }
    tr:not(.detail) > * { border: 0; min-inline-size: 0; }
    tr:not(.detail) > th { grid-column: 1 / -1; overflow-wrap: anywhere; }
    th,
    td {
      padding-inline: var(--space-2);
    }


    .action,
    .state {
      white-space: normal;
    }
  }
</style>
