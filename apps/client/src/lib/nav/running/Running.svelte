<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    /** The rows (`RunningRow`): builds in progress, live sessions. */
    children: Snippet;
  }

  const { children }: Props = $props();
  const id = $props.id();
</script>

<!-- What is running now, at the foot of the bar above the hub status (UR-7 P2): compact rows on the bar's own ground,
     with no material of their own (MAT-009). Its owner renders it only when there is something to show. -->
<section class="running" aria-labelledby={id}>
  <p class="label" {id}>Running now</p>
  {@render children()}
</section>

<style>
  .running {
    display: flex;
    flex-direction: column;
    gap: var(--border-focus);
    padding-block-end: var(--space-2);
  }

  .label {
    margin: 0;
    padding: var(--space-1) var(--space-3);
    color: var(--text-secondary);
    font-size: var(--text-xs);
    font-weight: 500;
  }

  /* Icons only: the rows keep their icons and the heading is for a screen reader only (UI-015). */
  :global(:root[data-nav='icons']) .label {
    position: absolute;
    inline-size: var(--border-thin);
    block-size: var(--border-thin);
    overflow: hidden;
    clip-path: inset(50%);
  }
</style>
