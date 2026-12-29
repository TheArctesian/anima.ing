<script lang="ts">
  import { fade } from '$lib/motion/roles/transitions';
  import { press } from '$lib/motion/roles/press';
  import { fitsCapacity, type Action, type Capacity } from '../records';
  import { fittingMemory, MEMORY_CHOICES, memoryShortage, memoryWords } from './memory';

  const { capacity, generation, disabled, onstart }: {
    capacity: Capacity | null;
    /** The generation the workspace starts as. */
    generation: number;
    disabled: boolean;
    onstart: (action: Action) => void;
  } = $props();
  /** The person's own choice; until then the usual limit, or less on a node that has less. */
  let chosen = $state<number | null>(null);
  let cpu = $state(0.5);
  const memory = $derived(chosen ?? fittingMemory(capacity));
  const launch = $derived({ kind: 'start' as const, generation, memory_bytes: memory, cpu_millis: cpu * 1000, tasks: 256 });
  const fits = $derived(fitsCapacity(capacity, launch));
</script>

<form transition:fade class="workspace-fields" onsubmit={(event) => { event.preventDefault(); onstart(launch); }}>
  <label>Memory limit<select bind:value={() => memory, (bytes) => { chosen = bytes; }}>{#each MEMORY_CHOICES as bytes (bytes)}<option value={bytes}>{memoryWords(bytes)}</option>{/each}</select></label>
  <label>CPU limit<select bind:value={cpu}><option value={0.5}>0.5 core</option><option value={1}>1 core</option><option value={2}>2 cores</option><option value={4}>4 cores</option></select></label>
  {#if !fits}<p class="node-muted">{memoryShortage(capacity, memory) ?? 'The node has insufficient capacity at these limits. Try lower limits or another node.'}</p>{/if}
  <button {@attach press()} class="node-secondary" type="submit" disabled={disabled || !fits}>Start workspace</button>
</form>
