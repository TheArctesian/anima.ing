<script lang="ts">
  import { useHub } from '$lib/hub/context';
  import { programName } from '$lib/agent-threads/thread';
  import { readInboxNodes, type InboxNode } from '../../nodes/api';
  import type { StartTarget } from '../api';

  const { targets, expanded }: { expanded: boolean; targets: readonly StartTarget[] } = $props();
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
      nodes = result.value.filter((node) => node.os === 'MACOS' || node.os === 'LINUX'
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
        {#if offers.length}
          <p>{[...new Set(offers.map((target) => programName(target.program)))].join(' · ')}</p>
        {/if}
      </div>
    {:else}
      <p>No Mac or Linux computers found.</p>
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
