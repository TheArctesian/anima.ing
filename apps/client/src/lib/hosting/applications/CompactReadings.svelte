<script lang="ts">
  import type { usageOf } from '../usage/observations';
  import Reading from './Reading.svelte';

  const { sample, open, label }: { sample: ReturnType<typeof usageOf>; open: boolean; label: string } = $props();
</script>

<!-- HSE-024: when the sidebar leaves too little room for metric columns, keep both values with their application. -->
<tr class="compact-readings" class:open aria-label="Resource use for {label}">
  <td colspan="6">
    <div>
      <span><span class="label">CPU</span> <Reading {sample} /></span>
      <span><span class="label">Memory</span> <Reading {sample} memory /></span>
    </div>
  </td>
</tr>

<style>
  tr { display: none; }
  @media (min-width: 768px) {
    @container (max-width: 44rem) {
      tr { display: table-row; }
    }
  }
  .open { background: var(--accent-tint); box-shadow: inset var(--border-focus) 0 var(--accent); }
  td {
    padding: var(--space-1) var(--space-2) var(--space-3);
    border-block-end: var(--border-thin) solid var(--border-subtle);
  }
  div { display: flex; flex-wrap: wrap; gap: var(--space-1) var(--space-5); }
  .label { color: var(--text-secondary); }
</style>
