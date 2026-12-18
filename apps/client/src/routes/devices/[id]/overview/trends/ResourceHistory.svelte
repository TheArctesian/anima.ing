<script lang="ts">
  import { resolve } from '$app/paths';
  import type { TimeWindow } from '$lib/charts/scales';
  import type { Chart } from '$lib/metrics/overview-charts';
  import type { MetricRange } from '$lib/metrics/api';
  import { rangeBucketSeconds } from '$lib/metrics/ranges';
  import TrendChart from './TrendChart.svelte';

  const { charts, primary, span, range, phrase, deviceId }: {
    charts: readonly Chart[]; primary: Chart; span: TimeWindow; range: MetricRange; phrase: string; deviceId?: string | undefined;
  } = $props();
  const shown = $derived([...new Set([primary, ...['cpu','memory','gpu:', 'drive:', 'disk:'].map(key =>
    charts.find(chart => chart.key.startsWith(key)))])].filter((chart): chart is Chart => chart !== undefined).slice(0,4));
  const bucket = $derived(rangeBucketSeconds(range) * 1000);
  let pinned = $state<number | null>(null);
  let hover = $state<number | null>(null);
  const instant = $derived(pinned ?? hover);
  const fraction = $derived(instant === null ? null : (instant - span.start) / (span.end - span.start));

  function inspect(event: PointerEvent & {currentTarget: HTMLDivElement}): void {
    const plot = event.currentTarget.querySelector('svg.lines')?.getBoundingClientRect();
    if (!plot || !plot.width) return;
    const position = (event.clientX - plot.left) / plot.width;
    hover = position < 0 || position > 1 ? null : Math.round(span.start + position * (span.end - span.start));
  }
</script>

<div class="history">
  {#each shown as chart, index (chart.key)}
    <div class="strip" role="group" aria-label={index === 0 ? 'Selected resource trend' : chart.title}
      onpointermove={inspect} onpointerleave={() => hover = null}
      onpointerup={(event) => { inspect(event); pinned = hover; }}>
      <TrendChart {chart} {span} {range} {phrase} {instant} {fraction} tolerance={bucket / 2} />
    </div>
  {/each}
  <div class="scrub">
    <input aria-label="Inspect resource history" type="range" min={span.start} max={span.end} step={bucket}
      value={instant ?? span.end} oninput={(event) => pinned = event.currentTarget.valueAsNumber}
      onkeydown={(event) => { if (event.key === 'Escape') pinned = null; }} />
    {#if instant !== null}
      <time>{new Date(instant).toLocaleString()}</time>
    {:else}
      <span>Hover to compare · Click to pin</span>
    {/if}
    {#if pinned !== null}
      {#if deviceId}
        <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- query follows resolved route -->
        <a tabindex="0" href={`${resolve('/logs')}?device=${encodeURIComponent(deviceId)}&at=${String(pinned)}`}>View logs</a>{/if}
      <button tabindex="0" type="button" onclick={() => pinned = null}>Clear</button>
    {/if}
  </div>
</div>

<style>
  button { background: transparent; border: none; font: inherit; cursor: pointer; }
  .strip { padding-block: var(--space-2); border-block-start: var(--border-thin) solid var(--border-subtle); cursor: crosshair; --chart-plot-height: var(--space-16); }
  .scrub { display: flex; align-items: center; flex-wrap: wrap; gap: var(--space-3); font-size: var(--text-sm); color: var(--text-secondary); }
  input { flex: 1; block-size: var(--space-1); accent-color: var(--accent); }
  a,button { color: var(--accent); }
</style>
