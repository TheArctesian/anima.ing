<script lang="ts">
  import CodeIcon from '../../icons/CodeIcon.svelte';

  const { title, expanded, onclick }: { title: string; expanded: boolean; onclick?: (() => void) | undefined } = $props();
</script>

<button type="button" class="lineage-toggle" aria-expanded={expanded} aria-label="{expanded ? 'Collapse' : 'Expand'} child threads of {title}" {onclick}>
  <CodeIcon name={expanded ? 'chevron-down' : 'chevron-right'} />
</button>

<style>
  .lineage-toggle {
    position: absolute;
    inset-block-start: 50%;
    inset-inline-start: calc((var(--lineage-indent) - 1) * var(--space-6));
    display: grid;
    place-items: center;
    inline-size: var(--space-6);
    block-size: var(--space-6);
    padding: 0;
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--code-quiet-text);
    cursor: pointer;
    transform: translateY(-50%);
  }

  .lineage-toggle:hover {
    background: var(--surface-hover);
    color: var(--text);
  }

  .lineage-toggle:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
  }
</style>
