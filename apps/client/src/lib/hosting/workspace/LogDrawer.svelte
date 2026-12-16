<script lang="ts">
  import type { Snippet } from 'svelte';
  import Icon from '$lib/icons/Icon.svelte';

  const { title, children }: { title: string; children: Snippet } = $props();
  const id = $props.id();
  let expanded = $state(false);
  let handle = $state<HTMLButtonElement>();
  function escape(event: KeyboardEvent): void {
    if (expanded && event.key === 'Escape' && !event.defaultPrevented) {
      event.preventDefault();
      expanded = false;
      handle?.focus();
    }
  }
</script>

<svelte:window onkeydown={escape} />
<div class="drawer">
  <button type="button" aria-controls={id} aria-expanded={expanded} bind:this={handle}
    onclick={() => { expanded = !expanded; }}>
    <Icon name={expanded ? 'carbon:chevron-down' : 'carbon:chevron-right'} size="sm" />
    <Icon name="carbon:document" size="sm" />
    Logs <span>{title}</span>
  </button>
  <div class="content" {id} hidden={!expanded}>
    {#if expanded}{@render children()}{/if}
  </div>
</div>

<style>
  .drawer {
    position: sticky;
    inset-block-end: 0;
    margin-block-start: auto;
    border-block-start: var(--border-thin) solid var(--border-subtle);
    background: var(--surface-raised);
    color: var(--text);
    z-index: 1;
  }
  button {
    display: flex;
    gap: var(--space-2);
    align-items: center;
    padding-inline: var(--space-3);
    inline-size: 100%;
    min-block-size: var(--control-lg);
    border: 0;
    background: transparent;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  button:hover { background: var(--surface-hover); }
  button:focus-visible { outline: var(--border-focus) solid var(--focus-ring); outline-offset: calc(-1 * var(--border-focus)); }
  span { color: var(--text-secondary); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .content { max-block-size: 36dvh; overflow: auto; padding: var(--space-3); overflow-wrap: anywhere; }
</style>
