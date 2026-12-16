<script lang="ts">
  import { formatBytes } from '$lib/metrics/units';
  import { cpuText, type usageOf } from '../usage/observations';

  const { sample, memory = false }: { sample?: ReturnType<typeof usageOf>; memory?: boolean } = $props();
  const measure = $derived(memory ? sample?.memory : sample?.cpu);
  const amount = $derived(measure?.value ?? null);
  // CPU is a sum across cores. Only a single measured memory limit provides a ceiling.
  const ceiling = $derived(memory ? sample?.memoryLimit : null);
  const percent = $derived(amount !== null && ceiling && amount <= ceiling ? amount / ceiling : null);
</script>

{#if sample && amount !== null}
  <span title={sample.at ?? undefined}>{memory ? formatBytes(amount) : cpuText(amount)}</span>
  {#if percent !== null}
    <span class="track" aria-hidden="true"><span style:--fraction={percent}></span></span>
  {/if}
{:else if measure && sample && measure.observed > 0}
  <span class="partial">{measure.observed} of {sample.members} readings</span>
{:else}
  <span class="partial" title={sample ? 'No current reading' : 'Select Resource use to read this value'}>—</span>
{/if}

<style>
  span { font-variant-numeric: tabular-nums; }
  .partial { color: var(--text-secondary); }
  .track { display: block; margin-block-start: var(--space-1); block-size: var(--space-1); background: var(--border-subtle); }
  .track span { display: block; block-size: 100%; inline-size: calc(100% * var(--fraction)); background: var(--accent); }
</style>
