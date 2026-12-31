<script lang="ts">
  import { onDestroy } from 'svelte';
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import type { CommitStatus, GitWriteRequest, Pushed, PushPreview } from '$lib/agent-threads/workspace/git-write';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import Control from '../../details/row/Control.svelte';
  import GitIcon from '../GitIcon.svelte';
  import { gitRefusalWords } from '../git';
  import ReviewGitSettings from './ReviewGitSettings.svelte';

  const { live, thread, worktree }: { live: LiveThreads; thread: string; worktree: string } = $props();
  const repository = $derived(worktree.split('/').at(-1) ?? '');
  const run = $derived(live.threads.get(thread)?.row.state);
  const idle = $derived(run === 'idle' || run === 'stopped');
  let active = true;
  let busy = $state(false);
  let problem = $state<string>();
  let status = $state<CommitStatus>();
  let plan = $state<PushPreview>();
  let receipt = $state<Pushed>();
  const statusOfHook = {
    passed: 'The pre-push hook passed.',
    no_hook: 'No executable pre-push hook was found.',
    skipped: 'Pre-push hooks were skipped for this thread.'
  } as const;
  onDestroy(() => { active = false; });

  async function request(action: GitWriteRequest) {
    const reply = await live.call({ call: 'git_v2', thread, repository, ...action });
    if (!active) return undefined;
    if (!reply.ok) problem = action.git === 'confirm_push' ? 'The runner did not confirm the push. Check the destination before retrying.' : reply.words;
    else if (reply.outcome.outcome === 'git') {
      if (reply.outcome.result === 'refused') problem = gitRefusalWords(reply.outcome.reason, 'The runner could not confirm the push. Check the destination and any pre-push hook before retrying.');
      else return reply.outcome;
    }
    problem ??= 'The runner could not confirm this Git action.';
    return undefined;
  }

  async function prepare(): Promise<void> {
    const result = await request({ git: 'status' });
    if (result?.result !== 'status') return;
    status = result.status;
    if (status.settings.length !== 0) return;
    const preview = await request({ git: 'preview_push' });
    if (preview?.result === 'push_preview') plan = preview;
  }

  async function review(): Promise<void> {
    if (busy || !idle || repository === '') return;
    close();
    receipt = undefined;
    busy = true;
    await prepare();
    busy = false;
  }

  async function accept(): Promise<void> {
    const shown = status?.digest;
    if (busy || !idle || shown === undefined) return;
    busy = true;
    problem = undefined;
    if ((await request({ git: 'trust', shown }))?.result === 'trusted') await prepare();
    busy = false;
  }

  async function confirm(): Promise<void> {
    const reviewed = plan;
    if (busy || !idle || reviewed === undefined) return;
    busy = true;
    problem = undefined;
    const result = await request({ git: 'confirm_push', review: reviewed.review });
    busy = false;
    status = undefined;
    plan = undefined;
    if (result?.result === 'pushed' && result.remote === reviewed.remote && result.url === reviewed.url && result.branch === reviewed.branch) receipt = result;
    else problem ??= 'The runner did not confirm the reviewed destination. Check it before retrying.';
  }

  function close(): void {
    if (busy) return;
    problem = undefined;
    status = undefined;
    plan = undefined;
  }
</script>

<Control blocked={!idle || busy} aria-busy={busy} onclick={() => { void review(); }}>
  <GitIcon name="cloud-upload" />
  <span class="details-label">Review push</span>
</Control>

{#if problem !== undefined && plan === undefined && (status?.settings.length ?? 0) === 0}
  <p class="notice" role="alert">{problem}</p>
{/if}
{#if receipt !== undefined}
  <p class="notice" role="status">
    {receipt.previouslyPushed ? 'This commit was previously confirmed at' : 'Pushed to'} {receipt.remote} · {receipt.branch}.
    {receipt.prePush === undefined ? '' : statusOfHook[receipt.prePush]}
  </p>
{/if}

{#if status !== undefined && status.settings.length > 0}
  <ReviewGitSettings action="pushing" {status} {busy} {idle} {problem} onClose={close} onAccept={() => { void accept(); }} />
{/if}

<Modal open={plan !== undefined} solid title="Review push" onClose={close} preset="md">
  {#if plan !== undefined}
    <dl>
      <dt>Destination</dt><dd>{plan.remote} · <code>{plan.url}</code></dd>
      <dt>Branch</dt><dd><code>{plan.branch}</code></dd>
      <dt>Commit</dt><dd><code>{plan.commit}</code></dd>
    </dl>
    <p>Git LFS transfers are not verified by Anima.</p>
  {/if}
  {#snippet footer()}
    <!-- The preview can mount before busy clears. Keep Cancel first in the focus order while clicks are blocked. -->
    <FormButton aria-disabled={busy} onclick={close}>Cancel</FormButton>
    <FormButton tone="primary" {busy} disabled={!idle} onclick={() => { void confirm(); }}>Push reviewed commit</FormButton>
  {/snippet}
</Modal>

<style>
  .notice { margin: var(--space-1) var(--details-row-pad); color: var(--code-quiet-text); font-size: var(--code-text-meta); }
  dd, .notice { overflow-wrap: anywhere; }
</style>
