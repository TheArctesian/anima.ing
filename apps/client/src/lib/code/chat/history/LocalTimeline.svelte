<script lang="ts">
  import { onDestroy, untrack, type Snippet } from 'svelte';
  import { LocalHistory } from '$lib/agent-threads/live/history/local.svelte';
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import { withSent, type LiveThread, type SentPrompt } from '$lib/agent-threads/live/timeline';
  import SideChatButton from '../../timeline/meta/SideChatButton.svelte';
  import type { ReadingPosition } from '../../timeline/history/anchor';
  import Timeline from '../../timeline/Timeline.svelte';
  import type { ReplySelectionHost } from '../../timeline/visual/selection';
  import { offersSideChat, SideChatLaunch } from '../side/launch.svelte';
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
  const mayHaveEarlier = $derived(thread.dropped > 0 || (thread.firstSeq ?? 0) > 1);
  const provider = $derived(thread.row.program);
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
  {notShown}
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
    {#if canLoad || history.exhausted || history.limited}
      <div class="history">
        {#if canLoad || history.pending}
          <!-- As T3 Code: the words between two hairlines across the lane, quiet until hovered; no box. -->
          <button type="button" class="load" aria-disabled={history.pending} onclick={() => { if (!history.pending) void history.load(thread, beforeAppend); }}>
            <span class="rule" aria-hidden="true"></span>
            <span>{history.pending ? 'Loading earlier turns…' : 'Load earlier turns'}</span>
            <span class="rule" aria-hidden="true"></span>
          </button>
        {/if}
        {#if history.problem !== null}
          <p role="status">{history.problem}</p>
        {:else if history.limited}
          <p>The earlier turns shown reached this conversation’s display limit.</p>
        {:else if history.exhausted}
          <p>No more earlier turns are available from the local runner.</p>
        {/if}
        {#if (history.exhausted || history.limited) && (provider === 'codex' || provider === 'claude_code') && thread.row.session !== null}
          {#key `${provider}:${thread.row.session}`}<RetainedSession {provider} session={thread.row.session} onOpen={pauseFollowing} />{/key}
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

  .load {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    inline-size: 100%;
    padding-block: var(--space-1);
    border: none;
    border-radius: var(--radius-md);
    background: none;
    color: var(--code-quiet-text);
    font: inherit;
    cursor: pointer;
    transition: color var(--duration-fast) var(--ease-enter);
  }

  .load:hover {
    color: var(--text);
  }

  .load:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
  }

  .load[aria-disabled='true'] {
    color: var(--code-quiet-text);
    cursor: default;
  }

  .rule {
    flex: 1;
    block-size: var(--border-thin);
    background: var(--code-line);
  }

  p {
    margin: 0;
  }
</style>
