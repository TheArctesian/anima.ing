<script lang="ts">
  import type { CallResult, LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import LimitDialog from '$lib/agent-threads/view/LimitDialog.svelte';

  /** The questions about the limit of running threads; `onStarted` gets the thread that a raised limit started. */
  const { live, onStarted }: { live: LiveThreads; onStarted: (id: string) => void } = $props();

  async function raise(): Promise<CallResult> {
    const result = await live.raiseLimit();
    if (result.ok && result.outcome.outcome === 'started') onStarted(result.outcome.thread);
    return result;
  }
</script>

<LimitDialog open={live.overLimit !== null} onRaise={raise} onKeep={() => live.keepLimit()} />
{#if live.treeAtLimit !== null}
  {@const tree = live.treeAtLimit}
  <!-- A tree that an agent took to its limit waits for this answer alone (THR-114). -->
  <LimitDialog open words={tree.words} onRaise={() => live.answerTreeLimit(tree.thread, true)} onKeep={() => void live.answerTreeLimit(tree.thread, false)} />
{/if}
