<script lang="ts">
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import type { RepositoryStatus } from '$lib/agent-threads/workspace/repository-status';
  import IconButton from '../../kit/IconButton.svelte';
  import Tooltip from '../../kit/Tooltip.svelte';

  const { live, thread, repository }: { live: LiveThreads; thread: string; repository: string } = $props();
  let refresh = $state(0);
  let status = $state<RepositoryStatus>();
  let reading = $state(false);
  let problem = $state<string>();
  const changed = $derived(status === undefined ? '' : status.files === 0 ? 'Clean worktree' : `${status.files} changed ${status.files === 1 ? 'file' : 'files'}`);

  function tracking(result: RepositoryStatus): string {
    if (result.detached) return 'Detached HEAD';
    if (!result.hasRemote) return 'No remote';
    if (!result.hasUpstream) return 'No tracking branch';
    if (result.ahead === 0 && result.behind === 0) return 'Matches local tracking ref';
    return [result.ahead > 0 ? `${result.ahead} ahead` : '', result.behind > 0 ? `${result.behind} behind` : ''].filter(Boolean).join(', ');
  }

  $effect(() => {
    const request = { call: 'workspace_repository', thread, read: 'status', repository } as const;
    const revision = refresh;
    status = undefined;
    if (live.linked !== true) {
      reading = false;
      problem = 'Connect to the runner to read Git status.';
      return;
    }
    let current = true;
    reading = true;
    problem = undefined;
    void live.call(request).then((answer) => {
      if (!current || refresh !== revision) return;
      reading = false;
      if (answer.ok && answer.outcome.outcome === 'git_read' && answer.outcome.status !== null) status = answer.outcome.status;
      else problem = answer.ok ? 'Git status is unavailable.' : answer.words;
    });
    return () => { current = false; };
  });
</script>

<div class="status" role="group" aria-label="Local Git status">
  <span role="status">{reading ? 'Reading Git status…' : status === undefined ? problem : `${changed} · ${tracking(status)}`}</span>
  <Tooltip text="Refresh Git status"><IconButton label="Refresh Git status" icon="refresh-cw" disabled={reading || live.linked !== true} onclick={() => { refresh += 1; }} /></Tooltip>
</div>

<style>
  .status { display: flex; align-items: center; justify-content: space-between; gap: var(--space-2); padding-inline: var(--space-3); font-size: var(--code-text-meta); }
</style>
