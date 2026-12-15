<script lang="ts">
  import { resolve } from '$app/paths';
  import type { AddCalls } from '$lib/application-routes/adding/api';
  import RoutesSection from '$lib/application-routes/RoutesSection.svelte';
  import CataloguePicker from '$lib/catalogue/CataloguePicker.svelte';
  import { statusLabel } from '$lib/devices/card/card';
  import FormButton from '$lib/forms/FormButton.svelte';
  import CopyList from '$lib/model-copies/CopyList.svelte';
  import PullCopy from '$lib/model-copies/PullCopy.svelte';
  import ErrorState from '$lib/states/ErrorState.svelte';
  import LoadingState from '$lib/states/LoadingState.svelte';
  import HostingList from '../HostingList.svelte';
  import { MACHINE_TONES } from '../list';
  import type { ComputePolicyCalls } from '../policy/api';
  import ComputePolicyPanel from '../policy/ComputePolicyPanel.svelte';
  import MachineWorkloads from './MachineWorkloads.svelte';
  import MachineReadiness from '../readiness/MachineReadiness.svelte';
  import VolumeList from '../storage/VolumeList.svelte';
  import MachineThresholds from '../thresholds/MachineThresholds.svelte';
  import type { thresholdApi } from '../thresholds/api';
  import HourTiles from './HourTiles.svelte';
  import MachineReport from './MachineReport.svelte';
  import type { MachinePageStore } from './page.svelte';

  /**
   * HSE-018: the Hosting page of one machine: its name, state and device page; Install here and Pull a model here; the
   * tiles of its last hour; then its applications, models, volumes and routes in the rows of their sections.
   */
  const { store, adder, policy, thresholds }: {
    store: MachinePageStore;
    adder: AddCalls;
    policy: ComputePolicyCalls;
    thresholds?: ReturnType<typeof thresholdApi>;
  } = $props();
  let picking = $state(false);
  let chosen = $state('');
  const sections = ['Applications', 'Models', 'Volumes', 'Routes'] as const;

  function install(): void {
    chosen = store.id;
    picking = true;
  }
</script>

{#if store.status === 'failed'}
  <ErrorState message={store.problem} onRetry={() => void store.load()} />
{:else if store.machine === null}
  <LoadingState label="Loading the machine" />
{:else}
  {@const machine = store.machine}
  <header class="head">
    <div class="identity">
      <h2>{machine.name}</h2>
      <span>Device ID <code>{machine.id}</code></span>
    </div>
    <span class="state {MACHINE_TONES[machine.state]}"><span class="dot" aria-hidden="true"></span>{statusLabel(machine.state)}</span>
    <MachineReport {machine} readAt={store.readAt} labelled />
    <a href={resolve('/devices/[id]', { id: machine.id })}>Device page</a>
    {#if !(machine.androidNode || machine.iosNode)}
      <div class="actions">
        <PullCopy store={store.models} chosen={machine.id} label="Pull a model here" />
        <FormButton tone="primary" icon="carbon:add" onclick={install}>Install here</FormButton>
      </div>
    {/if}
  </header>
  {#if (machine.androidNode || machine.iosNode) && store.applications.android}
    <section>
      <h3>Applications</h3>
      <HostingList store={store.applications} />
    </section>
  {/if}
  {#if !(machine.androidNode || machine.iosNode)}<MachineWorkloads {store} {sections} />{/if}
  <MachineReadiness {machine} {store} />
  <HourTiles {store} />
  {#if thresholds}
    {#key machine.id}<MachineThresholds deviceId={machine.id} calls={thresholds} />{/key}
  {/if}
  {#if !(machine.androidNode || machine.iosNode)}
    {#key machine.id}<ComputePolicyPanel deviceId={machine.id} calls={policy} />{/key}
    {#each sections as title (title)}
      <section aria-labelledby="machine-{title.toLowerCase()}">
        <h3 id="machine-{title.toLowerCase()}" tabindex="-1">{title}</h3>
        {#if (title === 'Applications' || title === 'Volumes') && store.dockerSetupProblem !== null}
          <p class="section-note">{store.dockerSetupProblem}</p>
        {:else if title === 'Applications'}
          <HostingList canReadUsage store={store.applications} showConnections showConfiguration oninstall={install} onReadInventory={() => store.readDocker()} />
        {:else if title === 'Models'}
          <CopyList store={store.models} machineDetail />
        {:else if title === 'Volumes'}
          <VolumeList store={store.volumes} machineDetail />
        {:else}
          <RoutesSection store={store.routes} {adder} />
        {/if}
      </section>
    {/each}
    <CataloguePicker store={store.catalogue} machines={store.applications.places.length > 0 ? store.applications.places : [{ ...machine, status: 'failed', problem: store.dockerSetupProblem ?? 'Docker inventory is unavailable.', containers: [] }]} bind:machine={chosen} open={picking} onClose={() => { picking = false; }} />
  {/if}
{/if}

<style>
  .head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
    margin-block-end: var(--space-4);
  }

  .identity {
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  .identity span {
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  code {
    font-family: var(--font-mono);
    user-select: all;
  }

  h2 {
    margin: 0;
    font-family: var(--font-mono);
    font-size: var(--text-xl);
    font-weight: var(--weight-medium);
  }

  h3 {
    margin: var(--space-8) 0 var(--space-3);
    font-size: var(--text-lg);
    font-weight: var(--weight-medium);
  }

  .section-note {
    margin: 0;
    color: var(--text-secondary);
  }

  h3[id] {
    scroll-margin-block-start: var(--space-4);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    margin-inline-start: auto;
  }

  @media (max-width: 767.98px) {
    .actions {
      margin-inline-start: 0;
    }
  }

  a {
    color: var(--accent);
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
</style>
