<script lang="ts" module>
  export interface RestoreStatus {
    receipt?: string;
    notice: string;
  }
</script>

<script lang="ts">
  import { onDestroy } from 'svelte';
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import type { Checkpoint } from '$lib/agent-threads/workspace/changes';
  import type { RestoreOutcome, RestoreRequest } from '$lib/agent-threads/workspace/restore';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import PatchView from '../changes/PatchView.svelte';
  import { gitRefusalWords } from '../git';
  import '../git.css';

  const { live, thread, worktree, repository, checkpoint, onChanged, status }: {
    live: LiveThreads;
    thread: string;
    worktree: string;
    repository: string;
    checkpoint: Checkpoint;
    onChanged: (status: RestoreStatus) => void;
    status: RestoreStatus | undefined;
  } = $props();
  const turns = $derived(live.threads.get(thread)?.row.state);
  const receipt = $derived(status?.receipt);
  const paused = $derived(turns !== 'idle' && turns !== 'stopped');
  let dialog = $state<'preview' | 'undo'>();
  const title = $derived(dialog === 'undo' ? 'Undo file restore' : 'Restore files');
  let busy = $state(false);
  let problem = $state<string>();
  let plan = $state<Extract<RestoreOutcome, { result: 'restore_preview' }>>();
  let active = true;
  onDestroy(() => { active = false; });

  async function send(request: RestoreRequest): Promise<RestoreOutcome | undefined> {
    if (busy || paused || repository === '') return undefined;
    busy = true;
    problem = undefined;
    const result = await live.call({ call: 'git_v2', git: 'restore_files', thread, repository, ...request });
    if (!active && request.restore === 'preview') return undefined;
    busy = false;
    if (!result.ok) problem = result.words;
    else if (result.outcome.outcome === 'git') {
      const response = result.outcome;
      if (response.result === 'refused') problem = gitRefusalWords(response.reason);
      else if (response.result === 'restore_preview' || response.result === 'files_restored' || response.result === 'restore_undone') return response;
    }
    problem ??= 'The runner did not confirm the file restore. Check the worktree before retrying.';
    return undefined;
  }

  async function preview(): Promise<void> {
    dialog = 'preview';
    plan = undefined;
    const result = await send({ restore: 'preview', turn: checkpoint.turn });
    if (result?.result !== 'restore_preview') return;
    if (result.turn === checkpoint.turn && result.checkpoint === checkpoint.commit) plan = result;
    else problem = 'This checkpoint changed. Refresh the Changes panel and review the files again.';
  }

  async function confirm(): Promise<void> {
    if (dialog === 'undo' && receipt !== undefined) {
      const result = await send({ restore: 'undo', receipt });
      if (result?.result === 'restore_undone') {
        if (active) close();
        onChanged({ notice: 'Restored the files from before the restore.' });
      }
    } else if (dialog === 'preview' && plan?.preview !== undefined) {
      const result = await send({ restore: 'apply', turn: plan.turn, checkpoint: plan.checkpoint, preview: plan.preview });
      if (result?.result === 'files_restored') {
        if (active) close();
        onChanged({ receipt: result.receipt, notice: 'Files restored. The conversation and checkpoints are still available.' });
      }
    }
  }

  function close(): void {
    if (!busy) {
      dialog = undefined;
      plan = undefined;
      problem = undefined;
    }
  }
</script>

<div class="restore">
  <FormButton size="sm" disabled={paused || repository === ''} onclick={() => { void preview(); }}>Preview file restore</FormButton>
  {#if receipt !== undefined}
    <FormButton size="sm" tone="ghost" disabled={paused} onclick={() => { dialog = 'undo'; }}>Undo file restore</FormButton>
  {/if}
  {#if status !== undefined}<span role="status">{status.notice}</span>{/if}
</div>

<Modal open={dialog !== undefined} {title} onClose={close} preset="md">
  <p class="words">Worktree <code>{worktree}</code></p>
  <p class="words">{dialog === 'undo' ? 'Recover the files from before the restore if the worktree still matches the restored files.' : 'Review what will change when the worktree is restored. The conversation and other checkpoints stay available.'}</p>
  {#if problem !== undefined}<p class="problem" role="alert">{problem}</p>{/if}
  {#if dialog === 'preview'}
    {#if busy && plan === undefined}<p role="status">Preparing file restore preview…</p>{/if}
    {#if plan !== undefined}
      <p class="words">Turn {plan.turn} · <code>{plan.checkpoint}</code></p>
      {#if plan.changes.files.length === 0}<p>The files already match this checkpoint.</p>
      {:else if plan.preview === undefined}<p>The runner could not prepare a complete textual preview for these files.</p>{/if}
      <div class="patches">
        {#each plan.changes.files as file (file.path)}
          <details>
            <summary>{file.path}</summary>
            <PatchView path={file.path} patch={file.patch} />
          </details>
        {/each}
      </div>
    {/if}
  {/if}
  {#snippet footer()}
    <FormButton disabled={busy} onclick={close}>Cancel</FormButton>
    <FormButton tone="danger" {busy} disabled={paused || (dialog === 'preview' && plan?.preview === undefined) || (dialog === 'undo' && receipt === undefined)} onclick={() => { void confirm(); }}>
      {dialog === 'undo' ? 'Undo restore' : 'Restore these files'}
    </FormButton>
  {/snippet}
</Modal>

<style>
  .restore { display: flex; align-items: center; flex-wrap: wrap; gap: var(--space-2); padding: var(--space-2); }
  .restore span { font-size: var(--git-meta); color: var(--git-quiet); }
  .words { overflow-wrap: anywhere; }
  .problem { color: var(--status-down-text); }
  .patches { max-block-size: 35vh; overflow: auto; }
  summary { cursor: pointer; overflow-wrap: anywhere; padding-block: var(--space-1); }
</style>
