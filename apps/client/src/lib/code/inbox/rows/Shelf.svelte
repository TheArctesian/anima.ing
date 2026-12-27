<script lang="ts">
  import Odometer from '$lib/motion/odometer/Odometer.svelte';
  import CodeIcon from '../../icons/CodeIcon.svelte';

  interface Props {
    title: string;
    count: number;
    open: boolean;
    /** The first shelf: margin-top auto, so the shelves sit at the foot of a short list (02 section 5.4). */
    first: boolean;
    /** How many shelf heads come after it: it stays that many heads above the foot of the list. */
    below: number;
    /** The ID of the list it opens. */
    controls: string;
    onToggle: () => void;
  }

  const { title, count, open, first, below, controls, onToggle }: Props = $props();
</script>

<!-- A shelf header (02 section 5.6): 32 px, label, count, chevron turned -90° while folded. It stays in sight at the foot of a list that scrolls (TH180). -->
<li class="shelf" class:first style:--below={below}>
  <button type="button" aria-expanded={open} aria-controls={controls} onclick={onToggle}>
    <span>{title}</span>
    <span class="count"><Odometer value={count} /></span>
    <span class="chevron" class:folded={!open}><CodeIcon name="chevron-down" /></span>
  </button>
</li>

<style>
  .shelf {
    position: sticky;
    inset-block-end: calc(var(--below) * (var(--code-shelf) + var(--border-thin)));
    /* Over the rows and their actions, which pass under it. */
    z-index: var(--layer-sticky);
    flex: none;
    block-size: var(--code-shelf);
    margin: 0 calc(var(--space-2) * -1);
    padding-inline: calc(var(--space-2) + var(--border-focus));
    background: var(--surface-base);
    list-style: none;
  }

  .first {
    margin-block-start: auto;
    border-block-start: var(--border-thin) solid transparent;
  }

  /* The line shows only while rows pass under the heads (`edgeFade` marks the list). */
  :global([data-more-below]) .first {
    border-block-start-color: var(--border-subtle);
  }

  button {
    display: flex;
    gap: var(--space-2);
    align-items: center;
    inline-size: 100%;
    block-size: 100%;
    padding: 0 var(--space-2);
    border: 0;
    border-radius: var(--radius-md);
    background: none;
    color: var(--code-quiet-text);
    font: inherit;
    font-size: var(--code-text-meta);
    font-weight: var(--weight-medium);
    cursor: pointer;
  }

  button:focus-visible {
    outline: none;
    box-shadow: inset 0 0 0 var(--border-focus) var(--focus-ring);
  }

  .count {
    margin-inline-start: auto;
    font-weight: var(--weight-regular);
    font-variant-numeric: tabular-nums;
  }

  .chevron {
    display: inline-flex;
    /* A spring token: zero under reduced motion, from the media query or the Settings switch (09 finding 27). */
    transition: transform var(--spring-snappy);
  }

  .chevron :global(.code-icon) {
    inline-size: var(--text-xs);
    block-size: var(--text-xs);
  }

  .folded {
    transform: rotate(-90deg);
  }
</style>
