<script lang="ts">
  import CodeIcon from '../../../icons/CodeIcon.svelte';
  import type { ToolEntry } from './menu';

  interface Props {
    entries: readonly ToolEntry[];
    choose: (entry: ToolEntry) => void;
  }

  const { entries, choose }: Props = $props();
</script>

{#if entries.length > 0}
  <section aria-label="Tools">
    <p>Tools</p>
    {#each entries as entry (entry.id)}
      <button type="button" title={entry.description} onclick={() => choose(entry)}>
        <CodeIcon name={entry.kind === 'command' ? 'terminal' : 'sparkles'} />
        <span>{entry.label}</span>
      </button>
    {/each}
  </section>
{/if}

<style>
  section {
    display: grid;
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  p {
    margin: 0;
    padding: var(--space-1) var(--space-2);
    color: var(--text-secondary);
    font-size: var(--text-xs);
  }

  button {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-block-size: var(--control-sm);
    padding-inline: var(--space-2);
    border: 0;
    border-radius: var(--radius-md);
    background: transparent;
    color: var(--text);
    font: inherit;
    text-align: start;
  }

  button:hover { background: var(--surface-hover); }
  button:focus-visible { outline: var(--border-focus) solid var(--focus-ring); }

  span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
