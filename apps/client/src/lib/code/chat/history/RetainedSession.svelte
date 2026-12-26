<script lang="ts">
  import { onDestroy } from 'svelte';
  import type { RetainedProvider, RetainedSession } from '$lib/agent-threads/live/history/retained';
  import { parts } from '$lib/agent-threads/thread';
  import Markdown from '$lib/agent-threads/view/Markdown.svelte';
  import ToolBlock from '$lib/agent-threads/view/ToolBlock.svelte';
  import { readRetainedSession } from '$lib/desktop/agent-threads/shell';

  const { provider, session, onOpen }: { provider: RetainedProvider; session: string; onOpen: () => void } = $props();
  const name = $derived(provider === 'codex' ? 'Codex' : 'Claude Code');
  type Read = { phase: 'loading' } | { phase: 'failed' } | { phase: 'ready'; excerpt: RetainedSession };
  let read = $state<Read>();
  let active = true;
  onDestroy(() => { active = false; });

  async function open(event: Event): Promise<void> {
    if (!(event.currentTarget instanceof HTMLDetailsElement) || !event.currentTarget.open) return;
    onOpen();
    if (read?.phase === 'loading' || read?.phase === 'ready') return;
    read = { phase: 'loading' };
    try {
      const excerpt = await readRetainedSession(provider, session);
      if (active) read = { phase: 'ready', excerpt };
    } catch {
      if (active) read = { phase: 'failed' };
    }
  }
</script>

<details class="retained" ontoggle={open}>
  <summary>View local {name} session file</summary>
  {#if read?.phase === 'loading'}
    <p role="status">Reading the local session file…</p>
  {:else if read?.phase === 'failed'}
    <p role="status">The local session file could not be verified or read.</p>
  {:else if read?.phase === 'ready'}
    <p>Completed turns from the beginning of the local session file. This view is separate from the live conversation.</p>
    {#if read.excerpt.limited}<p>This excerpt ends at the last completed turn verified within the read limits.</p>{/if}
    {#each read.excerpt.turns as turn (turn.sourceTurn)}
      <section class="turn">
        {#each parts(turn.entries) as part, index (index)}
          {#if part.kind === 'tools'}
            <ToolBlock tools={part.tools} open={false} />
          {:else if part.entry.kind === 'prompt'}
            <p class="speaker">You</p><Markdown text={part.entry.text} />
          {:else if part.entry.kind === 'reply'}
            <p class="speaker">{name}</p><Markdown text={part.entry.text} />
          {:else if part.entry.kind === 'reasoning'}
            <details><summary>Reasoning</summary><Markdown text={part.entry.text} /></details>
          {/if}
        {/each}
      </section>
    {:else}
      <p>No verified completed turns are available.</p>
    {/each}
  {/if}
</details>

<style>
  .retained {
    text-align: start;
    margin-block-start: var(--space-2);
  }

  summary {
    cursor: pointer;
    inline-size: fit-content;
  }

  @media (pointer: coarse) {
    summary {
      box-sizing: border-box;
      min-block-size: var(--target-min-touch);
      padding-block: var(--space-3);
    }
  }

  .retained > p {
    margin-block: var(--space-1) var(--space-2);
  }

  summary:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
  }

  .turn {
    padding-block: var(--space-3);
    border-block-start: var(--border-thin) solid var(--border-subtle);
    color: var(--text);
    font-size: var(--code-text-body);
  }

  .speaker {
    margin-block: var(--space-2) var(--space-1);
    color: var(--code-quiet-text);
    font-weight: var(--weight-medium);
  }
</style>
