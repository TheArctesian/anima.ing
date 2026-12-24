<script lang="ts">
  import Odometer from '$lib/motion/odometer/Odometer.svelte';
  import { formatBytes, formatSpeed } from '$lib/metrics/units';
  import type { ModelCopy } from '../api';
  import { keptBy } from '../found';
  import { reasonWords, stateWord } from '../rows';

  const { copy, id }: { copy: ModelCopy; id: string } = $props();
  const filesPresent = $derived(copy.state === 'DOWNLOADED' || copy.state === 'VALIDATING' || copy.state === 'VALIDATED');
  const source = $derived(copy.origin === 'PULLED' ? copy.repository : keptBy(copy.repository));
  const reason = $derived(reasonWords(copy.reason));
  const transferred = $derived.by(() => {
    const progress = copy.progress;
    if (progress === null) return null;
    const bytes = formatBytes(progress.bytes);
    return progress.totalBytes > 0 ? `${bytes} of ${formatBytes(progress.totalBytes)}` : bytes;
  });
  const fileStage = $derived(copy.origin === 'PULLED' ? 'Download reported complete' : 'Local file identity recorded');
</script>

<section {id} aria-labelledby="{id}-title">
  <header>
    <h3 id="{id}-title">{copy.address} on {copy.place.name}</h3>
    <span>{stateWord(copy.state)}</span>
  </header>
  <dl>
    <div><dt>Source</dt><dd>{source}</dd></div>
    <div><dt>Files</dt><dd>{copy.fileCount} · {formatBytes(copy.sizeBytes)}</dd></div>
    {#if copy.speed}
      <div><dt>Local decode</dt><dd><Odometer value={formatSpeed(copy.speed)} /> · {copy.speed.basis}</dd></div>
    {/if}
    {#if copy.pool}
      <div><dt>Experimental pool · GPU layers</dt><dd>{copy.pool.localLayers} here · {copy.pool.peerLayers} on {copy.pool.worker}</dd></div>
      <div><dt>Worker reservation</dt><dd>{formatBytes(copy.pool.remoteBytes)}</dd></div>
      {#if copy.pool.measuredTps != null}
        <div><dt>Measured split decode</dt><dd>{copy.pool.measuredTps.toFixed(2)} tok/s · synthetic trial</dd></div>
      {/if}
    {/if}
    {#if filesPresent}<div><dt>File stage</dt><dd>{fileStage}</dd></div>{/if}
    {#if transferred !== null}<div><dt>Transferred</dt><dd><Odometer value={transferred} /></dd></div>{/if}
    <div class="identity"><dt>Copy ID</dt><dd><code>{copy.id}</code></dd></div>
  </dl>
  {#if copy.origin === 'PULLED'}<p class="check">The pull checks file sizes and the library’s pinned SHA-256 values.</p>{/if}
  {#if reason !== '' && copy.state !== 'DOWNLOADED'}<p class="reason"><span>Reported issue</span> {reason}</p>{/if}
</section>

<style>
  section {
    display: grid;
    gap: var(--space-3);
    min-inline-size: 0;
    padding: var(--space-2) var(--space-1);
    font-size: var(--text-sm);
  }

  header {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    align-items: baseline;
    justify-content: space-between;
  }

  h3 {
    margin: 0;
    overflow-wrap: anywhere;
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  dl {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 9rem), 1fr));
    gap: var(--space-3);
    margin: 0;
  }

  .identity {
    grid-column: 1 / -1;
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    border-block-start: var(--border-thin) solid var(--border-subtle);
    padding-block-start: var(--space-2);
    font-size: var(--text-xs);
  }
  dd {
    margin: 0;
    overflow-wrap: anywhere;
  }

  dt,
  header span,
  .check,
  .reason span {
    color: var(--text-secondary);
  }

  .reason {
    margin: 0;
    color: var(--status-down-text);
  }
</style>
