<script lang="ts">
  import type { HubRepository } from './api';
  import { shortCount, type HubStore } from './store.svelte';

  /** One group of the results of Hugging Face (Frame 14 of the hosting mockup). Each text is data, shown as text only. */
  const { store, title, repositories }: { store: HubStore; title: string; repositories: readonly HubRepository[] } = $props();
</script>

{#if repositories.length > 0}
  <h3 class="group">{title}<span class="n">{repositories.length}</span></h3>
  <ul>
    {#each repositories as each (each.repository)}
      {@const inLibrary = store.modelOf(each.repository) !== null}
      <li>
        <button type="button" class:on={each.repository === store.selected} aria-current={each.repository === store.selected || undefined} onclick={() => { store.selected = each.repository; }}>
          <span class="mark" aria-hidden="true">{each.organisation.slice(0, 1).toUpperCase()}</span>
          <span class="name">{each.repository}</span>
          <span class={['tag', inLibrary && 'up']}>{inLibrary ? 'In the library' : each.approved ? 'Not added' : 'Not approved'}</span>
          <span class="facts">{each.organisation} · {shortCount(each.downloads)} downloads · {shortCount(each.likes)} likes</span>
          <span class="chips">
            {#each each.formats as format (format)}<span class="chip">{format}</span>{/each}
            {#if each.task !== null && each.task !== undefined}<span class="chip">{each.task}</span>{/if}
          </span>
        </button>
      </li>
    {/each}
  </ul>
{/if}

<style>
  .group {
    display: flex;
    gap: var(--space-2);
    margin: 0;
    padding: var(--space-2) var(--space-4);
    border-block-start: var(--border-thin) solid var(--border-subtle);
    color: var(--text-secondary);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  .n {
    color: var(--text-tertiary);
    font-weight: var(--weight-regular);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  button {
    display: grid;
    grid-template-columns: var(--control-md) minmax(0, 1fr) auto;
    gap: var(--space-1) var(--space-3);
    align-items: center;
    inline-size: 100%;
    padding: var(--space-3) var(--space-4);
    border: 0;
    border-block-start: var(--border-thin) solid var(--border-subtle);
    background: none;
    color: var(--text);
    font: inherit;
    font-size: var(--text-sm);
    text-align: start;
    cursor: pointer;
  }

  button:hover {
    background: var(--surface-hover);
  }

  .on,
  .on:hover {
    background: var(--surface-selected);
  }

  .mark {
    display: grid;
    grid-row: span 3;
    place-items: center;
    align-self: start;
    inline-size: var(--control-md);
    block-size: var(--control-md);
    border-radius: var(--radius-md);
    background: var(--accent-tint);
    color: var(--accent);
    font-weight: var(--weight-medium);
  }

  .name {
    overflow: hidden;
    font-family: var(--font-mono);
    font-weight: var(--weight-medium);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .tag {
    padding-inline: var(--space-2);
    border-radius: var(--radius-sm);
    background: var(--surface-base);
    color: var(--text-secondary);
    font-size: var(--text-xs);
  }

  .tag.up {
    background: var(--status-up-tint);
    color: var(--status-up-text);
  }

  .facts,
  .chips {
    grid-column: 2 / -1;
  }

  .facts {
    color: var(--text-secondary);
  }

  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
  }

  .chip {
    padding-inline: var(--space-2);
    border-radius: var(--radius-sm);
    background: var(--surface-base);
    color: var(--text-secondary);
    font-size: var(--text-xs);
  }
</style>
