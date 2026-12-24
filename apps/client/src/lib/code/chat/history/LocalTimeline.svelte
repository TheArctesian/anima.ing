<script lang="ts">
  import { visibleTimelines } from './visible';
  import { onDestroy, untrack, type Snippet } from 'svelte';
  import { LocalHistory } from '$lib/agent-threads/live/history/local.svelte';
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import { withSent, type LiveThread, type SentPrompt } from '$lib/agent-threads/live/timeline';
  import SideChatButton from '../../timeline/meta/SideChatButton.svelte';
  import type { ReadingPosition } from '../../timeline/history/anchor';
  import Timeline from '../../timeline/Timeline.svelte';
  import type { ReplySelectionHost } from '../../timeline/visual/selection';
  import { offersSideChat, SideChatLaunch } from '../side/launch.svelte';
  import EarlierTurns from '../../timeline/history/EarlierTurns.svelte';
  import RetainedSession from './RetainedSession.svelte';
  import { works, type Turn } from '../../timeline/turns';

  interface Props {
    thread: LiveThread;
    live: LiveThreads;
    sent: SentPrompt | null;
    position: ReadingPosition;
    onSideStarted?: ((parent: string, child: string) => void) | undefined;
    replySelection?: ReplySelectionHost | undefined;
    onDecide: (request: string, decision: string) => void;
    afterTurn?: Snippet<[Turn]>;
  }

  const { thread, live, sent, position, onSideStarted, replySelection, onDecide, afterTurn }: Props = $props();
  const history = new LocalHistory(untrack(() => thread.row.id), (action) => live.call(action));
  const sideChat = new SideChatLaunch((action) => live.call(action));
  onDestroy(() => {
    history.dispose();
    sideChat.dispose();
  });
  const current = $derived(withSent(thread.entries, sent));
  const entries = $derived(history.entries.length > 0 ? [...history.entries, ...current] : current);
  const recoveredDrops = $derived(history.entries.filter(({ seq }) =>
    seq !== undefined && seq >= (thread.firstSeq ?? Number.POSITIVE_INFINITY) && seq < (thread.entries[0]?.seq ?? 0)
  ).length);
  const notShown = $derived(Math.max(0, thread.dropped - recoveredDrops));
  const timelines = visibleTimelines();
  const owner = untrack(() => thread.row.id);
  timelines?.set(owner, () => ({ ...thread, entries, dropped: notShown }));
  onDestroy(() => { timelines?.delete(owner); });
  const mayHaveEarlier = $derived(thread.dropped > 0 || (thread.firstSeq ?? 0) > 1);
  /** The session file of the program, for what the runner no longer holds. */
  const retained = $derived.by(() => {
    const { program: provider, session } = thread.row;
    return (provider === 'codex' || provider === 'claude_code') && session !== null ? { provider, session } : null;
  });
  const canLoad = $derived(mayHaveEarlier && history.canLoad(thread));
</script>

<Timeline
  {entries}
  {position}
  streaming={thread.streaming}
  asks={thread.asks}
  approvalThread={thread.row}
  working={works(thread.row.state) || (sent !== null && thread.entries.length === 0)}
  waiting={thread.row.state === 'needs_you'}
  dropped={thread.dropped}
  notShown={canLoad ? 0 : notShown}
  {onDecide}
  {replySelection}
>
  {#snippet turnActions(turn)}
    {@const source = turn.sourceTurn}
    {#if source !== undefined && offersSideChat(thread.row) && onSideStarted !== undefined}
      <SideChatButton
        busy={sideChat.pending !== null}
        starting={sideChat.pending === source}
        problem={sideChat.problem?.source === source ? sideChat.problem.words : undefined}
        onclick={() => {
          const parent = thread.row;
          void sideChat.start(parent, source, (child) => onSideStarted?.(parent.id, child));
        }}
      />
    {/if}
    {@render afterTurn?.(turn)}
  {/snippet}
  {#snippet earlier(beforeAppend, pauseFollowing)}
    <EarlierTurns more={canLoad} loading={history.pending} problem={history.problem} load={() => void history.load(thread, beforeAppend)} />
    {#if history.limited || (history.exhausted && retained !== null)}
      <div class="history">
        {#if history.limited}<p>The earlier turns shown reached this conversation’s display limit.</p>{/if}
        {#if retained !== null}
          {#key `${retained.provider}:${retained.session}`}<RetainedSession {...retained} onOpen={pauseFollowing} />{/key}
        {/if}
      </div>
    {/if}
  {/snippet}
</Timeline>

<style>
  .history {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    max-inline-size: var(--code-lane);
    margin-inline: auto;
    padding-block-end: var(--space-2);
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
    text-align: center;
  }

  p {
    margin: 0;
  }
</style>
