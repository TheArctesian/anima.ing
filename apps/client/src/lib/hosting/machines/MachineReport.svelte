<script lang="ts">
  import { agoText } from '$lib/sources/health';
  import type { Machine } from '../api';

  interface Props {
    machine: Pick<Machine, 'readings' | 'metricsStale'>;
    readAt: number | null;
    labelled?: boolean;
  }

  const { machine, readAt, labelled = false }: Props = $props();
  const at = $derived(machine.readings?.at);
</script>

<span class="report">
  {#if at !== undefined && readAt !== null}
    <time datetime={at}>{labelled ? 'Latest reading ' : ''}{agoText(at, new Date(readAt))}</time>
  {:else}
    <span>No recent reading</span>
  {/if}
  {#if machine.metricsStale}
    <span class="stale">Stale metrics</span>
  {/if}
</span>

<style>
  .report {
    display: inline-flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--space-1) var(--space-2);
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .stale {
    color: var(--status-warning-text);
    font-weight: var(--weight-medium);
  }

  time,
  .stale {
    white-space: nowrap;
  }
</style>
