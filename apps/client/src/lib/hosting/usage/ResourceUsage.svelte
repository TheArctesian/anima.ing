<script lang="ts">
  import Odometer from '$lib/motion/odometer/Odometer.svelte';
  import type { ContainerRow } from '$lib/containers/rows';
  import { formatBytes } from '$lib/metrics/units';
  import { cpuText, usageOf } from './observations';

  const { rows }: { rows: readonly ContainerRow[] } = $props();
  const usage = $derived(usageOf(rows));
  const ports = $derived(rows.length === 1 ? rows[0]?.reportedPorts.filter((port) => port.includes('->')) ?? [] : []);
  const timestamp = new Intl.DateTimeFormat(undefined, { dateStyle: 'short', timeStyle: 'medium' });
  const count = (n: number) => `${String(n)} of ${String(usage.members)} readings`;
</script>

<div class="usage">
  {#if usage.at === null && !usage.mixed}
    <span>No current reading</span>
  {:else}
    <dl>
      <div><dt>CPU</dt><dd><Odometer value={usage.cpu.value === null ? count(usage.cpu.observed) : cpuText(usage.cpu.value)} /></dd></div>
      <div>
        <dt>Memory</dt>
        <dd>
          <Odometer value={usage.memory.value === null ? count(usage.memory.observed) : formatBytes(usage.memory.value)} />
          {#if usage.memory.value !== null && usage.memoryLimit !== null}
            <span class="limit">of {formatBytes(usage.memoryLimit)}</span>
            {#if usage.memory.value <= usage.memoryLimit}
              <span class="meter" role="meter" aria-label="Container memory use" aria-valuemin={0} aria-valuemax={usage.memoryLimit}
                aria-valuenow={usage.memory.value} aria-valuetext={`${formatBytes(usage.memory.value)} of ${formatBytes(usage.memoryLimit)}`}>
                <span class="fill" style:--portion={usage.memory.value / usage.memoryLimit} aria-hidden="true"></span>
              </span>
            {/if}
          {/if}
        </dd>
      </div>
    </dl>
    {#if usage.at !== null}
      <span>Observed <time datetime={usage.at}>{timestamp.format(new Date(usage.at))}</time></span>
    {:else}
      <span>Different sample times</span>
    {/if}
  {/if}
  {#if ports.length > 0}
    <span class="ports"><span>Published ports</span>
      <code>{#each ports as port, index (index)}
        {@const arrow = port.indexOf('->')}
        {@const source = port.lastIndexOf(':', arrow) + 1}
        {index ? ', ' : ''}{port.slice(0, source)}<wbr /><span class="source">{port.slice(source, arrow)}</span><wbr /><span class="target">{port.slice(arrow)}</span>{/each}</code>
    </span>
  {/if}
</div>

<style>
  .usage {
    display: grid;
    gap: var(--space-1);
    margin-block-start: var(--space-2);
    color: var(--text-secondary);
    font-size: var(--text-xs);
  }

  dl {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1) var(--space-3);
    margin: 0;
  }

  dl > div {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
    align-items: baseline;
  }

  dd {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
    align-items: center;
    margin: 0;
    color: var(--text);
    font-variant-numeric: tabular-nums;
  }

  .limit {
    color: var(--text-secondary);
  }

  .meter {
    inline-size: var(--space-10);
    block-size: var(--space-1);
    overflow: hidden;
    border-radius: var(--radius-sm);
    background: var(--border-subtle);
  }

  .fill {
    display: block;
    inline-size: calc(var(--portion) * 100%);
    block-size: 100%;
    background: var(--accent);
  }

  .source, .target {
    display: inline-block;
    max-inline-size: 100%;
  }

  .ports code {
    display: block;
    overflow-wrap: anywhere;
  }
</style>
