<script lang="ts">
  import { onDestroy } from 'svelte';
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import type { Changes } from '$lib/agent-threads/workspace/changes';
  import type { CommitStatus, GitWriteOutcome, GitWriteRequest } from '$lib/agent-threads/workspace/git-write';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import CommitDialog, { type CommitAsk } from './CommitDialog.svelte';
  import { gitRefusalWords } from '../git';

  let { live, thread, worktree, onChanged, notice = $bindable() }: {
    live: LiveThreads;
    thread: string;
    worktree: string;
    onChanged: () => void;
    notice: string | undefined;
  } = $props();
  const repository = $derived(worktree.split('/').at(-1) ?? '');
  const idle = $derived(live.threads.get(thread)?.row.state === 'idle' || live.threads.get(thread)?.row.state === 'stopped');
  let busy = $state(false);
  let active = true;
  let problem = $state<string>();
  let patch = $state<Changes>();
  let status = $state<CommitStatus>();
  const ready = $derived(patch !== undefined && status !== undefined && status.settings.length === 0);
  onDestroy(() => { active = false; });

  async function request(action: GitWriteRequest): Promise<GitWriteOutcome | undefined> {
    const result = await live.call({ call: 'git_v2', thread, repository, ...action });
    if (!active) return undefined;
    if (!result.ok) problem = result.words;
    else if (result.outcome.outcome === 'git') {
      switch (result.outcome.result) {
        case 'refused':
          problem = gitRefusalWords(result.outcome.reason);
          break;
        case 'status':
        case 'changes':
        case 'committed':
        case 'trusted':
          return result.outcome;
      }
    }
    problem ??= 'The runner could not confirm the Git action. Check the worktree before trying again.';
    return undefined;
  }

  async function prepare(): Promise<void> {
    const reported = await request({ git: 'status' });
    if (reported?.result !== 'status') return;
    status = reported.status;
    if (reported.status.settings.length > 0) return;
    const outcome = await request({ git: 'review_commit' });
    if (outcome?.result !== 'changes') return;
    if (outcome.patch.snapshot === undefined) {
      problem = outcome.patch.files.length === 0 ? 'There are no changes to commit.' : 'Anima could not show a complete textual patch. Inspect these files in the worktree.';
      return;
    }
    patch = outcome.patch;
  }

  async function review(): Promise<void> {
    if (busy || !idle || repository === '') return;
    busy = true;
    problem = undefined;
    patch = undefined;
    status = undefined;
    await prepare();
    busy = false;
  }

  async function trust(): Promise<void> {
    const digest = status?.digest;
    if (busy || digest === undefined || !idle) return;
    busy = true;
    problem = undefined;
    if ((await request({ git: 'trust', shown: digest }))?.result === 'trusted') await prepare();
    busy = false;
  }

  async function commit(ask: CommitAsk): Promise<void> {
    const reviewed = patch?.snapshot;
    if (reviewed === undefined || !ready || busy || !idle) return;
    const { message, files, newBranch } = ask;
    busy = true;
    problem = undefined;
    const reply = await request({ git: 'commit', message, reviewed, ...(files === undefined ? {} : { files }), ...(newBranch === undefined ? {} : { new_branch: newBranch }) });
    busy = false;
    if (reply?.result !== 'committed') return;
    close();
    notice = 'Committed ' + reply.commit.slice(0, 12);
    onChanged();
  }

  function close(): void {
    if (busy) return;
    status = undefined;
    patch = undefined;
    problem = undefined;
  }
</script>

<div class="review">
  <FormButton size="sm" disabled={!idle} busy={busy && status === undefined} onclick={() => { void review(); }}>Review for commit</FormButton>
  {#if notice !== undefined}<span role="status">{notice}</span>{/if}
  {#if problem !== undefined && !ready && (status?.settings.length ?? 0) === 0}<p role="alert">{problem}</p>{/if}
</div>

{#if status !== undefined && status.settings.length > 0}
  <Modal open title="Review Git settings" onClose={close} preset="md">
    <p>Accept the new identity, destination or hook settings before committing.</p>
    <ul>{#each status.settings as setting (setting)}<li><code>{setting}</code></li>{/each}</ul>
    {#if problem !== undefined}<p role="alert">{problem}</p>{/if}
    {#snippet footer()}
      <FormButton disabled={busy} onclick={close}>Cancel</FormButton>
      <FormButton tone="primary" {busy} disabled={!idle || status?.digest === undefined} onclick={() => { void trust(); }}>Accept settings</FormButton>
    {/snippet}
  </Modal>
{:else if ready && patch !== undefined && status !== undefined}
  <CommitDialog open folder={worktree} {patch} status={{ ...(status.branch === undefined ? {} : { branch: status.branch }), files: patch.files, is_default_branch: status.isDefault }}
    {busy} failure={problem} onCommit={(ask) => { void commit(ask); }} onCancel={close} />
{/if}

<style>
  .review { display: flex; align-items: center; flex-wrap: wrap; gap: var(--space-2); padding: var(--space-2); }
  .review span, .review p { font-size: var(--git-meta); overflow-wrap: anywhere; }
  .review p { margin: 0; color: var(--status-down-text); }
  ul { overflow-wrap: anywhere; }
</style>
