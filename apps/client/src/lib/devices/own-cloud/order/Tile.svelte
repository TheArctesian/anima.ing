<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    /** The same for each tile of one choice. */
    group: string;
    value: string;
    chosen: boolean;
    onchoose: () => void;
    children: Snippet;
  }

  const { group, value, chosen, onchoose, children }: Props = $props();
</script>

<!-- A real radio, so the arrow keys and a screen reader work as in each other choice. -->
<label class:chosen>
  <input type="radio" name={group} {value} checked={chosen} onchange={onchoose} />
  {@render children()}
</label>

<style>
  label {
    position: relative;
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-inline-size: 0;
    min-block-size: var(--target-min-touch);
    box-sizing: border-box;
    padding: var(--space-2) var(--space-3);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-control);
    background: var(--surface-base);
    font-size: var(--text-sm);
    line-height: var(--leading-tight);
    overflow-wrap: anywhere;
    cursor: pointer;
    transition: background-color var(--duration-fast) var(--ease-enter), border-color var(--duration-fast) var(--ease-enter);
  }

  label:hover {
    background: var(--surface-hover);
  }

  .chosen {
    border-color: var(--accent);
    background: var(--accent-tint);
    box-shadow: inset 0 0 0 var(--border-thin) var(--accent);
  }

  label:focus-within:has(:focus-visible) {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-thin);
  }

  input {
    position: absolute;
    inset: 0;
    margin: 0;
    opacity: 0;
    cursor: pointer;
  }
</style>
