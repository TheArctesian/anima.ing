<script lang="ts">
  import { tick, untrack } from 'svelte';
  import CodeIcon from '../../icons/CodeIcon.svelte';
  import { pulse } from '../../status/working.svelte';
  import { rememberEarlierPlace, restoreEarlierPlace } from './anchor';
  import { listsOf, scrollingList, whenNearTop } from './near-top';

  interface Props {
    /** Earlier turns exist that are not loaded. */
    more: boolean;
    loading: boolean;
    /** Why the last load failed, in words; `null` when it did not. */
    problem: string | null;
    /** The failed load can work a second time. */
    retry?: boolean;
    /** Loads the turns before the first one shown; it calls `beforeAppend` just before they come in. */
    load: (beforeAppend: () => void) => void;
  }

  const { more, loading, problem, retry = true, load }: Props = $props();
  let mark = $state<HTMLElement | null>(null);

  /** Holds the turn that the reader sees in its place while earlier ones come in above it. */
  function keepPlace(): void {
    if (!more || mark === null) return;
    const lists = listsOf(mark);
    const places = new Map(lists.map((list) => [list, rememberEarlierPlace(list)] as const));
    void tick().then(() => {
      const list = scrollingList(lists);
      const place = list === undefined ? undefined : places.get(list);
      if (list !== undefined && place !== undefined) restoreEarlierPlace(list, place);
    });
  }

  $effect(() => {
    if (!more || mark === null || loading || problem !== null) return;
    return whenNearTop(mark, () => {
      untrack(() => {
        load(keepPlace);
      });
    });
  });
</script>

<!-- The start of a conversation that has more above: earlier turns load as the reader comes near, with no button to press. -->
{#if more}
  <div class="earlier" bind:this={mark}>
    {#if loading}
      <span role="status" aria-label="Loading earlier turns" {@attach pulse()}><CodeIcon name="loader-circle" /></span>
    {:else if problem !== null}
      <span role="status">{problem}</span>
      {#if retry}<button type="button" onclick={() => { load(keepPlace); }}>Try again</button>{/if}
    {/if}
  </div>
{/if}

<style>
  /* The room stays while turns are above, so the mark of a load moves nothing. */
  .earlier {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-2);
    min-block-size: var(--space-8);
    color: var(--code-quiet-text, var(--text-secondary));
    font-size: var(--code-text-meta, var(--text-sm));
  }

  button {
    min-block-size: var(--space-6);
    padding-inline: var(--space-2);
    border: 0;
    border-radius: var(--radius-sm);
    background: none;
    color: var(--text);
    font: inherit;
    text-decoration: underline;
    cursor: pointer;
  }

  button:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
  }

  @media (pointer: coarse) {
    button {
      min-block-size: var(--target-min-touch);
    }
  }
</style>
