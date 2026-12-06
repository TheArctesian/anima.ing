<script lang="ts">
  import { onDestroy } from 'svelte';
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import { desktopWebView } from '$lib/desktop/web-view/web-view';
  import Control from '../details/row/Control.svelte';
  import CodeIcon from '../icons/CodeIcon.svelte';
  import { gitRefusalWords } from './git';

  const { live, thread }: { live: LiveThreads; thread: string } = $props();
  let busy = $state(false);
  let problem = $state<string>();
  let active = true;
  onDestroy(() => { active = false; });

  async function open(): Promise<void> {
    if (busy) return;
    busy = true;
    problem = undefined;
    const reply = await live.call({ call: 'workspace_pull_request', thread });
    if (!active) return;
    if (!reply.ok) problem = reply.words;
    else if (reply.outcome.outcome !== 'git') problem = 'The runner could not prepare the pull request page.';
    else if (reply.outcome.result === 'refused') problem = gitRefusalWords(reply.outcome.reason, 'The runner could not prepare the pull request page.');
    else if (reply.outcome.result === 'pull_request') {
      try {
        await desktopWebView.openSystemBrowser(reply.outcome.url);
      } catch {
        if (active) problem = 'The system browser could not open the pull request page. Try again.';
      }
    } else problem = 'The runner could not prepare the pull request page.';
    if (active) busy = false;
  }
</script>

<Control blocked={busy} aria-busy={busy} onclick={() => { void open(); }}>
  <CodeIcon name="git-pull-request" />
  <span class="details-label">{busy ? 'Opening pull request page…' : 'Open pull request page'}</span>
  <CodeIcon name="external-link" />
</Control>
{#if problem !== undefined}<p role="alert">{problem}</p>{/if}

<style>
  p {
    margin: var(--space-1) var(--details-row-pad);
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
  }
</style>
