<script lang="ts">
  import type { Machine } from './machines';

  const { machines }: { machines: readonly Machine[] } = $props();
  const able = $derived(machines.filter(({ hosts }) => hosts !== false));
  const others = $derived(machines.filter(({ hosts }) => hosts === false));
</script>

{#snippet options(list: readonly Machine[])}
  {#each list as machine (machine.id)}<option value={machine.id}>{machine.name}</option>{/each}
{/snippet}

{#if others.length === 0}
  {@render options(able)}
{:else}
  {#if able.length > 0}<optgroup label="For managed workspaces">{@render options(able)}</optgroup>{/if}
  <optgroup label="Other computers (no managed workspaces)">{@render options(others)}</optgroup>
{/if}
