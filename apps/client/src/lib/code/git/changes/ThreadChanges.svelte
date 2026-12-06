<script lang="ts">
  import { untrack } from 'svelte';
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import type { ReviewAction } from '$lib/agent-threads/workspace/comments';
  import type { Scope, Viewable, WorkspaceChanges } from '$lib/agent-threads/workspace/changes';
  import type { AddDraftContext } from '../../composer/context/context';
  import FileRestore, { type RestoreStatus } from '../dialogs/FileRestore.svelte';
  import CommitReview from '../dialogs/CommitReview.svelte';
  import ChangesPanel, { type PanelState } from './ChangesPanel.svelte';

  interface Props {
    live: LiveThreads;
    thread: string;
    worktree?: string | undefined;
    repository?: string | undefined;
    reviewEnd?: number | undefined;
    onContext?: AddDraftContext | undefined;
    restoreStatus: RestoreStatus | undefined;
    onRestore: (worktree: string, status: RestoreStatus) => void;
  }

  const { live, thread, worktree, repository, reviewEnd, onContext, restoreStatus, onRestore }: Props = $props();
  let observedScope = $state.raw<Scope>();
  let observedWorktree = $state<string>();
  let selectedEnd = $state(untrack(() => reviewEnd));
  let scope = $state<Scope>({ scope: untrack(() => reviewEnd) === undefined ? 'uncommitted' : 'thread' });
  let refresh = $state(0);
  let turns = $state<readonly number[]>([]);
  let saving = $state<string>();
  let reviewing = $state(false);
  let markProblem = $state<string>();
  let contextMessage = $state('');
  let commitNotice = $state<string>();
  let answer = $state<WorkspaceChanges | { result: 'unsupported' }>();
  const checkpoint = $derived(answer?.result === 'ready' ? answer.checkpoint : undefined);
  const shown = $derived<Scope>(selectedEnd !== undefined && checkpoint !== undefined ? { scope: 'turn', turn: checkpoint.turn } : scope);
  const phase = $derived<PanelState>(
    answer === undefined ? 'loading' :
    answer.result === 'unsupported' ? 'unsupported' :
    answer.result === 'ready' ? 'ready' :
    answer.why === 'no_worktree' ? 'no-repository' : 'failed',
  );
  const WORDS = {
    no_worktree: 'Changes are available for threads with an Anima worktree.',
    unknown_checkpoint: 'An exact checkpoint for this turn is unavailable. Refresh or choose another scope.',
    records_held: 'Git reads are paused while a thread has access to Anima’s Git records.',
    expired: 'The saved Git records for this thread have expired.',
    unavailable: 'The local runner could not read changes. Try refreshing.',
  };
  const failure = $derived(answer?.result === 'refused' ? WORDS[answer.why] : undefined);

  async function mark(file: Viewable, viewed: boolean): Promise<void> {
    const current = answer;
    const choice = shown;
    if (current?.result !== 'ready' || current.viewed === undefined || choice.scope === 'uncommitted' || reviewing || saving !== undefined) return;
    saving = file.path;
    markProblem = undefined;
    const view = { thread, scope: choice, path: file.path, proof: file.proof, viewed };
    const result = await live.call(repository === undefined
      ? { call: 'workspace_viewed', ...view }
      : { call: 'workspace_repository_viewed', repository, view });
    saving = undefined;
    if (answer !== current) return;
    if (!result.ok || result.outcome.outcome !== 'ok') {
      markProblem = result.ok ? 'The runner could not confirm the Viewed mark.' : result.words;
      return;
    }
    answer = { ...current, viewed: current.viewed.map((item) => item.path === file.path ? { ...item, state: viewed ? 'viewed' : 'unviewed' } : item) };
  }

  async function review(action: ReviewAction): Promise<boolean> {
    const current = answer;
    const choice = shown;
    if (current?.result !== 'ready' || choice.scope === 'uncommitted' || reviewing || saving !== undefined) return false;
    reviewing = true;
    markProblem = undefined;
    const result = await live.call({ call: 'workspace_review', thread, review: action, ...(repository === undefined ? {} : { repository }) });
    const read = await readChanges(scope, selectedEnd);
    reviewing = false;
    if (answer !== current) return false;
    answer = read;
    if (!result.ok || result.outcome.outcome !== 'ok') {
      markProblem = result.ok ? 'The runner could not confirm the review.' : result.words;
      return false;
    }
    return true;
  }

  function addHunk(path: string, hunk: string, text: string): void {
    if (scope !== observedScope || worktree !== observedWorktree || answer?.result !== 'ready' || answer.changes.truncated) return;
    contextMessage = onContext?.(thread, { kind: 'diff-hunk', sourceThread: thread, worktree, path, hunk, text, ...shown }) === true
      ? 'Added hunk to the message draft.'
      : 'This hunk could not be added to the message draft.';
  }

  async function readChanges(choice: Scope, end: number | undefined): Promise<WorkspaceChanges | { result: 'unsupported' }> {
    const read = repository === undefined ? await live.workspaceChanges(thread, choice, end) : await readRepositoryChanges(repository, choice, end);
    if (end !== undefined && read.result === 'ready' && read.checkpoint?.turnEnd !== end) return { result: 'refused', why: 'unknown_checkpoint' };
    return read;
  }

  async function readRepositoryChanges(name: string, choice: Scope, end: number | undefined): Promise<WorkspaceChanges | { result: 'unsupported' }> {
    const answer = await live.call({
      call: 'workspace_repository', thread, read: 'changes', repository: name,
      ...(choice.scope === 'uncommitted' ? {} : { scope: choice }),
      ...(end === undefined ? {} : { turn_end: end }),
    });
    return answer.ok && answer.outcome.outcome === 'workspace_changes' ? answer.outcome.result : { result: 'refused', why: 'unavailable' };
  }

  $effect(() => {
    const choice = scope;
    const requested = refresh;
    const end = selectedEnd;
    const root = worktree;
    let current = true;
    answer = undefined;
    markProblem = undefined;
    contextMessage = '';
    void readChanges(choice, end).then((read) => {
      if (!current || scope !== choice || selectedEnd !== end || refresh !== requested || root !== worktree) return;
      if (read.result === 'ready') turns = read.turns;
      observedScope = choice;
      observedWorktree = root;
      answer = read;
    });
    return () => { current = false; };
  });
</script>

<ChangesPanel scope={shown} {turns} {checkpoint} {worktree} singleFile changes={answer?.result === 'ready' ? answer.changes : undefined} {phase} {failure}
  viewed={shown.scope !== 'uncommitted' && answer?.result === 'ready' ? answer.viewed : undefined}
  comments={answer?.result === 'ready' ? answer.comments : undefined} {reviewing} onReview={answer?.result === 'ready' && answer.commentable === true ? review : undefined}
  onHunk={onContext !== undefined && answer?.result === 'ready' && !answer.changes.truncated ? addHunk : undefined}
  {contextMessage} {saving} {markProblem} onViewed={(file, next) => void mark(file, next)}
  onScope={(next) => { selectedEnd = undefined; scope = next; }}
  onRefresh={() => { refresh += 1; }}
>
  {#snippet actions()}
    {#if repository === undefined && worktree !== undefined && shown.scope === 'uncommitted' && live.linked === true}
      <CommitReview {live} {thread} {worktree} bind:notice={commitNotice} onChanged={() => { refresh += 1; }} />
    {/if}
    {#if checkpoint !== undefined && worktree !== undefined && shown.scope === 'turn' && live.linked === true}
      {@const root = worktree}
      <FileRestore {live} {thread} worktree={root} repository={repository ?? root.split('/').at(-1) ?? ''} {checkpoint}
        status={restoreStatus} onChanged={(status) => { onRestore(root, status); refresh += 1; }} />
    {/if}
  {/snippet}
</ChangesPanel>
