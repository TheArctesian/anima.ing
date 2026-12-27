<script lang="ts">
  import Odometer from '$lib/motion/odometer/Odometer.svelte';
  import type { metricsApi } from '$lib/metrics/api';
  import Preview from './inspection/Preview.svelte';
  import Workspace from '../workspace/Workspace.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import { resolve } from '$app/paths';
  import MachineStatus from '../readiness/MachineStatus.svelte';
  import EmptyState from '$lib/states/EmptyState.svelte';
  import ErrorState from '$lib/states/ErrorState.svelte';
  import Load from './inspection/Load.svelte';
  import type { Machine } from '../api';
  import FormButton from '$lib/forms/FormButton.svelte';
  import CleanUpDialog from '../cleanup/CleanUpDialog.svelte';
  import type { CleanUpCalls } from '../cleanup/api';
  import HostingToolbar from '../toolbar/HostingToolbar.svelte';
  import FleetReadiness from '../readiness/FleetReadiness.svelte';
  import { composeAdvertisement, dockerState, setupProblem } from '../readiness/observations';
  import MachineReport from './MachineReport.svelte';
  import { machinePills, repeatedNames, shownMachines } from './shown';
  import type { MachineStore } from './store.svelte';
  import { meterSlots, tallyText, type Tally } from './tallies';

  /**
   * HSE-016 and HSE-017: the machines that can host, read only, each with the status that the Devices page shows and a
   * link to its Hosting page (HSE-018), the meters of the Devices list, its numbers of applications, models and volumes, and the age
   * of its last reading. Its room for a new thing belongs to the OS stream (spare-computer-os.md), and the clusters to
   * clusters.md; this list shows them when those exist, with no empty column before.
   */
  const { store, cleanUp, metrics, openMachine }: {
    store: MachineStore;
    cleanUp?: CleanUpCalls;
    metrics?: Pick<ReturnType<typeof metricsApi>, 'series'>;
    openMachine?: (id: string) => void;
  } = $props();
  let controls = $state<HTMLDivElement>();
  let selection = $state<string | null>(null);
  const readable = (machine: Machine) => !machine.androidNode && store.tallies[machine.id]?.applications.kind === 'counted';
  let cleaning = $state<{ id: string; name: string } | null>(null);
  const needsAttention = (machine: Machine) => machine.androidNode
    ? machine.state !== 'UP' || !!machine.metricsStale
    : machine.state !== 'UP' || setupProblem(machine.setup) !== null
    || store.tallies[machine.id]?.applications.kind === 'unknown';
  const repeated = $derived(repeatedNames(store.machines));
  const query = $derived(store.search.trim().toLowerCase());
  const shown = $derived(shownMachines(store.machines, { search: store.search, show: store.show, sort: store.sort.value }, needsAttention, readable));
  const selected = $derived(shown.find((machine) => machine.id === selection));
  const slots = $derived(meterSlots(store.machines.map((machine) => machine.readings)));
  const COUNTS = [
    ['applications', 'Applications'],
    ['models', 'Models'],
    ['volumes', 'Volumes'],
  ] as const;

  function clearFilters(event: MouseEvent): void {
    store.search = '';
    store.show = 'all';
    // The reset button disappears. Preserve keyboard navigation without opening a touch keyboard.
    if (event.detail === 0) controls?.querySelector<HTMLInputElement>('input[type="search"]')?.focus();
  }
</script>

{#if cleanUp && cleaning}
  <CleanUpDialog calls={cleanUp} machine={cleaning} onClose={() => { cleaning = null; }} />
{/if}

{#if store.status === 'failed'}
  <ErrorState message={store.problem} onRetry={() => void store.load()} />
{:else}
  {#if store.machines.length > 0}
    <div class="totals">
      <FleetReadiness {store} />
      <a href={resolve('/hosting/storage')}>View storage <Icon name="carbon:arrow-right" size="sm" /></a>
    </div>
  {/if}
  <Workspace title={selected?.name ?? ''} subtitle={[selected?.address, selected?.platform].filter(Boolean).join(' · ') || selected?.id}
    open={!!selected} identity={selected?.id ?? ''} onclose={() => { selection = null; }}
    onfull={() => { if (selected) openMachine?.(selected.id); }}>
    {#snippet inspector(full: boolean)}
      {#if selected && !full}
        {#key selected}<Preview machine={selected} {store} {metrics} />{/key}
      {/if}
    {/snippet}
    <div bind:this={controls}>
      <HostingToolbar find="Find by name or ID" bind:search={store.search} pills={machinePills(store.machines, needsAttention, readable)} bind:pill={store.show} sorts={store.sort.choices} bind:sort={store.sort.value}
        readAt={store.readAt} busy={store.status === 'loading'} onrefresh={() => void store.load()} />
    </div>
    {#if store.status === 'ready' && store.machines.length === 0}
      <EmptyState title="No devices to show" line="Add a device to see its Hosting readiness." />
    {:else}
      <!-- svelte-ignore a11y_no_noninteractive_tabindex (Keyboard focus lets the operator scroll the table in a narrow window.) -->
      <div class="fleet" role="region" aria-label="Machine inventory" tabindex="0">
        <table>
          <caption>Machines and Hosting readiness</caption>
          <thead>
            <tr>
              <th scope="col">Machine</th><th scope="col">Status</th><th scope="col">Hosting readiness</th><th scope="col">Load</th>
              {#each COUNTS as [, word] (word)}<th scope="col" class="count">{word}</th>{/each}
              {#if cleanUp}<th scope="col"><span class="visually-hidden">Clean up</span></th>{/if}
            </tr>
          </thead>
          <tbody>
            {#each shown as machine (machine.id)}
              {@const identified = repeated.has(machine.name.toLowerCase()) || machine.id.toLowerCase() === query}
              <tr class:chosen={selection === machine.id}>
                <th scope="row">
                  <button type="button" class="inspect" aria-label={`Inspect ${machine.name}${identified ? ` ${machine.id}` : ''}`} aria-pressed={selection === machine.id}
                    onclick={() => { selection = selection === machine.id ? null : machine.id; }}>
                    <Icon name={machine.androidNode ? 'carbon:mobile' : 'carbon:bare-metal-server'} />
                  </button>
                  <a href={resolve('/hosting/machines/[machine]', { machine: machine.id })} aria-label={identified ? `${machine.name} ${machine.id}` : undefined}>
                    <span>{machine.name}</span>
                  </a>
                  {#if identified}
                    <code title={machine.id}>{machine.id}</code>
                  {/if}
                </th>
                <td class="connectivity">
                  <MachineStatus state={machine.state} />
                  <span class="latest"><MachineReport {machine} readAt={store.readAt} labelled /></span>
                </td>
                <td class="readiness-column">
                  {#if machine.androidNode}
                    <span class="readiness">Android · On-device workloads</span>
                  {:else}
                    {@const tally = store.tallies[machine.id]?.applications}
                    <span class="readiness access" class:blocked={tally?.kind === 'unknown'}>{dockerState(machine, tally)}</span>
                    <span class="readiness">Compose · {composeAdvertisement(store.targets, machine.id)}</span>
                  {/if}
                </td>
                <td class="load"><Load {machine} {slots} /></td>
                {#each COUNTS as [key, word] (key)}
                  {@const tally: Tally = store.tallies[machine.id]?.[key] ?? { kind: 'reading' }}
                  {#if machine.androidNode && key !== 'applications'}
                    <td class="count quiet" data-label={word} aria-label={`${word} not managed on Android`}>—</td>
                  {:else}
                    <td class="count" data-label={word} class:quiet={tally.kind !== 'counted'} title={tally.kind === 'unknown' ? tally.reason : undefined} aria-label={tally.kind === 'counted' ? undefined : `${word}: ${tallyText(tally)}`}><Odometer value={tallyText(tally)} /></td>
                  {/if}
                {/each}
                {#if cleanUp}<td class="cleanup">{#if !machine.androidNode && setupProblem(machine.setup) === null}<FormButton size="sm" tone="ghost" icon="carbon:trash-can" label="Clean up {machine.name}" onclick={() => { cleaning = { id: machine.id, name: machine.name }; }} />{/if}</td>{/if}
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
      {#if store.status === 'ready' && shown.length === 0}
        <div class="empty">
          <span role="status">No machines match these filters.</span>
          <FormButton size="sm" onclick={clearFilters}>Clear filters</FormButton>
        </div>
      {/if}
    {/if}
  </Workspace>
{/if}

<style>
  .totals, .empty {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--space-2) var(--space-4);
    margin-block-end: var(--space-3);
  }
  .totals { margin-block-end: var(--space-5); }
  .totals a, th a {
    position: relative;
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    color: var(--accent);
    text-decoration: none;
    font-size: var(--text-sm);
  }
  .empty { margin-block-start: var(--space-4); color: var(--text-secondary); }
  .fleet { container-type: inline-size; min-inline-size: 0; }
  table {
    display: block;
    inline-size: 100%;
    margin-block-start: var(--space-2);
    border-spacing: 0;
    color: var(--text);
    font-size: var(--text-sm);
  }
  thead, tbody { display: block; }
  tr {
    display: grid;
    position: relative;
    grid-template-columns: minmax(0, 1.2fr) minmax(0, 1fr) minmax(0, 1.35fr) minmax(0, 2fr) 5.5rem 3.5rem 4rem var(--space-8);
    gap: var(--space-3);
    align-items: center;
    padding: var(--space-3) var(--space-2);
    border-block-end: var(--border-thin) solid var(--border-subtle);
  }
  thead tr { color: var(--text-secondary); padding-block: var(--space-2); }
  th, td { min-inline-size: 0; padding: 0; font-weight: var(--weight-regular); text-align: start; overflow-wrap: anywhere; }
  tbody th { display: grid; grid-template-columns: auto minmax(0, 1fr); align-items: center; column-gap: var(--space-1); }
  tbody tr:hover, tbody tr:focus-within { background: var(--surface-hover); }
  tbody tr.chosen { background: var(--surface-selected); box-shadow: inset var(--border-focus) 0 var(--accent); }
  .inspect {
    display: inline-grid;
    place-items: center;
    padding: var(--space-1);
    color: var(--text-secondary);
    border: none;
    background: none;
    cursor: pointer;
  }
  .inspect::after { content: ''; position: absolute; inset: 0; }
  .chosen .inspect { color: var(--accent); }
  th a { color: var(--text); font-weight: var(--weight-medium); font-size: var(--text-md); }
  a:hover { color: var(--accent); text-decoration: underline; }
  code {
    position: relative;
    grid-column: 1 / -1;
    font-family: var(--font-mono);
    font-size: var(--text-xs);
    user-select: all;
    color: var(--text-secondary);
  }
  .readiness, .latest { display: block; color: var(--text-secondary); }
  .latest :global(time) { white-space: normal; }
  .readiness.access { color: var(--text); }
  .readiness.blocked { color: var(--status-warning-text); }
  .count { text-align: end; font-variant-numeric: tabular-nums; }
  .quiet { color: var(--text-secondary); }
  .cleanup { position: relative; justify-self: end; }
  caption, .visually-hidden {
    position: absolute;
    inline-size: 1px;
    block-size: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }
  @container (width < 65rem) {
    tr {
      grid-template-columns: minmax(0, 1.2fr) minmax(0, 1.35fr) minmax(0, 2fr) 7.25rem var(--space-8);
      gap: var(--space-1) var(--space-3);
    }
    thead th:nth-child(2), thead th:nth-child(6), thead th:nth-child(7) { position: absolute; clip-path: inset(50%); }
    thead th:nth-child(5) { font-size: 0; }
    thead th:nth-child(5)::after { content: 'Counts'; font-size: var(--text-sm); }
    tbody th { grid-area: 1 / 1 / 2 / 2; }
    .connectivity { grid-area: 2 / 1 / 4 / 2; }
    .latest { display: inline; margin-inline-start: var(--space-1); }
    .readiness-column { grid-area: 1 / 2 / 4 / 3; }
    .load { grid-area: 1 / 3 / 4 / 4; }
    td.count { grid-column: 4; display: flex; justify-content: space-between; gap: var(--space-1); }
    td.count::before { content: attr(data-label); color: var(--text-secondary); }
    td.count[data-label="Applications"]::before { content: 'Apps'; }
    .cleanup { grid-area: 1 / 5 / 4 / 6; }
  }
  @container (width < 44rem) {
    thead { position: absolute; clip-path: inset(50%); inline-size: 1px; block-size: 1px; overflow: hidden; }
    tr { grid-template-columns: repeat(3, minmax(0, 1fr)); gap: var(--space-2); }
    tbody th { grid-area: 1 / 1 / 2 / 3; }
    .cleanup { grid-area: 1 / 3 / 2 / 4; }
    .connectivity, .readiness-column, .load { grid-area: auto / 1 / auto / -1; }
    .readiness { display: inline; margin-inline-end: var(--space-2); }
    td.count { grid-column: auto; flex-direction: column; text-align: start; }
  }

  @media (max-width: 767.98px) {
    .totals a { min-block-size: var(--target-min-touch); }
  }
</style>
