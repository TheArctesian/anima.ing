<script lang="ts">
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import CodeIcon from '../../icons/CodeIcon.svelte';
  import IconButton from '../../kit/IconButton.svelte';
  import Tooltip from '../../kit/Tooltip.svelte';
  import { limitsRead } from '../../limits/context';
  import Limits from '../../limits/Limits.svelte';

  interface Props {
    /** The words of the Archived button; `null` hides it. */
    archived: string | null;
    showingArchived: boolean;
    onArchived: () => void;
  }

  const { archived, showingArchived, onArchived }: Props = $props();
  const limits = limitsRead();
  let foot = $state<HTMLElement>();
</script>

<!-- The tool row at the foot of the inbox (TH180): Settings, the archived threads, and the nearest limit. -->
<div class="foot" bind:this={foot}>
  <Tooltip text="Settings">
    <IconButton label="Settings" icon="settings" onclick={() => void goto(resolve('/settings'))} />
  </Tooltip>
  {#if archived !== null}
    <Tooltip text={archived}>
      <button type="button" class="archived" aria-label={archived} onclick={onArchived}>
        <CodeIcon name={showingArchived ? 'arrow-left' : 'archive'} /><span>{archived}</span>
      </button>
    </Tooltip>
  {/if}
  {#if limits !== undefined}<Limits read={limits} along={() => foot} />{/if}
</div>

<style>
  .foot {
    display: flex;
    flex: none;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: var(--space-1);
    align-items: center;
    padding: var(--space-2);
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  .archived {
    min-block-size: var(--code-control-dense);
    overflow-wrap: anywhere;
    padding: 0 var(--space-2);
    border: 0;
    border-radius: var(--radius-md);
    background: none;
    color: var(--code-quiet-text);
    font: inherit;
    font-size: var(--code-text-meta);
    font-weight: var(--weight-medium);
    cursor: pointer;
  }

  .archived :global(.code-icon) { display: none; }

  /* Keep the list tall enough for the first two titles when text doubles.
     The archive count remains available by hover, keyboard and accessible name. */
  @container thread-inbox (inline-size < 14em) {
    .foot {
      --code-control-dense: var(--target-min-touch);

      gap: 0;
      padding-inline-start: min(var(--space-1), 4px);
      /* The trailing half of InboxRail overlaps this edge at every text scale. */
      padding-inline-end: var(--space-2);
    }

    .archived {
      inline-size: var(--code-control-dense);
      padding: 0;
    }

    .archived span { display: none; }
    .archived :global(.code-icon) { display: inline-block; }
  }

  .archived:hover {
    background: var(--surface-hover);
    color: var(--text);
  }

  .archived:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: calc(var(--border-focus) * -1);
  }
</style>
