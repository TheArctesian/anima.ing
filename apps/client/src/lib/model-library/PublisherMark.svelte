<script lang="ts">
  import Icon from '$lib/icons/Icon.svelte';
  import type { LibraryModel } from './api';
  import { publisherMark } from './publisher';

  /**
   * The brand mark of the publisher of a model in its own colours, else its first letter (task L1-20 of compute-plan.md).
   * A mark that is only black or white takes the text colour, not the accent of the tile around it (UI-014).
   */
  const { model }: { model: Pick<LibraryModel, 'name' | 'publisher'> } = $props();
  const mark = $derived(publisherMark(model));
</script>

{#if 'icon' in mark}<span class="brand"><Icon name={mark.icon} /></span>{:else}{mark.letter}{/if}

<style>
  .brand {
    display: contents;
    color: var(--text);
  }
</style>
