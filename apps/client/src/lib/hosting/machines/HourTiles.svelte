<script lang="ts">
  import LineChart from '$lib/charts/LineChart.svelte';
  import Segmented from '$lib/forms/segmented/Segmented.svelte';
  import type { MetricRange } from '$lib/metrics/api';
  import { RANGES, rangeBucketSeconds, rangeGap } from '$lib/metrics/ranges';
  import ErrorState from '$lib/states/ErrorState.svelte';
  import LoadingState from '$lib/states/LoadingState.svelte';
  import type { HourTile } from './hour';
  import type { MachinePageStore } from './page.svelte';

  const { store }: { store: MachinePageStore } = $props();
  let header: HTMLElement;
  const options = RANGES.map(({ range, label }) => ({ value: range, label }));
  const phrase = $derived(RANGES.find(({ range }) => range === store.metricsRange)?.phrase ?? 'selected period');
  const minutes = $derived(rangeBucketSeconds(store.metricsRange) / 60);
  const hasDisk = $derived([...store.tiles, ...store.additional].some(({ chart }) => chart.key.startsWith('disk:')));
  const hasPower = $derived(store.additional.some(({ chart }) => chart.key.startsWith('GPU_POWER_W:')));

  function read(range: MetricRange): void {
    void store.readMetrics(range);
  }

  function retry(): void {
    // Retry disappears during the read. Keep focus on the range being requested.
    header.querySelector<HTMLButtonElement>('[role="radio"][aria-checked="true"]')?.focus();
    read(store.metricsRange);
  }
</script>

{#snippet charts(tiles: readonly HourTile[], label: string)}
  <ul class="tiles" class:history={store.metricsRange !== 'HOUR'} aria-label={label}>
    {#each tiles as tile (tile.chart.key)}
      <li class="tile">
        <span class="title">{tile.title}</span>
        {#if tile.chart.series.length === 1}<b>{tile.now ?? 'No sample'}</b>{/if}
        <LineChart quiet={tile.chart.series.length === 1} timeAxis title={`${tile.title}, ${phrase}`} gap={rangeGap(store.metricsRange)} series={tile.chart.series} span={store.span} axis={tile.chart.axis} format={tile.chart.format} threshold={tile.chart.threshold} />
        {#if tile.chart.series.length === 1}
          <span class="peak">{tile.peak === null ? `No sample in the ${phrase}` : `Peak in the ${phrase} · ${tile.peak}`}</span>
        {/if}
      </li>
    {/each}
  </ul>
{/snippet}

<section class="metrics" aria-labelledby="hosting-machine-metrics">
  <header bind:this={header}>
    <div>
      <h3 id="hosting-machine-metrics">Resource metrics</h3>
      <p class="note">{minutes}-minute buckets</p>
    </div>
    <Segmented label="Metric range" size="sm" reflow {options} value={store.metricsRange} onchange={read} />
  </header>
  {#if store.metricsStatus === 'failed'}
    <ErrorState message={store.metricsProblem} onRetry={retry} />
  {:else if store.metricsStatus !== 'ready'}
    <LoadingState label="Reading resource metrics" />
  {:else if store.tiles.length === 0 && store.additional.length === 0}
    <p class="note">No metrics in the {phrase}. The device page says how to turn them on.</p>
  {:else}
    {#if store.tiles.length > 0}{@render charts(store.tiles, `The ${phrase}`)}{/if}
    {#if !hasDisk || !hasPower}
      <div class="empty">
        {#if !hasDisk}<span>Disk usage unavailable</span>{/if}
        {#if !hasPower}<span>GPU power unavailable</span>{/if}
      </div>
    {/if}
    {#if store.additional.length > 0}
      {#if store.tiles.length === 0}
        {@render charts(store.additional, 'Other resource measurements')}
      {:else}
        <details>
          <summary>More measurements</summary>
          {@render charts(store.additional, 'Other resource measurements')}
        </details>
      {/if}
    {/if}
  {/if}
</section>

<style>
  .metrics {
    display: grid;
    gap: var(--space-3);
  }

  header,
  .empty {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2) var(--space-4);
    align-items: center;
  }

  header {
    justify-content: space-between;
  }

  h3 {
    margin: 0;
    font-size: var(--text-md);
  }

  .empty {
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  summary {
    cursor: pointer;
    width: fit-content;
    color: var(--accent);
    font-size: var(--text-sm);
  }

  @media (pointer: coarse), (max-width: 767.98px) {
    summary {
      box-sizing: border-box;
      min-block-size: var(--target-min-touch);
      padding-block: var(--space-3);
      overflow-wrap: anywhere;
    }
  }

  details .tiles {
    margin-block-start: var(--space-3);
  }

  .tiles {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, calc(var(--space-16) * 3)), 1fr));
    gap: var(--space-3);
    margin: 0;
    padding: 0;
    list-style: none;
    --chart-plot-height: calc(var(--space-16) * 1.5);
  }

  .tiles.history {
    grid-template-columns: repeat(auto-fit, minmax(min(100%, calc(var(--space-16) * 4)), 1fr));
  }

  .tile {
    display: grid;
    gap: var(--space-1);
    min-inline-size: 0;
    padding-block: var(--space-3);
    border-block-start: var(--border-thin) solid var(--border-subtle);
    font-size: var(--text-sm);
  }

  b {
    font-size: var(--text-2xl);
    font-weight: var(--weight-medium);
    font-variant-numeric: tabular-nums;
  }

  .title,
  .peak,
  .note {
    color: var(--text-secondary);
  }

  .note {
    margin: 0;
    font-size: var(--text-sm);
  }
</style>
