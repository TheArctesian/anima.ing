<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLSelectAttributes } from 'svelte/elements';
  import Icon from '$lib/icons/Icon.svelte';

  interface Props extends Omit<HTMLSelectAttributes, 'class' | 'size' | 'children' | 'multiple'> {
    children: Snippet;
    size?: 'md' | 'lg';
    invalid?: boolean;
    mono?: boolean;
  }

  let { value = $bindable(), children, size = 'md', invalid = false, mono = false, ...rest }: Props = $props();
</script>

<span class="select {size}">
  <select class={[mono && 'mono']} aria-invalid={invalid || undefined} bind:value {...rest}>{@render children()}</select>
  <span class="chevron"><Icon name="carbon:chevron-down" size="sm" /></span>
</span>

<style>
  .select {
    position: relative;
    display: inline-block;
    max-inline-size: 100%;
    block-size: var(--control-md);
  }

  .lg {
    block-size: var(--control-lg);
  }

  select {
    box-sizing: border-box;
    inline-size: 100%;
    block-size: 100%;
    padding-block: 0;
    padding-inline: var(--space-3) calc(var(--space-3) + var(--icon-sm) + var(--space-2));
    appearance: none;
    background: var(--surface-base);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    color: var(--text);
    font: inherit;
    transition: border-color var(--duration-fast) var(--ease-enter);
  }

  .mono {
    font-family: var(--font-mono);
    font-variant-ligatures: none;
  }

  select:focus {
    border-color: var(--accent);
  }

  select:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-thin);
  }

  select[aria-invalid='true'] {
    border-color: var(--danger);
  }

  select:disabled,
  select:disabled + .chevron {
    opacity: var(--opacity-disabled);
  }

  select:disabled {
    cursor: not-allowed;
  }

  .chevron {
    position: absolute;
    inset-block: 0;
    inset-inline-end: var(--space-3);
    display: flex;
    align-items: center;
    color: var(--text-secondary);
    pointer-events: none;
  }
</style>
