<script lang="ts">
  import PhoneTools from './PhoneTools.svelte';
  import { useHub } from '$lib/hub/context';
  import { programName } from '$lib/agent-threads/thread';
  import { readInboxNodes, type InboxNode } from '../../nodes/api';
  import type { StartTarget } from '../api';

  const { targets, expanded, refresh }: { refresh: () => Promise<void>; expanded: boolean; targets: readonly StartTarget[] } = $props();
  const hub = useHub();
  let nodes = $state.raw<readonly InboxNode[]>([]);
  let problem = $state('');
  let loaded = $state(false);

  $effect(() => {
    let active = true;
    void readInboxNodes(hub).then((result) => {
      if (!active) return;
      loaded = true;
      if (!result.ok) {
        problem = 'Could not read computer status.';
        return;
      }
      nodes = result.value.filter((node) => ['MACOS', 'LINUX', 'WINDOWS'].includes(node.os ?? '')
        || targets.some((target) => target.device === node.id));
    });
    return () => { active = false; };
  });
</script>

<details open={expanded}>
  <summary>{expanded ? 'On this hub' : 'Computers'}</summary>
  {#if !loaded}
    <p role="status">Checking computers…</p>
  {:else if problem}
    <p role="status">{problem}</p>
  {:else}
    {#each nodes as node (node.id)}
      {@const offers = targets.filter((target) => target.device === node.id)}
      {@const projects = new Set(offers.map((target) => target.folder)).size}
      <div>
        <strong>{node.name}</strong>
        <p>{node.status === 'DOWN' ? 'Device checks down · ' : ''}{projects === 0 ? 'No projects offered' : `${String(projects)} shared ${projects === 1 ? 'folder' : 'folders'}`}</p>
        {#if node.status === 'UP' && !['codex', 'claude_code'].every((program) => offers.some((offer) => offer.program === program))}
          <PhoneTools device={node.id} name={node.name} {refresh} />
        {/if}
        {#if offers.length}
          <p>{[...new Set(offers.map((target) => programName(target.program)))].join(' · ')}</p>
        {/if}
      </div>
    {:else}
      <p>No computers found.</p>
    {/each}
  {/if}
</details>

<style>
  summary { display: flex; align-items: center; min-block-size: var(--target-min-touch); cursor: pointer; }
  summary::after { content: '+'; margin-inline-start: auto; }
  details[open] summary::after { content: '−'; }
  div { padding-block: var(--space-2); border-block-start: var(--border-thin) solid var(--border-subtle); }
  p { color: var(--text-secondary); }
</style>
