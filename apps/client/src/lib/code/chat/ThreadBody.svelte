<script lang="ts">
  import { threadState } from '$lib/agent-threads/state';
  import type { ThreadsStore } from '$lib/agent-threads/store.svelte';
  import { storedTimeline, withSent } from '$lib/agent-threads/live/timeline';
  import EmptyState from '$lib/states/EmptyState.svelte';
  import ErrorState from '$lib/states/ErrorState.svelte';
  import LoadingState from '$lib/states/LoadingState.svelte';
  import { positionFor, type ReadingPosition } from '../timeline/history/anchor';
  import Timeline from '../timeline/Timeline.svelte';
  import type { ReplyChartSelection, ReplyImageSelection, ReplySelectionHost } from '../timeline/visual/selection';
  import LocalTimeline from './history/LocalTimeline.svelte';
  import type { LocalHandoff } from './handoff/local';
  import { decided } from './decide';
  import FormButton from '$lib/forms/FormButton.svelte';
  import ForkTurn from './history/ForkTurn.svelte';

  interface Props {
    store: ThreadsStore;
    now: Date;
    positions?: Map<string, ReadingPosition>;
    body?: HTMLElement | undefined;
    onReply?: ((selection: ReplyImageSelection | ReplyChartSelection) => boolean) | undefined;
    onSideStarted?: (thread: string) => void;
    onHandoff?: (selection: LocalHandoff) => void;
    onReviewTurn?: ((thread: string, completion: number) => void) | undefined;
    onForkStarted?: (child: string) => void;
  }

  let { store, now, positions = new Map<string, ReadingPosition>(), onSideStarted, onHandoff, onReviewTurn, onForkStarted, onReply, body = $bindable() }: Props = $props();
  const live = $derived(store.live);
  /** The first prompt of a thread this page just started, until the runner shows it. */
  const sent = $derived(store.sent !== null && store.sent.thread === store.chosen ? store.sent : null);

  const replySelection = $derived.by((): ReplySelectionHost | undefined => {
    const row = store.liveThread?.row;
    const receive = onReply;
    if (row === undefined || row.id !== store.chosen || row.state === 'stopped' || row.state === 'unknown' || live?.linked !== true || receive === undefined) return undefined;
    const add = (selection: ReplyImageSelection | ReplyChartSelection): boolean =>
      selection.source.thread === row.id && store.chosen === row.id && store.liveThread?.row.id === row.id && receive(selection);
    return { thread: row.id, onSelection: add, onChartSelection: add };
  });

  function decide(id: string, request: string, decision: string): void {
    const open = store.liveThread?.asks.find((each) => each.request === request);
    if (live === null || open === undefined) return;
    const { answer, interrupt } = decided(decision, open.ask);
    void live.call({ call: 'answer', thread: id, request, answer }).then((result) => (result.ok && interrupt ? live.call({ call: 'interrupt', thread: id }) : result));
  }
</script>

<!-- The open thread in T3 Code's timeline: as the runner drives it (which wins over an earlier failed read of a file), or
     as its session file holds it. -->
<div class="body" bind:this={body} aria-busy={store.loadingThread}>
  {#if store.liveThread !== null && live !== null}
    {@const thread = store.liveThread}
    {#key thread.row.id}
      <LocalTimeline {thread} {live} {sent} {replySelection} {onHandoff} position={positionFor(positions, thread.row.id)} onSideStarted={onSideStarted === undefined ? undefined : (parent, child) => {
        if (store.chosen === parent && store.liveThread?.row.id === parent) onSideStarted(child);
      }} onDecide={(request, decision) => decide(thread.row.id, request, decision)}>
        {#snippet afterTurn(turn)}
          {@const completion = turn.completionSeq}
          {#if completion !== undefined && thread.row.lineage == null && thread.row.workspace?.kind === 'worktree' && live.linked === true && onReviewTurn !== undefined}
            <div class="review-action"><FormButton size="sm" tone="ghost" onclick={() => onReviewTurn?.(thread.row.id, completion)}>Review this turn</FormButton></div>
          {/if}
          {#if completion !== undefined && turn.sourceTurn !== undefined && thread.row.writableForkCapable === true && live.linked === true && onForkStarted !== undefined}
            <ForkTurn {live} parent={thread.row.id} source={turn.sourceTurn} {completion} onStarted={(child) => {
              if (store.chosen === thread.row.id && store.liveThread?.row.id === thread.row.id) onForkStarted?.(child);
            }} />
          {/if}
        {/snippet}
      </LocalTimeline>
    {/key}
  {:else if store.threadProblem !== null}
    <ErrorState message={store.threadProblem} onRetry={() => (store.chosen === null ? undefined : void store.open(store.chosen))} />
  {:else if store.thread !== null && store.thread.id === store.chosen}
    {@const thread = store.thread}
    {#key thread.id}
      <Timeline position={positionFor(positions, thread.id)} entries={storedTimeline(thread)} dropped={thread.dropped} working={threadState(thread, now, store.seen) === 'working'} onDecide={() => undefined} />
    {/key}
  {:else if sent !== null}
    <!-- Started here, and the runner has not listed it yet: the prompt shows at once, with the program at work. -->
    <Timeline entries={withSent([], sent)} working onDecide={() => undefined} />
  {:else if store.chosen !== null}
    <LoadingState label="Loading the thread" rows={8} />
  {:else}
    <EmptyState title="No thread is open" line="Select a thread in the list, or press the Down key." />
  {/if}
</div>

<style>
  .review-action { padding-block-end: var(--code-timeline-row-gap); }

  .body {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-block-size: 0;
  }
</style>
