<script lang="ts">
  import { tick } from 'svelte';
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import CodeIcon from '../../icons/CodeIcon.svelte';
  import IconButton from '../../kit/IconButton.svelte';
  import Tooltip from '../../kit/Tooltip.svelte';
  import { noticeOf, stopWords } from './notice';

  const { live, words }: { live: LiveThreads; words: string } = $props();
  const notice = $derived(noticeOf(words));
  /** The words that the person dismissed; new words show again. */
  let dismissed = $state<string | null>(null);
  let pending = $state<string[] | null>(null);
  let busy = $state(false);
  let problem = $state<string | null>(null);
  let cancelButton: HTMLButtonElement | undefined = $state();
  let trigger: HTMLButtonElement | undefined = $state();
  const running = $derived([...live.threads.values()].map((thread) => thread.row)
    .filter((row) => row.state !== 'stopped' && row.state !== 'unknown').map((row) => row.id));

  async function ask(): Promise<void> {
    pending = running;
    problem = null;
    await tick();
    cancelButton?.focus();
  }

  async function close(): Promise<void> {
    pending = null;
    await tick();
    trigger?.focus();
  }

  async function stop(): Promise<void> {
    if (!pending || busy) return;
    if (live.linked !== true || pending.length !== running.length || pending.some((id) => !running.includes(id))) {
      problem = 'The running threads changed. Check them before trying again.';
      await close();
      return;
    }
    busy = true;
    try {
      const answers = await Promise.all(pending.map((thread) => live.call({ call: 'stop', thread })));
      const failure = answers.find((answer) => !answer.ok);
      if (failure && !failure.ok) problem = failure.words;
    } finally {
      busy = false;
      await close();
    }
  }
</script>


{#if dismissed !== words}
  <div class="notice" class:asking={pending !== null} role="status">
    <CodeIcon name="triangle-alert" />
    {#if pending}
      <span class="line">End the {pending.length === 1 ? 'running thread' : `${String(pending.length)} running threads`}? Their programs stop.</span>
      <button type="button" class="act" disabled={busy} onclick={() => void stop()}>{busy ? 'Stopping…' : 'Stop and replace'}</button>
      <button type="button" class="act quiet" disabled={busy} bind:this={cancelButton} onclick={() => void close()}>Cancel</button>
    {:else}
      <span class="line" title={problem ? undefined : notice.full ?? undefined}>{problem ?? notice.line}</span>
      {#if notice.running > 0 && live.linked === true}
        <button type="button" class="act" bind:this={trigger} disabled={!running.length} onclick={() => void ask()}>{stopWords(notice.running)}</button>
      {/if}
      <Tooltip text="Dismiss"><IconButton label="Dismiss" icon="x" onclick={() => (dismissed = words)} /></Tooltip>
    {/if}
  </div>
{/if}

<style>
  .notice {
    display: flex;
    flex: none;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    min-block-size: var(--code-menu-item);
    padding: var(--space-1) var(--space-3) var(--space-1) var(--space-5);
    border-block-end: var(--border-thin) solid var(--border-subtle);
    color: var(--text);
    font-size: var(--code-text-small);
  }

  .notice > :global(svg) {
    flex: none;
    color: var(--code-quiet-text);
  }

  .line {
    flex: 1 1 16rem;
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  .act {
    flex: none;
    padding: var(--space-1) var(--space-2);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    background: none;
    color: var(--text);
    font: inherit;
    max-inline-size: 100%;
    overflow-wrap: anywhere;
  }

  .act:hover:not(:disabled),
  .act:focus-visible {
    background: var(--surface-hover);
  }

  .act:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: calc(var(--border-focus) * -1);
  }

  .act:disabled {
    opacity: var(--opacity-disabled);
  }

  .quiet {
    border-color: transparent;
  }
  @media (pointer: coarse), (max-width: 40rem) {
    .notice {
      --code-control-dense: var(--target-min-touch);
      display: grid;
      grid-template-columns: minmax(0, 1fr) auto;
      padding-inline: var(--space-2);
    }

    .notice.asking {
      grid-template-columns: minmax(0, 3fr) minmax(0, 2fr);
    }

    .notice > :global(svg) {
      display: none;
    }

    .line {
      grid-column: 1 / -1;
    }

    .act {
      min-inline-size: 0;
      min-block-size: var(--target-min-touch);
    }
  }
</style>
