<script lang="ts">
  import Odometer from '$lib/motion/odometer/Odometer.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import { resolve } from '$app/paths';
  import MachineStatus from '../readiness/MachineStatus.svelte';
  import EmptyState from '$lib/states/EmptyState.svelte';
  import ErrorState from '$lib/states/ErrorState.svelte';
  import Meters from '$lib/devices/list/Meters.svelte';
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
  const { store, cleanUp }: { store: MachineStore; cleanUp?: CleanUpCalls } = $props();
  let cleaning = $state<{ id: string; name: string } | null>(null);
  const needsAttention = (machine: Machine) => machine.androidNode
    ? machine.state !== 'UP' || !!machine.metricsStale
    : machine.state !== 'UP' || setupProblem(machine.setup) !== null
    || store.tallies[machine.id]?.applications.kind === 'unknown';
  const repeated = $derived(repeatedNames(store.machines));
  const query = $derived(store.search.trim().toLowerCase());
  const shown = $derived(shownMachines(store.machines, { search: store.search, show: store.show, sort: store.sort.value }, needsAttention));
  const slots = $derived(meterSlots(store.machines.map((machine) => machine.readings)));
  const COUNTS = [
    ['applications', 'Applications'],
    ['models', 'Models'],
    ['volumes', 'Volumes'],
  ] as const;
</script>

{#if cleanUp && cleaning}
  <CleanUpDialog calls={cleanUp} machine={cleaning} onClose={() => { cleaning = null; }} />
{/if}

{#if store.status === 'failed'}
  <ErrorState message={store.problem} onRetry={() => void store.load()} />
{:else}
  {#if store.machines.length > 0}<FleetReadiness {store} />{/if}
  <HostingToolbar find="Find by name or ID" bind:search={store.search} pills={machinePills(store.machines, needsAttention)} bind:pill={store.show} sorts={store.sort.choices} bind:sort={store.sort.value}
    readAt={store.readAt} busy={store.status === 'loading'} onrefresh={() => void store.load()} />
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
            <tr>
              <th scope="row">
                <a href={resolve('/hosting/machines/[machine]', { machine: machine.id })} aria-label={identified ? `${machine.name} ${machine.id}` : undefined}>
                  <Icon name={machine.androidNode ? 'carbon:mobile' : 'carbon:bare-metal-server'} />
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
              <td class="load"><Meters appCpu={machine.androidNode} readings={machine.readings ?? null} source={machine.metricsSource} compact {slots} /></td>
              {#each COUNTS as [key, word] (key)}
                {@const tally: Tally = store.tallies[machine.id]?.[key] ?? { kind: 'reading' }}
                {#if machine.androidNode && key !== 'applications'}
                  <td class="count quiet" data-label={word} aria-label={`${word} not managed on Android`}>—</td>
                {:else}
                  <td class="count" data-label={word} class:quiet={tally.kind !== 'counted'} title={tally.kind === 'unknown' ? tally.reason : undefined} aria-label={tally.kind === 'counted' ? undefined : `${word}: ${tallyText(tally)}`}><Odometer value={tallyText(tally)} /></td>
                {/if}
              {/each}
              {#if cleanUp}<td class="cleanup">{#if !machine.androidNode && setupProblem(machine.setup) === null}<FormButton size="sm" icon="carbon:trash-can" aria-label="Clean up {machine.name}" onclick={() => { cleaning = { id: machine.id, name: machine.name }; }}>Clean up</FormButton>{/if}</td>{/if}
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
    {#if store.status === 'ready' && shown.length === 0}
      <div class="empty">
        <span role="status">No machines match these filters.</span>
        <FormButton size="sm" onclick={() => { store.search = ''; store.show = 'all'; }}>Clear filters</FormButton>
      </div>
    {/if}
  {/if}
{/if}

<style>
  .empty {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
    justify-content: center;
    padding: var(--space-5);
    color: var(--text-secondary);
  }

  .readiness-column { min-inline-size: 10rem; }

  tbody tr:focus-within, tbody tr:hover { background: var(--surface-hover); }
  tbody th { min-inline-size: 8rem; max-inline-size: 18rem; }
  tbody th a {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    max-inline-size: 100%;
    overflow-wrap: anywhere;
    color: var(--accent);
    text-decoration: none;
    font-size: var(--text-md);
  }

  tbody th a:hover { text-decoration: underline; }
  .readiness.access { color: var(--text); font-weight: var(--weight-medium); }
  .readiness.blocked { color: var(--status-warning-text); }

  .readiness {
    display: block;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .fleet {
    container-type: inline-size;
    min-inline-size: 0;
    overflow-x: auto;
  }

  table {
    inline-size: 100%;
    margin-block-start: var(--space-3);
    border-collapse: separate;
    border-spacing: 0;
    color: var(--text);
    font-size: var(--text-sm);
  }

  caption,
  .visually-hidden {
    position: absolute;
    inline-size: 1px;
    block-size: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }

  th,
  td {
    box-sizing: border-box;
    padding: var(--space-3) var(--space-2);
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
    inline-size: 7rem;
  }

  .load {
    min-inline-size: 13rem;
  }

  .latest { display: block; margin-block-start: var(--space-1); }

  .latest :global(time) { white-space: normal; }

  .connectivity { min-inline-size: 7.5rem; }

  .count {
    text-align: end;
    font-variant-numeric: tabular-nums;
  }

  .quiet {
    color: var(--text-secondary);
  }



  code {
    display: block;
    inline-size: 19ch;
    font-size: var(--text-xs);
    line-height: 1.4;
    user-select: all;
    margin-block-start: var(--space-1);
    overflow-wrap: anywhere;
    color: var(--text-secondary);
    font-family: var(--font-mono);
    font-weight: var(--weight-regular);
  }

  @container (min-width: 66rem) and (max-width: 75rem) {
    th,
    td {
      padding-inline: var(--space-1);
    }

    .connectivity { min-inline-size: 6.5rem; }
    .readiness-column { min-inline-size: 7.25rem; }
    .load { min-inline-size: 12rem; }
  }

  /* HSE-012: keep the reading, readiness and all three workload counts with their machine. */
  @container (width < 66rem) {
    thead {
      position: absolute;
      inline-size: 1px;
      block-size: 1px;
      overflow: hidden;
      clip-path: inset(50%);
    }

    table,
    tbody {
      display: block;
    }

    tbody tr {
      display: grid;
      grid-template-columns: repeat(3, minmax(0, 1fr));
      gap: var(--space-3) var(--space-2);
      padding: var(--space-4);
      margin-block-end: var(--space-3);
      background: var(--surface-raised);
      border-radius: var(--radius-lg);
      border: var(--border-thin) solid var(--border-subtle);
    }

    tbody tr > * {
      min-inline-size: 0;
      padding: 0;
      border: 0;
      overflow-wrap: anywhere;
    }

    tbody th,
    .connectivity,
    .readiness-column,
    .load,
    .cleanup {
      grid-column: 1 / -1;
    }

    tbody th { max-inline-size: none; }
    tbody th a { font-size: var(--text-lg); }
    code { inline-size: auto; }

    .connectivity,
    .readiness-column {
      display: flex;
      flex-wrap: wrap;
      align-items: baseline;
      gap: var(--space-1) var(--space-3);
    }

    .latest { margin: 0; }

    .count { text-align: start; }

    .count::before {
      display: block;
      margin-block-end: var(--space-1);
      color: var(--text-secondary);
      font-size: var(--text-xs);
      content: attr(data-label);
    }

    .cleanup:empty { display: none; }
  }

  @container (40rem <= width < 66rem) {
    tbody tr {
      grid-template-columns: repeat(3, minmax(0, 1fr)) minmax(0, 3fr) minmax(0, 3fr);
      align-items: center;
      gap: var(--space-3) var(--space-4);
    }

    tbody th { grid-column: 1 / 4; }
    .connectivity { grid-column: 4; }
    .readiness-column { grid-column: 5; }
    .load { grid-column: 4; grid-row: 2; }
    .cleanup { grid-column: 5; grid-row: 2; text-align: end; }
    .count { font-size: var(--text-md); }
  }
</style>
