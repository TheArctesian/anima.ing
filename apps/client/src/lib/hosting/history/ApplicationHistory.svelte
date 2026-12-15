<script lang="ts">
  import { onMount } from 'svelte';
  import { watchSessionReset } from '$lib/access/session';
  import type { HistoryCalls, WorkEntry } from './api';
  import { shortTime, workLine } from './words';

  /**
   * HOST-036: the result of each install, update, rollback and removal of an application, newest first, with its time and the
   * person who queued it. A reason is the code of the machine, never a line of the log.
   */
  const { calls, applicationId }: { calls: HistoryCalls; applicationId: string } = $props();

  let status = $state<'loading' | 'ready' | 'failed' | 'legacy'>('loading');
  let items = $state.raw<readonly WorkEntry[]>([]);
  let problem = $state('');

  let limited = $state(false);
  let generation = 0;

  function reset(): void {
    generation += 1;
    items = [];
    limited = false;
    problem = 'The session changed. Read history again.';
    status = 'failed';
  }

  onMount(() => watchSessionReset(reset));

  async function load(mode?: 'withoutRollbacks'): Promise<void> {
    generation += 1;
    const request = generation;
    items = [];
    limited = false;
    status = 'loading';
    const result = await calls.work(applicationId, mode);
    if (request !== generation) return;
    if (result.ok) {
      limited = mode === 'withoutRollbacks';
      items = result.value;
      status = 'ready';
    } else {
      problem = result.error.message;
      status = result.error.code === 'unserved' && result.error.legacyHistory ? 'legacy' : 'failed';
    }
  }

  $effect(() => {
    void load();
    return () => { generation += 1; };
  });

  const lines = $derived(items.map((item) => workLine(item, shortTime)));
</script>

<div class="history">
  <span class="title">History</span>
  {#if limited}<span class="sub">History excludes rollbacks on this Hub.</span>{/if}
  {#if status === 'loading'}
    <span class="sub">Reading…</span>
  {:else if status === 'legacy'}
    <span class="sub">{problem}</span>
    <button type="button" class="again" onclick={() => void load('withoutRollbacks')}>Read history without rollbacks</button>
  {:else if status === 'failed'}
    <span class="sub problem" role="alert">{problem}</span> <button type="button" class="again" onclick={() => void load()}>Read again</button>
  {:else if lines.length === 0}
    <span class="sub">No history returned.</span>
  {:else}
    <ol>
      {#each lines as line (line.id)}
        <li>
          <span class="what">{line.what}</span>
          <span class="state {line.tone}"><span class="dot" aria-hidden="true"></span>{line.result}</span>
          {#if line.reason !== null}<code class="reason">{line.reason}</code>{/if}
          <span class="sub">{line.at} · by {line.by}</span>
        </li>
      {/each}
    </ol>
  {/if}
</div>

<style>
  .history {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--space-2) var(--space-3);
  }

  .title {
    color: var(--text-secondary);
    font-weight: var(--weight-medium);
  }

  ol {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    margin: 0;
    padding: 0;
    list-style: none;
    inline-size: 100%;
  }

  li {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--space-2);
  }

  .what {
    min-inline-size: 4.5em;
    font-weight: var(--weight-medium);
  }

  .state {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
  }

  .dot {
    inline-size: var(--space-2);
    block-size: var(--space-2);
    border-radius: var(--radius-pill);
    background: var(--status-unknown);
  }

  .good .dot {
    background: var(--status-up);
  }

  .bad .dot {
    background: var(--status-down);
  }

  .reason {
    font-size: var(--text-xs);
  }

  .sub {
    color: var(--text-secondary);
  }

  .problem {
    color: var(--status-down);
  }

  .again {
    padding: 0;
    background: none;
    border: 0;
    color: var(--accent);
    font: inherit;
    cursor: pointer;
  }
</style>
