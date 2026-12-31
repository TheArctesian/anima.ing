<script lang="ts">
  import type { HubRepository } from './api';
  import { shortCount, type HubStore } from './store.svelte';

  const { store, repositories, onselect, open }: {
    open: boolean;
    store: HubStore;
    repositories: readonly HubRepository[];
    onselect: (name: string, control: HTMLButtonElement) => void;
  } = $props();
</script>

{#if repositories.length > 0}
  <div aria-hidden="true" class="group">
    <span>Repository</span><span>Licence</span><span>Publisher</span>
  </div>
  <ul>
    {#each repositories as each (each.repository)}
      {@const inLibrary = store.modelOf(each.repository) !== null}
      <li>
        <button type="button" class:on={open && each.repository === store.selected} aria-current={open && each.repository === store.selected || undefined} onclick={(event) => onselect(each.repository, event.currentTarget)}>
          <span class="mark" aria-hidden="true">{each.organisation.slice(0, 1).toUpperCase()}</span>
          <span class="name">{each.repository}</span>
          <span class="licence">{each.licence || '—'}</span>
          <span class={['tag', each.approved ? 'up' : 'warning']}>{each.approved ? 'Approved' : 'Unapproved'}</span>
          <span class="facts">{shortCount(each.downloads)} downloads · {shortCount(each.likes)} likes</span>
          <span class="chips">
            {#each each.formats as format (format)}<span class="chip">{format}</span>{/each}
            {#if each.featured}<span class="chip">Featured</span>{/if}
            {#if inLibrary}<span class="chip">In library</span>{/if}
          </span>
        </button>
      </li>
    {/each}
  </ul>
{/if}

<style>
  .group {
    display: none;
    gap: var(--space-3);
    margin: 0;
    padding: var(--space-2) var(--space-4);
    border-block-start: var(--border-thin) solid var(--border-subtle);
    color: var(--text-secondary);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  .licence { display: none; overflow-wrap: anywhere; color: var(--text-secondary); }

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
    background: var(--accent-tint);
    box-shadow: inset var(--space-1) 0 var(--accent);
  }

  .mark {
    display: grid;
    grid-row: span 4;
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
    grid-column: 2 / -1;
    overflow-wrap: anywhere;
    font-family: var(--font-mono);
    font-weight: var(--weight-medium);
  }

  .tag {
    justify-self: start;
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

  .tag.warning {
    background: var(--status-warning-tint);
    color: var(--status-warning-text);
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
  button:focus-visible { outline: var(--border-focus) solid var(--focus-ring); outline-offset: calc(-1 * var(--border-focus)); }
  @container (max-width: 24rem) {
    button {
      grid-template-columns: minmax(0, 1fr);
      padding-inline: var(--space-2);
      overflow-wrap: anywhere;
    }
    .mark { display: none; }
    .name, .facts, .chips { grid-column: 1; }
  }
  @container (min-width: 37rem) {
    .group { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 20%) 7rem; }
    button { grid-template-columns: var(--control-md) minmax(0, 1fr) minmax(0, 20%) 7rem; }
    .licence { display: block; grid-column: 3; grid-row: 1 / 4; }
    .mark { align-self: center; }
    .name, .facts, .chips { grid-column: 2; }
    .tag { grid-column: 4; grid-row: 1 / 4; }
  }
</style>
