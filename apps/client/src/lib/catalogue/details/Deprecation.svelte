<script lang="ts">
  import { resolve } from '$app/paths';
  import Icon from '$lib/icons/Icon.svelte';
  import type { CatalogueEntry } from '../api';

  /** HOST-065 (task H317): a deprecated entry is not installed again; it says why and names the entry that replaces it. */
  const { deprecated }: { deprecated: NonNullable<CatalogueEntry['deprecated']> } = $props();
</script>

<p class="reason" role="note">
  <Icon name="carbon:warning-alt" size="sm" />Deprecated: {deprecated.note}
  {#if deprecated.replacement !== null}<a href="{resolve('/hosting/catalogue')}?entry={encodeURIComponent(deprecated.replacement.id)}">Use {deprecated.replacement.name}</a>{/if}
</p>

<style>
  .reason {
    display: flex;
    align-items: baseline;
    flex-wrap: wrap;
    gap: var(--space-2);
    margin: var(--space-2) 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }
  a { color: var(--accent); }
</style>
