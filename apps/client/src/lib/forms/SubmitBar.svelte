<script lang="ts">
  import type { Snippet } from 'svelte';
  import FormButton from './FormButton.svelte';

  interface Props {
    busy: boolean;
    /** False while a value that the hub needs is missing. */
    complete: boolean;
    /** The words of the button. */
    action: string;
    /** The button goes below the words when there is no room for both. */
    wrap?: boolean;
    /** The words beside the button. */
    children: Snippet;
  }

  const { busy, complete, action, wrap = false, children }: Props = $props();
</script>

<!-- The end of a form that connects an account: the button under a line, with what the person must know first. -->
<div class:wrap>
  {@render children()}
  <FormButton type="submit" tone="primary" {busy} aria-disabled={!complete}>{action}</FormButton>
</div>

<style>
  div {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    padding-block-start: var(--space-3);
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  .wrap {
    flex-wrap: wrap;
  }
</style>
