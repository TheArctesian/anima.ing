<script lang="ts">
  import type { Snippet } from 'svelte';
  import { fade } from '$lib/motion/roles/transitions';
  import { press } from '$lib/motion/roles/press';

  const { children, dismiss }: { children: Snippet; dismiss: () => void } = $props();
</script>

<div class="line" transition:fade>
  {@render children()}
  <button type="button" onclick={dismiss} {@attach press()}>OK</button>
</div>

<style>
  .line {
    pointer-events: auto;
    margin-block-start: var(--space-3);
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-4);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    background: var(--surface-overlay);
    box-shadow: var(--elevation-2);
    color: var(--text);
    font-family: var(--font-ui);
    font-size: var(--text-md);
  }

  button {
    box-sizing: border-box;
    block-size: var(--space-8);
    padding: 0 var(--space-4);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    background: var(--surface-raised);
    color: var(--text);
    font: inherit;
    transition: background-color var(--duration-fast) var(--ease-enter);
  }

  button:hover {
    background: var(--surface-overlay);
  }

  button:focus-visible {
    outline: var(--border-focus) solid var(--accent);
    outline-offset: var(--border-focus);
  }
</style>
