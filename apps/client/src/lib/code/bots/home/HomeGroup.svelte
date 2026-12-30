<script lang="ts">
  import type { Snippet } from 'svelte';
  import CodeIcon from '../../icons/CodeIcon.svelte';
  import { GROUP_ROWS, type HomeLine } from '../home';

  interface Props {
    title: string;
    lines: readonly HomeLine[];
    /** Planned and Closed start folded, with their counts (THR-277). */
    folded?: boolean;
    /** The words of the lines that need the person: the warning colour, as a thread that asks. */
    asks?: boolean;
    /** What each line shows at its end, when it has more than its words. */
    end?: Snippet<[HomeLine]>;
  }

  const { title, lines, folded = false, asks = false, end }: Props = $props();
  const id = $props.id();
  let open = $state(false);
  let shown = $state(GROUP_ROWS);
  const showing = $derived(!folded || open);
</script>

<!-- One group of the Home of a bot: its heading and count, then five rows, then "Show <n> more" (THR-277). -->
{#if lines.length > 0}
  <section class="group" aria-labelledby="{id}-title">
    {#if folded}
      <button type="button" class="fold" id="{id}-title" aria-expanded={open} onclick={() => (open = !open)}>
        <span>{title}</span><span class="count">{lines.length}</span><CodeIcon name={open ? 'chevron-down' : 'chevron-right'} />
      </button>
    {:else}
      <h3 id="{id}-title">{title}<span class="count">{lines.length}</span></h3>
    {/if}
    {#if showing}
      <ul>
        {#each lines.slice(0, shown) as line (line.id)}
          <li class:asks>
            <span class="title">{line.title}</span>
            {#if end}<span class="end">{@render end(line)}</span>{/if}
            <span class="detail">{line.detail}</span>
          </li>
        {/each}
      </ul>
      {#if lines.length > shown}
        <button type="button" class="more" onclick={() => (shown += GROUP_ROWS)}>Show {Math.min(lines.length - shown, GROUP_ROWS)} more</button>
      {/if}
    {/if}
  </section>
{/if}

<style>
  .group {
    display: flex;
    flex-direction: column;
  }

  h3,
  .fold {
    display: flex;
    gap: var(--space-2);
    align-items: center;
    margin: 0;
    padding: var(--space-4) var(--space-4) var(--space-1);
    color: var(--code-quiet-text);
    font: inherit;
    font-size: var(--code-text-meta);
    font-weight: var(--weight-medium);
  }

  .fold {
    margin-inline: var(--space-2);
    padding: var(--space-2);
    border: 0;
    background: none;
    color: var(--text-secondary);
    font-size: var(--text-sm);
    font-weight: var(--weight-regular);
    text-align: start;
    cursor: pointer;
  }

  .fold .count {
    margin-inline-start: auto;
  }

  .count {
    font-weight: var(--weight-regular);
    font-variant-numeric: tabular-nums;
  }

  ul {
    display: flex;
    flex-direction: column;
    margin: 0;
    padding: 0 var(--space-2);
    list-style: none;
  }

  li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    column-gap: var(--space-2);
    padding: var(--space-2);
    border-radius: var(--radius-md);
  }

  .title,
  .detail {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .asks .title {
    color: var(--status-warning-text);
  }

  .detail {
    grid-column: 1 / 3;
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
  }

  .end {
    display: inline-flex;
    gap: var(--space-1);
    align-items: center;
  }

  .more {
    align-self: flex-start;
    margin: 0 var(--space-4);
    padding: var(--space-1) 0;
    border: 0;
    background: none;
    color: var(--code-quiet-text);
    font: inherit;
    font-size: var(--code-text-meta);
    cursor: pointer;
  }

  .fold:focus-visible,
  .more:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
  }
</style>
