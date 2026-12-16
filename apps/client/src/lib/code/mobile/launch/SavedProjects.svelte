<script lang="ts">
  import { programName } from '$lib/agent-threads/thread';
  import type { Destination } from '../../nodes/workspace/phone';
  import type { PhoneLabel } from '../../nodes/workspace/records';
  import type { RecoveryScope } from '../remote/recovery';
  import CodeIcon from '../../icons/CodeIcon.svelte';

  let { nodes, projects, machines, scope, chooseNode, disabled, name = $bindable() }: {
    nodes: Destination[]; projects: Record<string, PhoneLabel[]>; machines: ReadonlyMap<string, string>;
    scope: RecoveryScope; chooseNode: (target: Destination) => void; disabled: boolean; name: string;
  } = $props();
  const saved = $derived(nodes.flatMap((node) => (projects[node.device] ?? [])
    .filter((item) => item.program === node.program)
    .map((item) => ({ node, item }))).sort((a, b) => a.item.name.localeCompare(b.item.name)));

  function pick(control: HTMLSelectElement) {
    const selected = saved[control.selectedIndex - 1];
    control.selectedIndex = 0;
    if (!selected || disabled) return;
    const { node, item } = selected;
    scope.saveDraft('source:' + node.device + ':' + node.program, item.source ?? 'local');
    name = item.name;
    chooseNode({ ...node });
  }
</script>

{#if saved.length}
  <label class="computer">
    <span aria-hidden="true">Projects</span>
    <CodeIcon name="chevron-down" />
    <select aria-label="Open saved project" {disabled} onchange={(event) => pick(event.currentTarget)}>
      <option value="">Choose a project</option>
      {#each saved as { node, item }, index (index)}
        <option value={index}>{item.name} · {node.name} · {programName(item.program)} · {item.source ? machines.get(item.source) ?? 'Computer · ' + item.source.slice(-6) : 'Local sign-in'}</option>
      {/each}
    </select>
  </label>
{/if}

<style>
  label { position: relative; display: flex; align-items: center; gap: var(--space-1); min-block-size: var(--target-min-touch); color: var(--text-secondary); }
  select { position: absolute; inset: 0; width: 100%; height: 100%; opacity: 0; cursor: pointer; }
  label:focus-within { outline: var(--border-thin) solid var(--focus-ring); }
  label:has(select:disabled) { opacity: var(--opacity-disabled); }
</style>
