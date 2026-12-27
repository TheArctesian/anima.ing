<script lang="ts" generics="Value extends string">
  import { tick, type Snippet } from 'svelte';
  import { movedTo } from './segmented';

  interface Option {
    value: Value;
    label: string;
    /** How many things this option would show, in tabular figures (UI-025). */
    count?: number;
  }

  interface Props {
    label: string;
    options: readonly Option[];
    preview?: Snippet<[Value]>;
    value: Value;
    size?: 'sm' | 'md' | 'lg';
    /** False: arrows only move focus, stopping at the ends, for a choice risky to pass through. */
    arrowsChoose?: boolean;
    /** Allow multiple rows and finger-sized controls in compact layouts. */
    reflow?: boolean;
    /** Prefer two columns for a long set of choices on a phone. */
    paired?: boolean;
    onchange?: (value: Value) => void;
  }

  /* A radio group, not toggle buttons: `aria-pressed` would read as independent switches. */
  let { label, options, preview, value = $bindable(), size = 'md', reflow = false, paired = false, arrowsChoose = true, onchange }: Props = $props();
  let radios: (HTMLButtonElement | undefined)[] = $state([]);

  function choose(next: Value): void {
    if (next === value) return;
    value = next;
    onchange?.(next);
  }

  async function onkeydown(event: KeyboardEvent, index: number): Promise<void> {
    const target = movedTo(event.key, index, options.length, arrowsChoose);
    const option = target === undefined ? undefined : options[target];
    if (target === undefined || option === undefined) return;
    event.preventDefault();
    if (arrowsChoose) choose(option.value);
    await tick();
    radios[target]?.focus();
  }
</script>

<div class="segmented {size}" class:reflow class:paired role="radiogroup" aria-label={label}>
  {#each options as option, index (option.value)}
    <button
      type="button"
      role="radio"
      data-value={option.value}
      aria-checked={option.value === value}
      tabindex={option.value === value ? 0 : -1}
      bind:this={radios[index]}
      onclick={() => {
        choose(option.value);
      }}
      onkeydown={(event) => onkeydown(event, index)}
    >
      {@render preview?.(option.value)}{option.label}{#if option.count !== undefined}<span class="count">{option.count}</span>{/if}
    </button>
  {/each}
</div>

<style>
  .segmented {
    box-sizing: border-box;
    display: inline-flex;
    gap: var(--space-1);
    block-size: var(--control-md);
    padding: var(--space-1);
    background: var(--surface-sunken);
    box-shadow: inset 0 0 0 var(--border-thin) var(--border-subtle);
    border-radius: var(--radius-control);
  }

  .sm {
    block-size: var(--control-sm);
  }

  .lg {
    block-size: var(--control-lg);
  }

  button {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    padding: 0 var(--space-3);
    background: none;
    border: 0;
    border-radius: var(--radius-md);
    color: var(--text-secondary);
    font: inherit;
    font-size: var(--text-sm);
    white-space: nowrap;
    transition:
      background-color var(--duration-fast) var(--ease-enter),
      color var(--duration-fast) var(--ease-enter);
  }

  button:hover:not([aria-checked='true']) {
    color: var(--text);
  }

  button[aria-checked='true'] {
    background: var(--surface-raised);
    box-shadow: 0 0 0 var(--border-thin) var(--border-subtle);
    color: var(--text);
    font-weight: var(--weight-medium);
  }

  button:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-thin);
  }

  .count {
    color: var(--text-secondary);
    font-variant-numeric: tabular-nums;
    font-weight: var(--weight-regular);
  }

  .reflow {
    max-inline-size: 100%;
    flex-wrap: wrap;
    block-size: auto;
  }

  .reflow button {
    min-inline-size: 0;
    min-block-size: calc(var(--control-sm) - 2 * var(--space-1));
    justify-content: center;
    overflow-wrap: anywhere;
    white-space: normal;
  }

  @media (max-width: 767.98px), (pointer: coarse) {
    .reflow.paired button { flex-basis: 44%; }
    .reflow button {
      min-block-size: var(--target-min-touch);
      min-inline-size: var(--target-min-touch);
      flex: 1 1 auto;
      padding-inline: var(--space-2);
    }
  }
</style>
