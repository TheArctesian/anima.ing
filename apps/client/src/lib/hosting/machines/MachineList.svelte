<script lang="ts">
  import { resolve } from '$app/paths';
  import { statusLabel } from '$lib/devices/card/card';
  import EmptyState from '$lib/states/EmptyState.svelte';
  import ErrorState from '$lib/states/ErrorState.svelte';
  import Meters from '$lib/devices/list/Meters.svelte';
  import { MACHINE_TONES } from '../list';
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
  const needsAttention = (machine: Machine) => (machine.androidNode || machine.iosNode)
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
  <HostingToolbar find="Find by name or ID" bind:search={store.search} pills={machinePills(store.machines, needsAttention)} bind:pill={store.show} sorts={store.sort.choices} bind:sort={store.sort.value}
    readAt={store.readAt} busy={store.status === 'loading'} onrefresh={() => void store.load()} />
  {#if store.status === 'ready' || store.machines.length > 0}<FleetReadiness {store} />{/if}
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
                <a href={resolve('/hosting/machines/[machine]', { machine: machine.id })} aria-label={identified ? `${machine.name} ${machine.id}` : undefined}>{machine.name}</a>
                {#if machine.role === 'remote-server'}<span class="latest">Remote server</span>
                {:else if machine.role === 'local-server'}<span class="latest">Local server</span>
                {:else if machine.role === 'workstation'}<span class="latest">Workstation</span>{/if}
                {#if identified}
                  <code title={machine.id}>{machine.id}</code>
                {/if}
              </th>
              <td class="connectivity">
                <span class="state {MACHINE_TONES[machine.state]}"><span class="dot" aria-hidden="true"></span>{statusLabel(machine.state)}</span>
                <span class="latest"><MachineReport {machine} readAt={store.readAt} labelled /></span>
              </td>
              <td class="readiness-column">
                {#if (machine.androidNode || machine.iosNode)}
                  <span class="readiness">{machine.iosNode ? 'iOS · Foreground jobs' : 'Android · On-device workloads'}</span>
                {:else}
                  <span class="readiness">{dockerState(machine, store.tallies[machine.id]?.applications)}</span>
                  <span class="readiness">{composeAdvertisement(store.targets, machine.id)}</span>
                {/if}
              </td>
              <td class="load"><Meters appCpu={machine.androidNode} readings={machine.readings ?? null} source={machine.metricsSource} compact {slots} /></td>
              {#each COUNTS as [key, word] (key)}
                {@const tally: Tally = store.tallies[machine.id]?.[key] ?? { kind: 'reading' }}
                {#if (machine.androidNode || machine.iosNode) && key !== 'applications'}
                  <td class="count quiet" data-label={word} aria-label={`${word} not managed on {machine.iosNode ? 'iOS' : 'Android'}`}>—</td>
                {:else}
                  <td class="count" data-label={word} class:quiet={tally.kind !== 'counted'} title={tally.kind === 'unknown' ? tally.reason : undefined} aria-label={tally.kind === 'counted' ? undefined : `${word}: ${tallyText(tally)}`}>{tallyText(tally)}</td>
                {/if}
              {/each}
              {#if cleanUp}<td class="cleanup">{#if !(machine.androidNode || machine.iosNode) && setupProblem(machine.setup) === null}<FormButton size="sm" icon="carbon:trash-can" aria-label="Clean up {machine.name}" onclick={() => { cleaning = { id: machine.id, name: machine.name }; }}>Clean up</FormButton>{/if}</td>{/if}
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
{/if}

<style>
  .readiness-column { min-inline-size: 7.75rem; }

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
    padding: var(--space-2);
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

  a {
    color: var(--text);
    font-weight: var(--weight-medium);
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

  @container (min-width: 48rem) and (max-width: 85rem) {
    th,
    td {
      padding-inline: var(--space-1);
    }

    .connectivity { min-inline-size: 6.5rem; }
    .readiness-column { min-inline-size: 7.25rem; }
    .load { min-inline-size: 12rem; }
  }

  /* HSE-012: keep the reading, readiness and all three workload counts with their machine. */
  @container (max-width: 767.98px) {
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
      padding-block: var(--space-4);
      border-block-start: var(--border-thin) solid var(--border-subtle);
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
</style>
