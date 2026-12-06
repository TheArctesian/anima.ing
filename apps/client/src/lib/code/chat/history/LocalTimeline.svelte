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
  import { handoffOf, type LocalHandoff } from '../handoff/local';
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
    onHandoff?: (selection: LocalHandoff) => void;
  }

  const { thread, live, sent, position, onSideStarted, replySelection, onDecide, afterTurn, onHandoff }: Props = $props();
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
  dropped={thread.dropped}
  {notShown}
  {onDecide}
  {replySelection}
>
  {#snippet turnActions(turn)}
    {@const source = turn.sourceTurn}
    {@const handoff = onHandoff === undefined ? undefined : handoffOf(thread.row, turn)}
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
    {#if handoff !== undefined && live.linked === true}
      <button type="button" onclick={() => onHandoff?.(handoff)}>Prepare provider handoff</button>
    {/if}
    {@render afterTurn?.(turn)}
  {/snippet}
  {#snippet earlier(beforeAppend, pauseFollowing)}
    {#if canLoad || history.exhausted || history.limited}
      <div class="history">
        <button type="button" aria-disabled={!canLoad || history.pending} onclick={() => { if (canLoad) void history.load(thread, beforeAppend); }}>
          {history.pending ? 'Loading earlier turns…' : 'Load earlier turns'}
        </button>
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
    max-inline-size: var(--code-lane);
    margin-inline: auto;
    padding-block-end: var(--space-4);
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
  }

  button {
    min-block-size: var(--control-sm);
    padding-inline: var(--space-2);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    background: var(--surface-raised);
    color: var(--text);
    font: inherit;
  }

  button:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
  }

  button[aria-disabled='true'] {
    color: var(--code-quiet-text);
  }

  p {
    margin: var(--space-1) 0 0;
  }
</style>
