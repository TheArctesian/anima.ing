<script lang="ts">
  import CodeIcon from '../../icons/CodeIcon.svelte';
  import Tooltip from '../../kit/Tooltip.svelte';

  const { onclick }: { onclick: () => void } = $props();
</script>

<span class="pin"><Tooltip text="Unpin thread"><button type="button" aria-label="Unpin thread" {onclick}><CodeIcon name="pin" /><CodeIcon name="pin-off" /></button></Tooltip></span>

<style>
  /* The 12 px pin is a button over its room in line one: Pin at rest, Pin off on hover or focus (T3 Code). */
  .pin {
    position: absolute;
    inset-block-start: calc(var(--border-focus) + var(--code-card-pad-block));
    inset-inline-start: calc(var(--lineage-indent) * var(--space-6) + var(--code-row-pad-inline) + var(--icon-sm) + var(--space-1) * 1.5);
    display: flex;
    align-items: center;
    block-size: var(--space-5);
  }

  .pin button {
    display: inline-flex;
    padding: 0;
    border: 0;
    border-radius: var(--radius-sm);
    background: none;
    color: var(--code-quiet-text);
    cursor: pointer;
  }

  .pin button:hover,
  .pin button:focus-visible {
    color: var(--text);
  }

  .pin button:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
  }

  .pin button > :global(.code-icon:last-child),
  .pin button:hover > :global(.code-icon:first-child),
  .pin button:focus-visible > :global(.code-icon:first-child) {
    display: none;
  }

  .pin button:hover > :global(.code-icon:last-child),
  .pin button:focus-visible > :global(.code-icon:last-child) {
    display: inline-flex;
  }

  .pin :global(.code-icon) {
    inline-size: var(--text-xs);
    block-size: var(--text-xs);
  }
</style>
