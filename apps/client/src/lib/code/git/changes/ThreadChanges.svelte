<script lang="ts">
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import type { Scope, Viewable, WorkspaceChanges } from '$lib/agent-threads/workspace/changes';
  import ChangesPanel, { type PanelState } from './ChangesPanel.svelte';

  interface Props {
    live: LiveThreads;
    thread: string;
  }

  const { live, thread }: Props = $props();
  let scope = $state<Scope>({ scope: 'uncommitted' });
  let refresh = $state(0);
  let turns = $state<readonly number[]>([]);
  let saving = $state<string>();
  let markProblem = $state<string>();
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
    if (current?.result !== 'ready' || current.viewed === undefined || choice.scope === 'uncommitted' || saving !== undefined) return;
    saving = file.path;
    markProblem = undefined;
    const result = await live.call({ call: 'workspace_viewed', thread, scope: choice, path: file.path, proof: file.proof, viewed });
    saving = undefined;
    if (answer !== current) return;
    if (!result.ok || result.outcome.outcome !== 'ok') {
      markProblem = result.ok ? 'The runner could not confirm the Viewed mark.' : result.words;
      return;
    }
    answer = { ...current, viewed: current.viewed.map((item) => item.path === file.path ? { ...item, state: viewed ? 'viewed' : 'unviewed' } : item) };
  }

  $effect(() => {
    const choice = scope;
    const requested = refresh;
    let current = true;
    answer = undefined;
    markProblem = undefined;
    void live.workspaceChanges(thread, choice).then((read) => {
      if (!current || scope !== choice || refresh !== requested) return;
      if (read.result === 'ready') turns = read.turns;
      answer = read;
    });
    return () => { current = false; };
  });
</script>

<ChangesPanel {scope} {turns} singleFile changes={answer?.result === 'ready' ? answer.changes : undefined} {phase} {failure}
  viewed={scope.scope !== 'uncommitted' && answer?.result === 'ready' ? answer.viewed : undefined}
  {saving} {markProblem} onViewed={(file, next) => void mark(file, next)}
  onScope={(next) => { scope = next; }}
  onRefresh={() => { refresh += 1; }}
/>
