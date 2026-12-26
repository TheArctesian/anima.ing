<script lang="ts">
  import { press } from '$lib/motion/roles/press';
  import { popover } from '$lib/motion/roles/transitions';
  import CodeIcon from '../../../icons/CodeIcon.svelte';

  const { shown, onclick }: { shown: boolean; onclick: () => void } = $props();
</script>

<!-- The way back to the newest message, above the composer, when the reader scrolled up. Svelte makes it inert while it leaves.
     The roles animate `scale` only, so `translate` keeps it centred. -->
{#if shown}
  <button type="button" class="end" {onclick} transition:popover {@attach press()}><CodeIcon name="arrow-down" />Scroll to end</button>
{/if}

<style>
  .end {
    display: inline-flex;
    position: absolute;
    inset-block-end: calc(100% + var(--space-2));
    inset-inline-start: 50%;
    gap: var(--space-1);
    align-items: center;
    padding: var(--space-1) var(--space-3);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-pill);
    background: var(--surface-overlay);
    box-shadow: var(--elevation-1);
    color: var(--text);
    font: inherit;
    font-size: var(--code-text-meta);
    translate: -50% 0;
    cursor: pointer;
  }

  .end:hover { background: var(--surface-hover); }

  .end:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }
</style>
