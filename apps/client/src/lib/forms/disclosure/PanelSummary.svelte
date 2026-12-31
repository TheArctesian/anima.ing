<script lang="ts">
  import Icon from '$lib/icons/Icon.svelte';

  const { label }: { label: string } = $props();
</script>

<summary>{label}<Icon name="carbon:chevron-down" size="sm" /></summary>

<style>
  summary {
    display: flex;
    align-items: center;
    justify-content: space-between;
    box-sizing: border-box;
    gap: var(--space-2);
    padding-block: var(--space-2);
    list-style: none;
    overflow-wrap: anywhere;
    font-weight: var(--weight-medium);
    cursor: pointer;
    border-radius: var(--radius-md);
  }

  summary::-webkit-details-marker { display: none; }
  summary :global(.icon) { color: var(--text-secondary); }
  :global(details[open]) > summary :global(.icon) { transform: rotate(180deg); }

  summary:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-thin);
  }

  @media (max-width: 767.98px) {
    summary { min-block-size: var(--target-min-touch); }
  }
</style>
