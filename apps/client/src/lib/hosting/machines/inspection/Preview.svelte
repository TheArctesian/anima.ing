<script lang="ts">
  import { resolve } from '$app/paths';
  import FormButton from '$lib/forms/FormButton.svelte';
  import LineChart from '$lib/charts/LineChart.svelte';
  import type { metricsApi } from '$lib/metrics/api';
  import { rangeGap } from '$lib/metrics/ranges';
  import type { Machine } from '../../api';
  import { composeAdvertisement, dockerState, setupProblem } from '../../readiness/observations';
  import MachineStatus from '../../readiness/MachineStatus.svelte';
  import MachineReport from '../MachineReport.svelte';
  import type { MachineStore } from '../store.svelte';
  import { tallyText, READING } from '../tallies';
  import { metricSpan, metricTiles } from '../hour';

  const { machine, store, metrics }: {
    machine: Machine;
    store: MachineStore;
    metrics?: Pick<ReturnType<typeof metricsApi>, 'series'>;
  } = $props();
  const tallies = $derived(store.tallies[machine.id]);
  const workloads = [['applications', 'Applications'], ['models', 'Models'], ['volumes', 'Volumes']] as const;
  const reason = $derived(setupProblem(machine.setup));
  let revision = $state(0);
  let heading: HTMLHeadingElement;
  function retry() {
    heading.focus();
    revision++;
  }
  const cpu = $derived.by(async () => {
    void revision;
    if (!metrics) return null;
    const result = await metrics.series(machine.id, 'HOUR');
    if (!result.ok) throw new Error('CPU history unavailable');
    return result.value ? metricTiles(result.value, machine.androidNode).primary.find((tile) => tile.chart.key === 'cpu') : null;
  });
</script>

<section>
  <h3>Hosting readiness</h3>
  <dl>
    <div><dt>Monitoring</dt><dd><MachineStatus state={machine.state} /></dd></div>
    {#if !machine.androidNode}
      <div><dt>Docker</dt><dd>{dockerState(machine, tallies?.applications)}</dd></div>
      <div><dt>Compose</dt><dd>{composeAdvertisement(store.targets, machine.id)}</dd></div>
    {:else}
      <div><dt>Android</dt><dd>On-device workloads</dd></div>
    {/if}
    <div><dt>Last reading</dt><dd><MachineReport {machine} readAt={store.readAt} /></dd></div>
  </dl>
  {#if !machine.androidNode && reason}<p>{reason}</p>{/if}
</section>
<section>
  <h3>On this machine</h3>
  <dl>
    {#each workloads as [key, title] (key)}
      {#if !machine.androidNode || key === 'applications'}
        {@const tally = tallies?.[key] ?? READING}
        <div>
          <dt><a href="{resolve('/hosting/machines/[machine]', { machine: machine.id })}{machine.androidNode ? '' : `#machine-${key}`}">{title}</a></dt>
          <dd title={tally.kind === 'unknown' ? tally.reason : undefined}>{tallyText(tally)}</dd>
        </div>
      {/if}
    {/each}
  </dl>
</section>
<section>
  <header><h3 bind:this={heading} tabindex="-1">{machine.androidNode ? 'Anima process CPU' : 'CPU history'}</h3><span>Last hour</span></header>
  {#await cpu}
    <p role="status">Reading CPU history…</p>
  {:then tile}
    {#if tile && tile.now !== null}
      <strong>{tile.now}</strong> · Last sample
      <LineChart quiet timeAxis title="CPU history, last hour" gap={rangeGap('HOUR')} series={tile.chart.series} span={metricSpan([tile], 'HOUR', Date.now())} axis={tile.chart.axis} format={tile.chart.format} threshold={tile.chart.threshold} />
    {:else if tile === null}
      <p>CPU history unavailable</p>
    {:else}
      <p role="status">No CPU samples in the last hour.</p>
    {/if}
  {:catch}
    <div class="failure">
      <span role="alert">CPU history unavailable</span>
      <FormButton size="sm" icon="carbon:renew" onclick={retry}>Retry CPU history</FormButton>
    </div>
  {/await}
</section>
<nav aria-label="Machine destinations">
  <a href={resolve('/devices/[id]', { id: machine.id })}>Open device overview</a>
  {#if !machine.androidNode}<a href="{resolve('/hosting/machines/[machine]', { machine: machine.id })}#machine-volumes">Open storage</a>{/if}
</nav>

<style>
  section { padding-block: var(--space-4); border-block-end: var(--border-thin) solid var(--border-subtle); }
  h3 { margin: 0; font-size: var(--text-md); font-weight: var(--weight-medium); }
  header, nav, dl div, .failure { display: flex; flex-wrap: wrap; align-items: baseline; justify-content: space-between; gap: var(--space-1) var(--space-3); }
  header { margin-block-end: var(--space-3); }
  dl { display: grid; gap: var(--space-2); margin: var(--space-3) 0 0; }
  section, nav { color: var(--text-secondary); font-size: var(--text-sm); }
  h3, strong, dd { color: var(--text); }
  dd { margin: 0; font-weight: var(--weight-medium); text-align: end; }
  a { color: var(--accent); text-decoration: none; }
  a:hover { text-decoration: underline; }
  nav { padding-block-start: var(--space-4); }
  p { margin: var(--space-2) 0 0; }
</style>
