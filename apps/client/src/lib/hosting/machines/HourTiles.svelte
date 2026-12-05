<script lang="ts">
  import LineChart from '$lib/charts/LineChart.svelte';
  import ErrorState from '$lib/states/ErrorState.svelte';
  import { rangeGap } from '$lib/metrics/ranges';
  import type { MachinePageStore } from './page.svelte';

  /**
   * HSE-018: processor, memory, disk and VRAM now, each with the line of its last hour and the peak of that hour, from the
   * device metrics as the device page draws them. A machine with no metrics says so; the device page says how to turn them on.
   */
  const { store }: { store: MachinePageStore } = $props();
</script>

{#if store.hourStatus === 'failed'}
  <ErrorState message={store.hourProblem} onRetry={() => void store.load()} />
{:else if store.hourStatus === 'ready' && store.tiles.length === 0}
  <p class="note">No metrics in the last hour. The device page says how to turn them on.</p>
{:else}
  <ul class="tiles" aria-label="The last hour" aria-busy={store.hourStatus !== 'ready'}>
    {#each store.tiles as tile (tile.chart.key)}
      <li class="tile">
        <span class="title">{tile.title}</span>
        <b>{tile.now ?? 'No sample'}</b>
        <LineChart quiet timeAxis={false} title={`${tile.title}, last hour`} gap={rangeGap('HOUR')} series={tile.chart.series} span={store.span} axis={tile.chart.axis} format={tile.chart.format} threshold={tile.chart.threshold} />
        <span class="peak">{tile.peak === null ? 'No sample in the last hour' : `Peak in the last hour · ${tile.peak}`}</span>
      </li>
    {/each}
  </ul>
{/if}

<style>
  .tiles {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(calc(var(--space-16) * 3), 1fr));
    gap: var(--space-3);
    margin: 0;
    padding: 0;
    list-style: none;
    --chart-plot-height: var(--space-12);
  }

  .tile {
    display: grid;
    gap: var(--space-1);
    min-inline-size: 0;
    padding: var(--space-3) var(--space-4);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    background: var(--surface-raised);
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
