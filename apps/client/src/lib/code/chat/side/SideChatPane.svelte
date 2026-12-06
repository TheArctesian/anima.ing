<script lang="ts">
  import type { PreviewCapture } from '../../composer/context/preview-evidence';
  import { onDestroy, tick } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import type { LiveThread } from '$lib/agent-threads/live/timeline';
  import { shownTitle } from '$lib/agent-threads/thread';
  import IconButton from '../../kit/IconButton.svelte';
  import type { AddDraftContext, DraftContext } from '../../composer/context/context';
  import type { ContextSources } from '../../composer/context/sources';
  import { positionFor, type ReadingPosition } from '../../timeline/history/anchor';
  import type { ReplySelectionHost } from '../../timeline/visual/selection';
  import ChatFoot from '../ChatFoot.svelte';
  import { decided } from '../decide';
  import LocalTimeline from '../history/LocalTimeline.svelte';
  import ReplyToParent from './ReplyToParent.svelte';
  import type { VisualDraftSelection } from './visual-destination';
  import { completedReply, MAX_QUOTE_TITLE_CHARS, residentReplies, sameReply, type CompletedReply } from './reply-context';

  interface Props {
    live: LiveThreads;
    parentId: string;
    childId: string;
    positions?: Map<string, ReadingPosition>;
    onClose: () => void;
    sources?: ContextSources | undefined;
    useForParentSelections?: boolean;
    onParentContext?: AddDraftContext;
    onParentVisual?: (parent: string, selection: VisualDraftSelection) => boolean;
  }

  let { live, parentId, childId, positions = new Map<string, ReadingPosition>(), onClose, onParentContext, onParentVisual, sources, useForParentSelections = $bindable(false) }: Props = $props();

  function childOf(link: LiveThreads, parent: string, id: string): LiveThread | undefined {
    if (parent === id || link.threads.get(parent)?.row.id !== parent) return undefined;
    const thread = link.threads.get(id);
    return thread?.row.id === id && thread.row.lineage?.parent === parent ? thread : undefined;
  }

  const child = $derived(childOf(live, parentId, childId));
  let foot = $state<ChatFoot>();

  export function addParentReply(selection: VisualDraftSelection): boolean {
    return useForParentSelections && selection.source.thread === parentId && childOf(live, parentId, childId) !== undefined
      && foot?.addReply(selection, parentId) === true;
  }

  export function addPreviewCapture(target: string, capture: PreviewCapture, note: string): boolean {
    return target === childId && childOf(live, parentId, childId) !== undefined &&
      foot?.addPreviewCapture(target, parentId, capture, note) === true;
  }

  export function addWorkspaceContext(source: DraftContext): boolean {
    return source.sourceThread === parentId && live.linked === true && childOf(live, parentId, childId) !== undefined
      && foot?.addContext(childId, source) === true;
  }

  export function addDeviceScreenshot(target: string, file: File): string | null {
    if (!useForParentSelections || target !== childId || childOf(live, parentId, childId) === undefined || foot === undefined) {
      return 'The Side Chat draft is unavailable.';
    }
    return foot.addDeviceScreenshot(target, file);
  }

  const title = $derived(child === undefined ? 'Side Chat' : shownTitle(child.row));
  const waiting = $derived(live.threads.get(parentId)?.row.id === parentId && !live.threads.has(childId) && live.linked !== false);

  interface PendingReply {
    link: LiveThreads;
    parent: string;
    child: string;
    title: string;
    quote: CompletedReply;
  }

  let pending = $state.raw<PendingReply>();
  let problem = $state<string | null>(null);
  let opener: HTMLButtonElement | undefined;
  let pane = $state<HTMLElement>();
  const entries = $derived(onParentContext === undefined && onParentVisual === undefined ? undefined : child?.entries);
  const replies = $derived(entries === undefined ? undefined : residentReplies(entries));
  const current = $derived(pending !== undefined && isCurrent(pending));
  let closed = false;
  onDestroy(() => { closed = true; });

  const replySelection = $derived.by((): ReplySelectionHost | undefined => {
    const [link, parent, owner, available, receive] = [live, parentId, childId, replies, onParentVisual] as const;
    if (link.linked !== true || available === undefined || receive === undefined) return undefined;
    const add = (selection: VisualDraftSelection): boolean => {
      if (closed || link !== live || link.linked !== true || parent !== parentId || owner !== childId || selection.source.thread !== owner) return false;
      const expected = available.get(selection.source.reply);
      return expected !== undefined && sameReply(expected, replies?.get(expected.key)) && receive(parent, selection);
    };
    return { thread: owner, parentDraft: true, canSelect: (reply) => available.has(reply), onSelection: add, onChartSelection: add };
  });

  $effect(() => {
    if (pending !== undefined && (pending.link !== live || pending.parent !== parentId || pending.child !== childId || child === undefined)) {
      pending = undefined;
      opener = undefined;
    }
  });

  function isCurrent(item: PendingReply): boolean {
    return onParentContext !== undefined && item.link === live && item.parent === parentId && item.child === childId
      && childOf(live, parentId, childId) !== undefined && sameReply(item.quote, replies?.get(item.quote.key));
  }

  function preview(quote: CompletedReply, button: HTMLButtonElement): void {
    const item: PendingReply = { link: live, parent: parentId, child: childId, title, quote };
    if (title.length > MAX_QUOTE_TITLE_CHARS || !isCurrent(item)) return;
    pending = item;
    problem = null;
    opener = button;
  }

  function cancelPreview(): void {
    pending = undefined;
    const button = opener;
    opener = undefined;
    void tick().then(() => {
      const target = button?.isConnected ? button : pane?.querySelector<HTMLButtonElement>('header button');
      target?.focus();
    });
  }

  function confirm(): void {
    const item = pending;
    if (item === undefined || !isCurrent(item)) return;
    if (onParentContext?.(item.parent, {
      kind: 'quoted-turn', sourceThread: item.child, sourceTitle: item.title, replyId: item.quote.source, text: item.quote.text,
    }) === true) {
      cancelPreview();
    } else {
      problem = 'The parent draft could not accept this reply.';
    }
  }

  function decide(request: string, decision: string): void {
    const [link, parent, id] = [live, parentId, childId] as const;
    const open = childOf(link, parent, id)?.asks.find((each) => each.request === request);
    if (open === undefined || open.ask.kind === 'question') return;
    const { answer, interrupt } = decided(decision, open.ask);
    void link.call({ call: 'answer', thread: id, request, answer }).then((result) => {
      if (result.ok && interrupt && childOf(link, parent, id) !== undefined) {
        void link.call({ call: 'interrupt', thread: id });
      }
    });
  }
</script>

<section class="pane" aria-label="Side Chat pane" bind:this={pane}>
  <header>
    <h2 title={title}>{title}</h2>
    {#if child !== undefined && live.linked === true}
      <label class="destination"><input type="checkbox" bind:checked={useForParentSelections} />Use this draft for parent selections</label>
    {/if}
    <IconButton label="Close Side Chat pane" icon="x" onclick={onClose} />
  </header>
  {#if child !== undefined}
    {#key child.row.id}
      <div class="transcript">
        <div class="messages" hidden={pending !== undefined}>
          <LocalTimeline thread={child} {live} {replySelection} sent={null} position={positionFor(positions, child.row.id)} onDecide={decide}>
            {#snippet afterTurn(turn)}
              {@const quote = completedReply(turn)}
              {#if onParentContext !== undefined && quote !== null && title.length <= MAX_QUOTE_TITLE_CHARS && sameReply(quote, replies?.get(quote.key))}
                <div class="reply-action">
                  <FormButton size="sm" tone="ghost" onclick={(event) => preview(quote, event.currentTarget)}>Add reply to parent draft</FormButton>
                </div>
              {/if}
            {/snippet}
          </LocalTimeline>
        </div>
        {#if pending !== undefined}
          {#key pending}<ReplyToParent title={pending.title} text={pending.quote.text} {current} {problem} onCancel={cancelPreview} onConfirm={confirm} />{/key}
        {/if}
      </div>
      <div class="foot"><ChatFoot bind:this={foot} thread={child} {live} id={child.row.id} {sources} /></div>
    {/key}
  {:else}
    <p role="status">{waiting ? 'Waiting for Side Chat…' : 'This Side Chat is unavailable.'}</p>
  {/if}
</section>

<style>
  .destination {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
  }

  .destination input { margin: 0; }

  .pane {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-inline-size: 0;
    min-block-size: 0;
    block-size: 100%;
    overflow: hidden;
  }

  .transcript {
    flex: 1;
    min-block-size: 0;
    overflow: hidden;
  }

  .reply-action {
    padding-block-end: var(--code-timeline-row-gap);
  }

  .messages {
    block-size: 100%;
  }

  .foot {
    flex: none;
    max-block-size: 78%;
    overflow: auto;
  }

  header {
    display: flex;
    flex: none;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3);
    border-block-end: var(--border-thin) solid var(--border-subtle);
  }

  h2 {
    margin: 0;
    overflow: hidden;
    font-size: var(--code-text-body);
    font-weight: var(--weight-medium);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  p {
    margin: var(--space-4);
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
  }
</style>
