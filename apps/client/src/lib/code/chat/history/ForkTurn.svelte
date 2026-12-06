<script lang="ts">
  import { onDestroy, tick } from 'svelte';
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import type { ForkCheckpoint, SelectedForkAction } from '$lib/agent-threads/live/wire/selected-fork';
  import FormButton from '$lib/forms/FormButton.svelte';

  let { live, parent, source, completion, onStarted }: {
    live: LiveThreads;
    parent: string;
    source: string;
    completion: number;
    onStarted: (child: string) => void;
  } = $props();

  let checkpoint = $state<ForkCheckpoint | null>(null);
  let pending = $state(false);
  let problem = $state<string | null>(null);
  let ticket = $state<string | null>(null);
  let root = $state<HTMLDivElement>();
  let mounted = true;
  onDestroy(() => { mounted = false; });

  async function review(trigger: HTMLButtonElement): Promise<void> {
    pending = true;
    problem = null;
    try {
      const files = await live.workspaceChanges(parent, { scope: 'thread' }, completion);
      if (!mounted) return;
      if (files.result !== 'ready' || files.checkpoint?.turnEnd !== completion) {
        problem = 'This turn has no verified worktree checkpoint.';
        return;
      }
      const focused = trigger.ownerDocument.activeElement === trigger;
      checkpoint = { source_turn: source, turn_end: completion, commit: files.checkpoint.commit };
      if (focused) void focusButton('[data-fork-confirm]');
    } finally {
      pending = false;
    }
  }

  async function dispatch(fork: SelectedForkAction['fork']): Promise<void> {
    const result = await live.call({ call: 'selected_fork', parent, fork }, { retryOnLimit: false });
    if (!mounted) return;
    if (!result.ok || result.outcome.outcome !== 'selected_fork') {
      problem = result.ok ? 'The runner did not return a fork receipt.' : result.words;
      return;
    }
    const receipt = result.outcome.fork;
    switch (receipt.status) {
      case 'prepared':
        if (fork.action !== 'prepare') return;
        ticket = receipt.ticket;
        await dispatch({ action: 'run', ticket: receipt.ticket });
        break;
      case 'creating':
        ticket = receipt.ticket;
        problem = 'The fork is still being prepared.';
        break;
      case 'ready':
        onStarted(receipt.child);
        break;
      case 'unconfirmed':
        ticket = receipt.child;
        problem = 'The runner could not confirm the fork. The original request was kept for status checks.';
        break;
      case 'expired':
        problem = 'The runner no longer has a receipt for this request.';
        break;
    }
  }

  async function focusButton(selector: string): Promise<void> {
    await tick();
    if (mounted) root?.querySelector<HTMLButtonElement>(selector)?.focus();
  }

  function cancel(): void {
    checkpoint = null;
    problem = null;
    void focusButton('[data-fork-review]');
  }

  async function confirm(): Promise<void> {
    if (checkpoint === null || pending) return;
    pending = true;
    problem = null;
    try {
      await dispatch(ticket === null ? { action: 'prepare', checkpoint } : { action: 'status', ticket });
    } finally {
      pending = false;
    }
  }
</script>

<div class="fork" bind:this={root}>
  {#if checkpoint === null}
    <FormButton size="sm" tone="ghost" busy={pending} data-fork-review onclick={(event) => void review(event.currentTarget)}>Fork from here</FormButton>
  {:else}
    <p>Use this completed turn and recorded files from checkpoint <code>{checkpoint.commit.slice(0, 12)}</code> in a new writable worktree. Unrecorded files stay in the original worktree.</p>
    <div class="actions">
      <FormButton size="sm" busy={pending} data-fork-confirm onclick={() => void confirm()}>{ticket === null ? 'Create fork' : 'Check fork status'}</FormButton>
      {#if ticket === null}<FormButton size="sm" tone="ghost" disabled={pending} onclick={cancel}>Cancel</FormButton>{/if}
    </div>
  {/if}
  {#if problem !== null}<p role="status">{problem}</p>{/if}
</div>

<style>
  .fork { padding-block-end: var(--code-timeline-row-gap); }
  p { margin-block: 0 var(--code-timeline-row-gap); }
  .actions { display: flex; gap: var(--space-2); }
</style>
