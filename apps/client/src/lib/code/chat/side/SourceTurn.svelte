<script lang="ts">
  import type { RunLineage } from '$lib/agent-threads/live/details';
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import { shownTitle } from '$lib/agent-threads/thread';
  import { turnsOf } from '../../timeline/turns';

  const { lineage, live }: { lineage: RunLineage; live: LiveThreads | null } = $props();
  let open = $state(false);
  const parent = $derived(open ? live?.threads.get(lineage.parent) : undefined);
  const source = $derived(parent === undefined ? undefined : turnsOf(parent.entries, { streaming: '', asks: [], working: false })
    .find((turn) => turn.sourceTurn === lineage.sourceTurn && turn.ended !== null && !turn.stopped));
  const replies = $derived(source?.parts.flatMap((part) => part.kind === 'reply' && !part.streaming ? [{ key: part.key, text: part.text }] : []).slice(-3) ?? []);
  const prompt = $derived(source?.prompt?.text);

  const MAX_EXCERPT = 4_000;

  function excerpt(text: string): string {
    if (text.length <= MAX_EXCERPT) return text;
    return `${text.slice(0, MAX_EXCERPT)}…`;
  }
</script>

<details bind:open>
  <summary>Source turn</summary>
  {#if open}
    {#if source === undefined}
      <p>The completed source turn isn’t in the loaded parent history.</p>
    {:else}
      <p>{parent === undefined ? 'Parent conversation' : shownTitle(parent.row)}{#if source.ended !== null} · <time datetime={source.ended.toISOString()}>{source.ended.toLocaleString()}</time>{/if}</p>
      <p>This Side Chat starts from the parent conversation through this completed turn.</p>
      <div class="anchor">
        {#if prompt !== undefined && prompt !== ''}
          <h3>Prompt</h3>
          <blockquote aria-label="Source prompt">{excerpt(prompt)}</blockquote>
        {/if}
        {#if replies.length > 0}
          <h3>Replies in the loaded history</h3>
          <div aria-label="Source replies">
            {#each replies as reply (reply.key)}<blockquote>{excerpt(reply.text)}</blockquote>{/each}
          </div>
        {/if}
      </div>
    {/if}
  {/if}
</details>

<style>
  details {
    min-inline-size: 0;
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
  }

  summary {
    inline-size: fit-content;
    max-inline-size: 100%;
    cursor: pointer;
  }

  .anchor { max-block-size: 14rem; overflow: auto; }

  h3 { margin-block: var(--space-2) 0; font-size: inherit; color: var(--text); }

  blockquote, p {
    margin: var(--space-2) 0 0;
    overflow-wrap: anywhere;
  }

  blockquote {
    border-inline-start: var(--border-thin) solid var(--border-subtle);
    padding-inline-start: var(--space-2);
    white-space: pre-wrap;
  }
</style>
