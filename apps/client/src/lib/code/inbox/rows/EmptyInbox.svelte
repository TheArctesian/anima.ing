<script lang="ts">
  import { emptyWords } from '../inbox';
  import type { InboxView } from '../view.svelte';

  const { view, onShowAll }: { view: InboxView; onShowAll: () => void } = $props();
  const filteredNames = $derived(view.allProjects.filter((project) => view.projects.has(project.folder)).map((project) => project.name));
  /** Nothing in Pinned, Active, Working or Snoozed: the words of the empty list show, and Settled stays below them. */
  const quiet = $derived(view.branches.pinned.length + view.branches.active.length + view.branches.working.length + view.branches.snoozed.length === 0);
</script>

<!-- With threads in Settled and no filter, the shelves alone show, as in T3 Code (08 inbox 2). -->
{#if quiet && (view.branches.settled.length === 0 || filteredNames.length > 0)}
  <div class="empty">
    <p>{emptyWords(filteredNames, view.branches.settled.length > 0)}</p>
    {#if filteredNames.length > 0}<button type="button" onclick={onShowAll}>Show all projects</button>{/if}
  </div>
{/if}

<style>
  .empty {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    align-items: center;
    padding: var(--space-6) var(--space-2);
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
  }

  .empty p {
    max-inline-size: 100%;
    margin: 0;
    overflow-wrap: anywhere;
    text-align: center;
    text-wrap: balance;
  }

  button {
    display: inline-flex;
    min-block-size: var(--control-md);
    max-inline-size: 100%;
    overflow-wrap: anywhere;
    gap: calc(var(--space-1) * 1.5);
    align-items: center;
    padding: var(--space-1) var(--code-row-pad-inline);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-control);
    background: var(--surface-raised);
    color: var(--text);
    font: inherit;
    font-size: var(--code-text-meta);
    font-weight: var(--weight-medium);
    cursor: pointer;
  }

  button:hover {
    background: var(--surface-hover);
    color: var(--text);
  }

  button:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
  }
</style>
