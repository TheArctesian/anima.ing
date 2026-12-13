<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import AppliedSource from './AppliedSource.svelte';
  import type { RecordedSource, SourceCalls } from './api';

  let { calls, applicationId, deviceId }: { calls: SourceCalls; applicationId: string; deviceId: string } = $props();

  let generation = 0;
  let refresh = $state(0);
  let loading = $state(true);
  let row = $state.raw<RecordedSource | null>(null);
  let refused = $state(false);

  async function read(id: string, from: SourceCalls, request: number): Promise<void> {
    loading = true;
    refused = false;
    row = null;
    const result = await from.read(id);
    if (generation !== request || applicationId !== id) return;
    loading = false;
    if (!result.ok || (result.value !== null && result.value.applicationId !== id)) {
      refused = true;
      return;
    }
    row = result.value;
  }

  $effect(() => {
    const id = applicationId;
    const from = calls;
    void refresh;
    void read(id, from, ++generation);
    return () => { generation += 1; };
  });

  function policy(follow: RecordedSource['follow']): string {
    switch (follow) {
      case 'PINNED': return 'Pinned';
      case 'REVIEW': return 'Review';
      case 'AUTO': return 'Auto';
    }
  }

  function hold(reason: string): string {
    switch (reason) {
      case 'NEW_VARIABLE': return 'New environment variable reference';
      case 'RULES_REFUSED': return 'Compose rules refused the change';
      case 'HISTORY_REWRITTEN': return 'Branch history changed';
      default: return 'The Hub reports a hold';
    }
  }

  function checkTime(value: string): string {
    const at = new Date(value);
    return Number.isNaN(at.getTime()) ? 'Unknown' : at.toLocaleString();
  }

  const source = $derived(row?.applicationId === applicationId ? row : null);
</script>

<section class="source" aria-label="Repository source">
  <div class="heading">
    <span>Repository source</span>
    {#if !loading}
      <FormButton size="sm" tone="ghost" onclick={() => { refresh += 1; }}>Read source again</FormButton>
    {/if}
  </div>
  {#if loading}
    <p role="status">Reading the saved source…</p>
  {:else if refused}
    <p role="alert">The Hub could not verify the saved source for this application.</p>
  {:else if source === null}
    <p>No repository source is recorded for this application.</p>
  {:else}
    <p>Source recorded for this application. Apply completion is shown separately in History.</p>
    <dl>
      <div><dt>Follow policy</dt><dd>{policy(source.follow)}</dd></div>
      <div><dt>Repository ID</dt><dd><code>{source.repository}</code></dd></div>
      <div><dt>Compose path</dt><dd><code>{source.path}</code></dd></div>
      {#if source.branch !== null}<div><dt>Followed branch</dt><dd><code>{source.branch}</code></dd></div>{/if}
      <div><dt>Last queued commit</dt><dd><code>{source.commit}</code></dd></div>
      <div><dt>Last recorded source check</dt><dd>{source.checkedAt === null ? 'None' : checkTime(source.checkedAt)}</dd></div>
      {#if source.pending !== null}<div><dt>{source.problem === null ? 'Pending commit' : 'Last observed pending commit'}</dt><dd><code>{source.pending}</code></dd></div>{/if}
      {#if source.held !== null}<div><dt>Hold</dt><dd>{hold(source.held)}</dd></div>{/if}
    </dl>
    {#if source.problem !== null}<p class="notice" role="status">{source.problem}</p>{/if}
  {/if}
</section>

{#if calls.readApplied !== undefined}
  {#key `${applicationId}:${deviceId}:${refresh}`}
    <AppliedSource read={calls.readApplied} {applicationId} {deviceId} />
  {/key}
{/if}

<style>
  .source {
    display: grid;
    gap: var(--space-2);
  }

  .heading {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    flex-wrap: wrap;
    font-weight: var(--weight-medium);
  }

  dl {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, calc(var(--space-16) * 3)), 1fr));
    gap: var(--space-2) var(--space-4);
  }

  dl, dd, p {
    margin: 0;
  }

  dt, p {
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  code {
    font-family: var(--font-mono);
    overflow-wrap: anywhere;
  }

  .notice {
    color: var(--status-unknown);
  }
</style>
