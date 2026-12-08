<script lang="ts">
  import { onMount } from 'svelte';
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import type { RemoteCheck } from '$lib/agent-threads/workspace/git-remote';
  import Control from '../details/row/Control.svelte';
  import GitIcon from './GitIcon.svelte';
  import { gitRefusalWords } from './git';

  const { live, thread, worktree }: { live: LiveThreads; thread: string; worktree: string } = $props();
  const repository = $derived(worktree.split('/').at(-1) ?? '');
  let found = $state<RemoteCheck>();
  let problem = $state<string>();
  let busy = $state(false);
  let active = true;
  let generation = 0;
  const when = $derived(found === undefined ? undefined : new Date(found.askedAt * 1000));
  const timeFormat = new Intl.DateTimeFormat(undefined, { month: 'short', day: 'numeric', hour: 'numeric', minute: '2-digit' });

  function description(check: RemoteCheck): string {
    if (check.fromAnima && check.commit !== null) {
      const reported = check.commit === check.local ? 'Current commit recorded in Anima’s push receipt.' : 'Anima last pushed ' + check.commit.slice(0, 12) + '.';
      return check.failed ? 'Remote check failed. ' + reported : reported;
    }
    if (check.failed) return 'Could not check the remote.';
    if (check.commit === null) return 'Branch was absent at this destination.';
    if (check.commit === check.local) return 'Local commit matches the last remote observation.';
    return 'Last observed remote commit ' + check.commit.slice(0, 12) + ' differs from the local commit.';
  }

  async function load(git: 'status' | 'ask_remote'): Promise<void> {
    if (repository === '' || (git === 'ask_remote' && busy)) return;
    const own = ++generation;
    if (git === 'ask_remote') {
      busy = true;
      problem = undefined;
      found = undefined;
    }
    const result = await live.call({ call: 'git_v2', git, thread, repository });
    if (!active || own !== generation) return;
    busy = false;
    if (result.ok && result.outcome.outcome === 'git') {
      if (result.outcome.result === 'remote_checked') found = result.outcome.check;
      else if (result.outcome.result === 'status') found = result.outcome.status.remote;
      else if (git === 'ask_remote' && result.outcome.result === 'refused') problem = gitRefusalWords(result.outcome.reason, 'The runner could not check this remote.');
    } else if (!result.ok && git === 'ask_remote') problem = result.words;
  }

  onMount(() => {
    void load('status');
    return () => { active = false; };
  });
</script>

<Control blocked={busy} aria-busy={busy} onclick={() => { void load('ask_remote'); }}>
  <GitIcon name="git-branch" />
  <span class="details-label">{busy ? 'Checking remote branch…' : 'Check remote branch'}</span>
</Control>
{#if problem !== undefined}<p role="alert">{problem}</p>{/if}
{#if found !== undefined && when !== undefined}
  <p role="status">
    {description(found)}<br />
    {found.remote} · {found.branch}<br />
    {found.fromAnima && !found.failed ? 'Pushed' : 'Checked'} <time datetime={when.toISOString()}>{timeFormat.format(when)}</time>
  </p>
{/if}

<style>
  p { margin: var(--space-1) var(--details-row-pad); color: var(--code-quiet-text); font-size: var(--code-text-meta); overflow-wrap: anywhere; }
</style>
