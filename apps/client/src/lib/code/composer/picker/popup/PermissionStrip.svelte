<script lang="ts">
  import type { PermissionMode } from '../catalogue';
  import PermissionsChip from './PermissionsChip.svelte';

  const { modes, value, onChange }: {
    modes: readonly PermissionMode[];
    value: string;
    onChange: (mode: string) => void;
  } = $props();
</script>

<div class="context-strip" data-slot="composer-context-strip">
  <PermissionsChip {modes} {value} {onChange} />
</div>

<style>
  .context-strip {
    display: flex;
    gap: var(--space-1);
    align-items: center;
    inline-size: 100%;
    padding: var(--space-2) var(--space-2) 0;
    font-size: var(--code-text-meta);
  }
</style>
