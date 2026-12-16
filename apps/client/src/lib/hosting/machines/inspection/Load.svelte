<script lang="ts">
  import { barRow, type Bar } from '$lib/metrics/bars/bars';
  import type { Machine } from '../../api';

  const { machine, slots }: { machine: Machine; slots: readonly Bar['key'][] } = $props();
  const row = $derived(barRow(machine.readings ?? null, machine.metricsSource, null, machine.androidNode));
</script>

{#if row.kind === 'empty'}
  <span>{row.text}</span>
{:else}
  <div class="bars" style:grid-template-columns={`repeat(${String(slots.length)}, minmax(0, 1fr))`}>
    {#each row.bars as bar (bar.key)}
      <div class={bar.key} class:high={bar.degraded} title={bar.tooltip}>
        <span>{machine.androidNode && bar.key === 'cpu' ? 'App CPU' : bar.key === 'disk' ? 'Disk' : bar.key === 'vram' ? 'VRAM' : bar.label}</span>
        <div role={bar.percent === null ? undefined : 'meter'} aria-label={bar.percent === null ? undefined : bar.label} aria-valuemin={bar.percent === null ? undefined : 0} aria-valuemax={bar.percent === null ? undefined : 100}
          aria-valuenow={bar.percent ?? undefined} aria-valuetext={bar.percent === null ? undefined : (bar.spoken ?? (bar.degraded ? `${bar.text}, degraded` : bar.text))}>
          {bar.text}{bar.note ?? ''}
          {#if bar.percent !== null}<span class="track"><i style:inline-size={`${String(Math.min(100, Math.max(0, bar.percent)))}%`}></i></span>{/if}
        </div>
      </div>
    {/each}
  </div>
{/if}

<style>
  .bars { display: grid; gap: var(--space-2); font-variant-numeric: tabular-nums; }
  span { color: var(--text-secondary); font-size: var(--text-xs); }
  .track { display: block; background: var(--border-subtle); block-size: var(--border-focus); margin-block-start: var(--space-1); }
  i { display: block; block-size: 100%; background: var(--accent); }
  .memory i { background: var(--chart-series-2); }
  .disk i { background: var(--chart-series-3); }
  .vram i { background: var(--chart-series-4); }
  .high { color: var(--status-warning-text); }
  .high i { background: var(--status-warning); }
</style>
