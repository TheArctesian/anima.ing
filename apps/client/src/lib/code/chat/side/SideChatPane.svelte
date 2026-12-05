<script lang="ts">
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import type { LiveThread } from '$lib/agent-threads/live/timeline';
  import { shownTitle } from '$lib/agent-threads/thread';
  import IconButton from '../../kit/IconButton.svelte';
  import { positionFor, type ReadingPosition } from '../../timeline/history/anchor';
  import ChatFoot from '../ChatFoot.svelte';
  import { decided } from '../decide';
  import LocalTimeline from '../history/LocalTimeline.svelte';

  interface Props {
    live: LiveThreads;
    parentId: string;
    childId: string;
    positions?: Map<string, ReadingPosition>;
    onClose: () => void;
  }

  const { live, parentId, childId, positions = new Map<string, ReadingPosition>(), onClose }: Props = $props();

  function childOf(link: LiveThreads, parent: string, id: string): LiveThread | undefined {
    if (parent === id || link.threads.get(parent)?.row.id !== parent) return undefined;
    const thread = link.threads.get(id);
    return thread?.row.id === id && thread.row.lineage?.parent === parent ? thread : undefined;
  }

  const child = $derived(childOf(live, parentId, childId));
  const title = $derived(child === undefined ? 'Side Chat' : shownTitle(child.row));
  const waiting = $derived(live.threads.get(parentId)?.row.id === parentId && !live.threads.has(childId) && live.linked !== false);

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

<section class="pane" aria-label="Side Chat pane">
  <header>
    <h2 title={title}>{title}</h2>
    <IconButton label="Close Side Chat pane" icon="x" onclick={onClose} />
  </header>
  {#if child !== undefined}
    {#key child.row.id}
      <div class="transcript">
        <LocalTimeline thread={child} {live} sent={null} position={positionFor(positions, child.row.id)} onDecide={decide} />
      </div>
      <div class="foot"><ChatFoot thread={child} {live} id={child.row.id} /></div>
    {/key}
  {:else}
    <p role="status">{waiting ? 'Waiting for Side Chat…' : 'This Side Chat is unavailable.'}</p>
  {/if}
</section>

<style>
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
