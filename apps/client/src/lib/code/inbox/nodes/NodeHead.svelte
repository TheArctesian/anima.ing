<script lang="ts">
  import OsIcon from '$lib/devices/os/OsIcon.svelte';
  import { isDown, type ListedNode } from './tag';

  interface Props {
    node: ListedNode;
    /** The threads of the node in the list. */
    count: number;
  }

  const { node, count }: Props = $props();
  const down = $derived(isDown(node));
  const known = $derived(node.status !== null && node.status !== 'UNKNOWN');
</script>

<!-- The head of a node in the list grouped by node: its system mark, its name and its state; a node that is down stays (TH183). -->
<li class="head" class:down data-node={node.id}>
  <OsIcon os={node.os ?? 'OTHER'} distribution={node.distribution} size="sm" decorative />
  <span class="name">{node.name}{#if node.here}<span class="hidden"> (this computer)</span>{/if}</span>
  <span class="state" class:up={known && !down} class:down role="img" aria-label={down ? 'Down' : known ? 'Up' : 'State not known'}></span>
  <span class="count">{down ? 'Down' : count}</span>
</li>

<style>
  .head {
    display: flex;
    gap: var(--space-2);
    align-items: center;
    padding: var(--space-2) var(--space-2) var(--space-1);
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
    font-weight: var(--weight-medium);
    list-style: none;
  }

  .name {
    min-inline-size: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .state {
    flex: none;
    inline-size: var(--space-2);
    block-size: var(--space-2);
    border-radius: var(--radius-full);
    background: var(--status-unknown);
  }

  .state.up {
    background: var(--status-up);
  }

  .state.down {
    background: var(--status-down);
  }

  .count {
    margin-inline-start: auto;
    font-weight: var(--weight-regular);
    font-variant-numeric: tabular-nums;
  }

  .down .count {
    color: var(--status-down-text);
  }

  .hidden {
    position: absolute;
    inline-size: 1px;
    block-size: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
</style>
