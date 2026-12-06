<script lang="ts">
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import type { ReviewAction } from '$lib/agent-threads/workspace/comments';
  import type { Scope, Viewable, WorkspaceChanges } from '$lib/agent-threads/workspace/changes';
  import type { AddDraftContext } from '../../composer/context/context';
  import ChangesPanel, { type PanelState } from './ChangesPanel.svelte';

  interface Props {
    live: LiveThreads;
    thread: string;
    worktree?: string | undefined;
    repository?: string | undefined;
    onContext?: AddDraftContext | undefined;
  }

  const { live, thread, worktree, repository, onContext }: Props = $props();
  let observedScope = $state.raw<Scope>();
  let observedWorktree = $state<string>();
  let scope = $state<Scope>({ scope: 'uncommitted' });
  let refresh = $state(0);
  let turns = $state<readonly number[]>([]);
  let saving = $state<string>();
  let reviewing = $state(false);
  let markProblem = $state<string>();
  let contextMessage = $state('');
  let answer = $state<WorkspaceChanges | { result: 'unsupported' }>();
  const phase = $derived<PanelState>(
    answer === undefined ? 'loading' :
    answer.result === 'unsupported' ? 'unsupported' :
    answer.result === 'ready' ? 'ready' :
    answer.why === 'no_worktree' ? 'no-repository' : 'failed',
  );
  const WORDS = {
    no_worktree: 'Changes are available for threads with an Anima worktree.',
    unknown_checkpoint: 'This checkpoint is unavailable. Choose another scope.',
    records_held: 'Git reads are paused while a thread has access to Anima’s Git records.',
    expired: 'The saved Git records for this thread have expired.',
    unavailable: 'The local runner could not read changes. Try refreshing.',
  };
  const failure = $derived(answer?.result === 'refused' ? WORDS[answer.why] : undefined);

  async function mark(file: Viewable, viewed: boolean): Promise<void> {
    const current = answer;
    const choice = scope;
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
    const choice = scope;
    if (repository !== undefined || current?.result !== 'ready' || choice.scope === 'uncommitted' || reviewing || saving !== undefined) return false;
    reviewing = true;
    markProblem = undefined;
    const result = await live.call({ call: 'workspace_review', thread, review: action });
    const read = await live.workspaceChanges(thread, choice);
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
    contextMessage = onContext?.(thread, { kind: 'diff-hunk', sourceThread: thread, worktree, path, hunk, text, ...scope }) === true
      ? 'Added hunk to the message draft.'
      : 'This hunk could not be added to the message draft.';
  }

  async function readChanges(choice: Scope, name: string | undefined): Promise<WorkspaceChanges | { result: 'unsupported' }> {
    if (name === undefined) return live.workspaceChanges(thread, choice);
    const answer = await live.call({
      call: 'workspace_repository', thread, read: 'changes', repository: name,
      ...(choice.scope === 'uncommitted' ? {} : { scope: choice }),
    });
    return answer.ok && answer.outcome.outcome === 'workspace_changes' ? answer.outcome.result : { result: 'refused', why: 'unavailable' };
  }

  $effect(() => {
    const choice = scope;
    const requested = refresh;
    const root = worktree;
    let current = true;
    answer = undefined;
    markProblem = undefined;
    contextMessage = '';
    void readChanges(choice, repository).then((read) => {
      if (!current || scope !== choice || refresh !== requested || root !== worktree) return;
      if (read.result === 'ready') turns = read.turns;
      observedScope = choice;
      observedWorktree = root;
      answer = read;
    });
    return () => { current = false; };
  });
</script>

<ChangesPanel {scope} {turns} singleFile changes={answer?.result === 'ready' ? answer.changes : undefined} {phase} {failure}
  viewed={scope.scope !== 'uncommitted' && answer?.result === 'ready' ? answer.viewed : undefined}
  comments={repository === undefined && answer?.result === 'ready' ? answer.comments : undefined} {reviewing} onReview={repository === undefined && answer?.result === 'ready' && answer.commentable === true ? review : undefined}
  onHunk={onContext !== undefined && answer?.result === 'ready' && !answer.changes.truncated ? addHunk : undefined}
  {contextMessage} {saving} {markProblem} onViewed={(file, next) => void mark(file, next)}
  onScope={(next) => { scope = next; }}
  onRefresh={() => { refresh += 1; }}
/>
