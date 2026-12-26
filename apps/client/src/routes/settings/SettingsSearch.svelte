<script lang="ts">
  import Icon from '$lib/icons/Icon.svelte';

  let { value = $bindable('') }: { value?: string } = $props();
</script>

<div class="search">
  <!-- The placeholder says what the field is; the label stays as its accessible name only. -->
  <label for="settings-search">Search settings</label>
  <Icon name="carbon:search" size="sm" />
  <input id="settings-search" type="search" placeholder="Search settings…" bind:value />
</div>

<style>
  .search { display: flex; align-items: center; gap: var(--space-2); inline-size: calc(var(--space-16) * 4); max-inline-size: 100%; padding-inline: var(--space-2); border: var(--border-thin) solid var(--border-strong); border-radius: var(--radius-control); background: var(--surface-base); color: var(--text-tertiary); }
  .search:focus-within { outline: var(--border-focus) solid var(--focus-ring); }
  label { position: absolute; inline-size: var(--border-thin); block-size: var(--border-thin); overflow: hidden; clip-path: inset(50%); white-space: nowrap; }
  input { min-inline-size: 0; inline-size: 100%; min-block-size: var(--control-md); padding: 0; border: 0; background: transparent; color: var(--text); font: inherit; font-size: var(--text-sm); }
  input:focus { outline: none; }
  /* On a phone the field takes the width of the page, under the title. */
  @media (max-width: 767.98px) {
    .search { inline-size: 100%; }
  }

  /* A finger needs the touch size (UI-013). */
  @media (pointer: coarse) {
    input { min-block-size: var(--target-min-touch); }
  }
</style>
