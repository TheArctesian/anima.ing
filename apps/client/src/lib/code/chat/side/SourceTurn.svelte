<script lang="ts">
  import type { RunLineage } from '$lib/agent-threads/live/details';
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import { turnsOf } from '../../timeline/turns';

  const { lineage, live }: { lineage: RunLineage; live: LiveThreads | null } = $props();
  let open = $state(false);
  const entries = $derived(open ? live?.threads.get(lineage.parent)?.entries : undefined);
  const excerpt = $derived.by(() => {
    if (entries === undefined) return null;
    const source = turnsOf(entries, { streaming: '', asks: [], working: false })
      .find((turn) => turn.sourceTurn === lineage.sourceTurn && turn.ended !== null && !turn.stopped);
    const prompt = source?.prompt?.text.trim().replace(/\s+/gu, ' ');
    if (prompt === undefined || prompt === '') return null;
    const preview = /^.{0,240}/su.exec(prompt)?.[0] ?? '';
    return preview.length < prompt.length ? `${preview}…` : preview;
  });
</script>

<details bind:open>
  <summary>Source turn</summary>
  {#if open}
    {#if excerpt === null}
      <p>The source prompt isn’t in the loaded history.</p>
    {:else}
      <blockquote aria-label="Source prompt">{excerpt}</blockquote>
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
