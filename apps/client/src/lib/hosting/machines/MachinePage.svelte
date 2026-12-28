<script lang="ts">
  import { tick } from 'svelte';
  import { resolve } from '$app/paths';
  import type { AddCalls } from '$lib/application-routes/adding/api';
  import RoutesSection from '$lib/application-routes/RoutesSection.svelte';
  import CataloguePicker from '$lib/catalogue/CataloguePicker.svelte';
  import MachineStatus from '../readiness/MachineStatus.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import CopyList from '$lib/model-copies/CopyList.svelte';
  import PullCopy from '$lib/model-copies/PullCopy.svelte';
  import ErrorState from '$lib/states/ErrorState.svelte';
  import LoadingState from '$lib/states/LoadingState.svelte';
  import HostingList from '../HostingList.svelte';
  import type { ComputePolicyCalls } from '../policy/api';
  import ComputePolicyPanel from '../policy/ComputePolicyPanel.svelte';
  import Load from './inspection/Load.svelte';
  import { meterSlots } from './tallies';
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

  let reading: HTMLDivElement | undefined = $state();
  let failure: HTMLDivElement | undefined = $state();
  let title: HTMLHeadingElement | undefined = $state();

  function retry(event?: MouseEvent): void {
    void store.load();
    if (event?.detail === 0) void tick().then(() => reading?.focus());
  }

  // Leave focus alone if the user moved elsewhere while the lookup was pending.
  $effect.pre(() => {
    if (store.status === 'loading' || !reading?.matches(':focus')) return;
    void tick().then(() => (title ?? failure?.querySelector('button'))?.focus());
  });

  function install(): void {
    chosen = store.id;
    picking = true;
  }
</script>

{#if store.status === 'failed'}
  <div bind:this={failure}><ErrorState message={store.problem} onRetry={retry} /></div>
{:else if store.machine === null || (store.status === 'loading' && store.problem !== '')}
  <div tabindex="-1" bind:this={reading}><LoadingState label="Loading the machine" /></div>
{:else}
  {@const machine = store.machine}
  <header class="head">
    <a href={resolve('/hosting/machines')}>← Machines</a>
    <div class="identity">
      <div class="line">
        <h2 tabindex="-1" bind:this={title}>{machine.name}</h2>
        <MachineStatus state={machine.state} />
      </div>
      <div class="line">
        <MachineReport {machine} readAt={store.readAt} labelled />
        <a href={resolve('/devices/[id]', { id: machine.id })}>Device page</a>
      </div>
      <span>Device ID <code>{machine.id}</code></span>
    </div>
    {#if !machine.androidNode}
      <div class="actions">
        <PullCopy store={store.models} chosen={machine.id} label="Pull a model here" />
        <FormButton tone="primary" icon="carbon:add" onclick={install}>Install here</FormButton>
      </div>
    {/if}
  </header>
  {#if machine.androidNode && store.applications.android}
    <section>
      <h3>Applications</h3>
      <HostingList store={store.applications} />
    </section>
  {/if}
  <div class="overview">
    <MachineReadiness {machine} {store} />
    <div class="machine">
      <h3>Hardware</h3>
      <dl>
        <div><dt>Platform</dt><dd>{machine.platform || 'Unavailable'}</dd></div>
        <div><dt>Address</dt><dd>{machine.address || 'Unavailable'}</dd></div>
      </dl>
      <Load {machine} slots={meterSlots([machine.readings])} />
      {#if !machine.androidNode}<MachineWorkloads {store} {sections} />{/if}
    </div>
  </div>
  <HourTiles {store} />
  {#if thresholds}
    {#key machine.id}<MachineThresholds deviceId={machine.id} calls={thresholds} />{/key}
  {/if}
  {#if !machine.androidNode}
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
          <RoutesSection store={store.routes} {adder} embedded />
        {/if}
      </section>
    {/each}
    <CataloguePicker store={store.catalogue} machines={store.pickerMachines} bind:machine={chosen} open={picking} onClose={() => { picking = false; }} />
  {/if}
{/if}

<style>
  @media (pointer: coarse), (max-width: 767.98px) {
    .head a, .overview :global(.panel a) {
      display: inline-flex;
      align-items: center;
      min-block-size: var(--target-min-touch);
    }
    .head :global(button), .overview :global(.panel button) {
      min-block-size: var(--target-min-touch);
      max-inline-size: 100%;
      block-size: auto;
      white-space: normal;
      overflow-wrap: anywhere;
    }
  }

  .identity :global(.report time) { white-space: normal; }

  :global(:root[data-font-ui='opendyslexic']) .head :is(a, h2, :global(button)),
  :global(:root[data-font-ui='opendyslexic']) .overview :global(.panel :is(h3, dt, dd, button)) {
    line-height: var(--leading-relaxed);
  }

  .overview {
    container-type: inline-size;
    display: grid;
    grid-template-columns: minmax(0, 1.55fr) minmax(0, 1fr);
    gap: var(--space-6);
    padding-block: var(--space-5);
    border-block: var(--border-thin) solid var(--border-subtle);
    margin-block-end: var(--space-5);
  }

  .machine { min-inline-size: 0; overflow-wrap: anywhere; }
  dl { margin: 0 0 var(--space-4); }
  dl div { display: flex; flex-wrap: wrap; justify-content: space-between; gap: var(--space-2); margin-block: var(--space-2); }
  dt { color: var(--text-secondary); }
  dd { font-weight: var(--weight-medium); margin: 0; }

  @container (width < 49rem) {
    .overview > :global(*) { grid-column: 1 / -1; }
  }

  .head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    margin-block-end: var(--space-5);
  }

  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1) var(--space-3);
  }

  .identity {
    flex: 1 1 20rem;
    grid-template-columns: minmax(0, 1fr);
    display: grid;
    gap: var(--space-1);
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  .identity > span {
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  code {
    font-family: var(--font-mono);
    user-select: all;
  }

  h2 {
    margin: 0;
    font-size: var(--text-2xl);
    font-weight: var(--weight-medium);
  }

  h3 {
    margin: 0 0 var(--space-3);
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
    min-inline-size: 0;
  }

  section[aria-labelledby] {
    margin-block: var(--space-6);
    padding-block-start: var(--space-5);
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  a {
    color: var(--accent);
  }
</style>
