<script lang="ts">
  import ThreadConversation from '../../mobile/ThreadConversation.svelte';
  import { nodesRead } from './context';
  import type { NodesState } from './remote.svelte';

  interface Props {
    /** The hub's ID of the thread of another node that is open. */
    id: string;
    nodes: NodesState;
  }

  const { id, nodes }: Props = $props();
  const read = nodesRead();
  const machines = $derived(new Map(nodes.nodes.map((node) => [node.id, node.name])));
  const where = $derived(machines.get(nodes.summaries.find((summary) => summary.id === id)?.deviceId ?? '') ?? 'another computer');
</script>

<!-- A thread of another node, as the phone reads it: its transcript, with no composer until a handoff exists (TH183). -->
{#if read !== undefined}
  <div class="remote">
    <p class="why" role="note">This thread runs on {where}. Write to it there; it opens for work here after a handoff.</p>
    {#key id}<ThreadConversation api={read.api} {id} {machines} connection={read.connection()} embedded />{/key}
  </div>
{/if}

<style>
  .remote {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-block-size: 0;
    overflow-y: auto;
    padding-inline: var(--space-6);
  }

  .why {
    margin: 0;
    margin-inline: calc(-1 * var(--space-6));
    padding: var(--space-2) var(--space-6);
    border-block-end: var(--border-thin) solid var(--border-subtle);
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
  }
</style>
