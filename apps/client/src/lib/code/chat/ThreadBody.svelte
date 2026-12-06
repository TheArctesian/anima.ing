<script lang="ts">
  import { shownTitle } from '$lib/agent-threads/thread';
  import type { DraftContext } from '../composer/context/context';
  import QuoteReply from './side/QuoteReply.svelte';
  import { completedReply, MAX_QUOTE_TITLE_CHARS } from './side/reply-context';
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
  import { decided } from './decide';

  interface Props {
    store: ThreadsStore;
    now: Date;
    positions?: Map<string, ReadingPosition>;
    body?: HTMLElement | undefined;
    onReply?: ((selection: ReplyImageSelection | ReplyChartSelection) => boolean) | undefined;
    quoteSide?: boolean;
    onQuote?: (quote: DraftContext, destination: 'main' | 'side') => boolean;
    onSideStarted?: (thread: string) => void;
  }

  let { store, now, positions = new Map<string, ReadingPosition>(), onSideStarted, onReply, quoteSide = false, onQuote, body = $bindable() }: Props = $props();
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
      <LocalTimeline {thread} {live} {sent} {replySelection} position={positionFor(positions, thread.row.id)} onSideStarted={onSideStarted === undefined ? undefined : (parent, child) => {
        if (store.chosen === parent && store.liveThread?.row.id === parent) onSideStarted(child);
      }} onDecide={(request, decision) => decide(thread.row.id, request, decision)}>
        {#snippet afterTurn(turn)}
          {@const quote = completedReply(turn)}
          {@const title = shownTitle(thread.row)}
          {#if quote !== null && onQuote !== undefined && live?.linked === true &&
            thread.row.state !== 'stopped' && thread.row.state !== 'unknown' && title.length <= MAX_QUOTE_TITLE_CHARS}
            <QuoteReply quote={{ kind: 'quoted-turn', sourceThread: thread.row.id, sourceTitle: title, replyId: quote.source, text: quote.text }}
              side={quoteSide} onAdd={onQuote} />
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
  .body {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-block-size: 0;
  }
</style>
