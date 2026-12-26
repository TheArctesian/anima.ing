<script lang="ts">
  import { onMount, tick } from 'svelte';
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
  let history: HTMLElement;

  async function retry(mode?: 'withoutRollbacks'): Promise<void> {
    history.focus({ preventScroll: true });
    const pending = load(mode);
    const request = generation;
    await pending;
    await tick();
    // Keep the retry result clear of the phone bar and the sticky desktop log drawer.
    if (request === generation && history && document.activeElement === history) {
      history.scrollIntoView?.({ block: 'nearest' });
    }
  }
  let generation = 0;

  function reset(): void {
    generation += 1;
    items = [];
    limited = false;
    problem = 'The session changed.';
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

<section class="history" aria-label="Application history" tabindex="-1" bind:this={history}>
  <h3>History</h3>
  {#if limited}<span class="sub">History excludes rollbacks on this Hub.</span>{/if}
  {#if status === 'loading'}
    <span class="sub" role="status">Reading…</span>
  {:else if status === 'legacy'}
    <span class="sub">{problem}</span>
    <button type="button" class="again" tabindex="0" onclick={() => retry('withoutRollbacks')}>Read history without rollbacks</button>
  {:else if status === 'failed'}
    <span class="sub problem" role="alert">{problem}</span> <button type="button" class="again" tabindex="0" onclick={() => retry()}>Read again</button>
  {:else if lines.length === 0}
    <span class="sub" role="status">No history returned.</span>
  {:else}
    <ol>
      {#each lines as line (line.id)}
        <li>
          <span class="what">{line.what}</span>
          <span class="outcome">
            <span class="state {line.tone}"><span class="dot" aria-hidden="true"></span>{line.result}</span>
            {#if line.reason !== null}<code class="reason">{line.reason}</code>{/if}
          </span>
          <span class="sub record">{line.at} · by {line.by}</span>
        </li>
      {/each}
    </ol>
  {/if}
</section>

<style>
  .history {
    scroll-margin-block-end: calc(var(--drawer-height, 0px) + var(--space-2));
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-2);
    container-type: inline-size;
    min-inline-size: 0;
    overflow-wrap: anywhere;
    text-align: start;
  }

  h3 {
    margin: 0;
    font-size: var(--text-md);
    font-weight: var(--weight-medium);
  }

  ol {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    gap: var(--space-1) var(--space-3);
    align-items: baseline;
    padding-block: var(--space-2);
    font-size: var(--text-sm);
  }

  li + li { border-block-start: var(--border-thin) solid var(--border-subtle); }
  li:last-child { padding-block-end: 0; }

  .what {
    font-weight: var(--weight-medium);
  }

  .record {
    grid-column: 1 / -1;
    font-variant-numeric: tabular-nums;
  }

  .outcome {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1) var(--space-2);
    align-items: baseline;
  }

  @container (min-width: 34rem) {
    li { grid-template-columns: minmax(0, 1fr) minmax(0, 1.2fr) minmax(0, 1.45fr); }
    .record { grid-column: auto; }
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
    font-family: var(--font-mono);
    font-size: var(--text-xs);
    color: var(--text-secondary);
  }

  .sub {
    color: var(--text-secondary);
  }

  .problem {
    color: var(--status-down-text);
  }

  .again {
    justify-self: start;
    text-align: start;
    padding: 0;
    background: none;
    border: 0;
    color: var(--accent);
    font: inherit;
    cursor: pointer;
  }
</style>
