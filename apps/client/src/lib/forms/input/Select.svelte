<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLSelectAttributes } from 'svelte/elements';
  import Icon from '$lib/icons/Icon.svelte';

  interface Props extends Omit<HTMLSelectAttributes, 'class' | 'size' | 'children' | 'multiple'> {
    children: Snippet;
    size?: 'md' | 'lg';
    invalid?: boolean;
    mono?: boolean;
    /** Allow the selected option to span lines inside a narrow container. */
    wrap?: boolean;
  }

  let { value = $bindable(), children, size = 'md', invalid = false, mono = false, wrap = false, ...rest }: Props = $props();

  let selected = $state('');
  function mirror(control: HTMLSelectElement) {
    const sync = () => { selected = control.selectedOptions[0]?.label ?? ''; };
    // Options can arrive after the bound value, for example when the machine list loads.
    const observer = new MutationObserver(sync);
    observer.observe(control, { childList: true, subtree: true, characterData: true, attributes: true, attributeFilter: ['label'] });
    $effect(() => {
      void value;
      sync();
    });
    return () => observer.disconnect();
  }
</script>

<span class="select {size}" class:wrap={wrap && selected !== ''}>
  <select class={[mono && 'mono']} aria-invalid={invalid || undefined} bind:value {...rest} {@attach wrap ? mirror : undefined}>{@render children()}</select>
  {#if wrap}<span class="selected" aria-hidden="true">{selected}</span>{/if}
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
  select:disabled ~ .chevron {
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

  .selected { display: none; }
  @container (max-width: 24rem) {
    .wrap {
      display: grid;
      grid-template-columns: minmax(0, 1fr);
      block-size: auto;
      min-block-size: max(var(--control-md), var(--target-min-touch));
    }
    .wrap select {
      position: absolute;
      inset: 0;
      /* Preserve the native picker and its hit area, but paint just one label in forced colors too. */
      opacity: 0;
    }
    .wrap .selected {
      display: flex;
      align-items: center;
      background: var(--surface-base);
      border: var(--border-thin) solid var(--border-strong);
      border-radius: var(--radius-md);
      position: relative;
      pointer-events: none;
      color: var(--text);
      padding: var(--space-1) calc(var(--space-3) + var(--icon-sm) + var(--space-2)) var(--space-1) var(--space-3);
      overflow-wrap: anywhere;
    }
    .wrap select:focus ~ .selected { border-color: var(--accent); }
    .wrap select:focus-visible ~ .selected {
      outline: var(--border-focus) solid var(--focus-ring);
      outline-offset: var(--border-thin);
    }
    .wrap select[aria-invalid='true'] ~ .selected { border-color: var(--danger); }
    .wrap select:disabled ~ .selected { opacity: var(--opacity-disabled); }
  }
</style>
