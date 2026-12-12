<script lang="ts">
  import type { ApplicationRow } from './list';

  const { row, selectedMachine }: { row: ApplicationRow; selectedMachine: boolean } = $props();
</script>

<!-- HOST-030: where the project was started from, as Docker says. -->
<span class="line">
  {#if !selectedMachine}<span class="path">Selection ID <code>{row.selectionId}</code></span>
  {:else if row.managedApplicationId !== null}<span class="path">Application ID <code>{row.managedApplicationId}</code></span>{/if}
  {#if row.folder !== null || row.files.length > 0}
    <span>Started by Compose</span>
    {#if row.folder !== null}<span class="path">in <code>{row.folder}</code></span>{/if}
    {#if row.files.length > 0}<span class="path">from <code>{row.files.join(', ')}</code></span>{/if}
  {/if}
</span>

<style>
  .line {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1) var(--space-2);
    color: var(--text-secondary);
  }

  code {
    color: var(--text);
    font-family: var(--font-mono);
    overflow-wrap: anywhere;
  }
</style>
