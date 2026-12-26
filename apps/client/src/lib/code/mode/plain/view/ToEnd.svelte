<script lang="ts">
  import { press } from '$lib/motion/roles/press';
  import { popover } from '$lib/motion/roles/transitions';
  import CodeIcon from '../../../icons/CodeIcon.svelte';

  const { shown, onclick }: { shown: boolean; onclick: (event: MouseEvent) => void } = $props();
</script>

<!-- Keep the reader's focus on pointer presses. Svelte makes the button inert while it leaves. -->
{#if shown}
  <button type="button" class="end" onpointerdown={(event) => event.preventDefault()} {onclick} transition:popover {@attach press()}><CodeIcon name="arrow-down" />Scroll to end</button>
{/if}

<style>
  .end {
    display: inline-flex;
    flex: none;
    align-self: center;
    margin-block-start: var(--space-1);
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
    cursor: pointer;
  }

  @media (any-pointer: coarse), (width < 40rem) {
    .end { min-block-size: var(--target-min-touch); }
  }

  .end:hover { background: var(--surface-hover); }

  .end:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }
</style>
