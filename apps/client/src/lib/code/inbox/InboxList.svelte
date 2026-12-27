<script lang="ts">
  import { tick } from 'svelte';
  import { needsYou } from '$lib/agent-threads/state';
  import type { Anchor } from '$lib/overlay/helptip/placement';
  import BotSection from '../bots/BotSection.svelte';
  import SessionSection from '../sessions/SessionSection.svelte';
  import CodeIcon from '../icons/CodeIcon.svelte';
  import type { RowAction } from './actions';
  import { SHELF_ORDER, SHELF_TITLES, type InboxParts, type InboxRow, type ShelfKey } from './inbox';
  import { rowMotion } from './rows/motion.svelte';
  import NodeHead from './nodes/NodeHead.svelte';
  import { marksOffWhy } from './nodes/remote';
  import type { NodeSection } from './nodes/group';
  import Row from './rows/Row.svelte';
  import Shelf from './rows/Shelf.svelte';

  interface Props {
    parts: InboxParts;
    /** The list grouped by node: each node a section of its pinned, active and working threads; `null` mixes them (TH183). */
    sections?: readonly NodeSection[] | null;
    now: Date;
    chosen: string | null;
    selected: ReadonlySet<string>;
    renaming: string | null;
    marksOff: string | null;
    shelves: ReadonlySet<ShelfKey>;
    onToggleBranch: (id: string) => void;
    onToggleShelf: (key: ShelfKey) => void;
    onRowClick: (id: string, event: MouseEvent) => void;
    onMenu: (item: InboxRow, anchor: Anchor) => void;
    onAct: (item: InboxRow, action: RowAction) => void;
    onRename: (item: InboxRow, title: string | null) => void;
    onDismiss: (item: InboxRow) => void;
  }

  const { parts, sections = null, now, chosen, selected, renaming, marksOff, shelves, onToggleShelf, onToggleBranch, onRowClick, onMenu, onAct, onRename, onDismiss }: Props = $props();
  const id = $props.id();
  /** The first page of Settled holds 10; each "Show more" adds up to 25 (02 section 5.7). */
  let settledShown = $state(10);
  /** Working and Snoozed show when they hold a thread; Settled always shows, at the foot of the list (08 inbox 21, TH180). */
  const keys = $derived(SHELF_ORDER.filter((key) => key === 'settled' || ((key !== 'working' || sections === null) && parts[key].length > 0)));
  /** The active threads that need the person come first, under their heading (TH180). */
  const needing = $derived(parts.active.filter((item) => needsYou(item.state)).length);
  let list = $state<HTMLElement>();

  /** Opens or folds a shelf. The rows of a shelf that opens come into view: its head stays at the foot, over them. */
  async function toggleShelf(key: ShelfKey): Promise<void> {
    const opens = !shelves.has(key);
    onToggleShelf(key);
    if (!opens) return;
    await tick();
    list?.querySelector(`#${CSS.escape(`${id}-${key}`)}`)?.scrollIntoView({ block: 'nearest' });
  }

  /** Rows come, go and slide as T3's do; opening a shelf shows its rows at once. */
  const motion = rowMotion(
    () => [...parts.pinned, ...parts.active, ...parts.working, ...parts.snoozed, ...parts.settled.slice(0, settledShown)].map((item) => item.row.id).join(' '),
    () => [...shelves].join(' '),
  );
</script>

{#snippet row(item: InboxRow, kind: 'card' | 'slim', shelf: 'list' | 'snoozed' | 'settled')}
  <Row
    {item}
    {kind}
    shelf={item.lineage?.shelf ?? shelf}
    onToggleBranch={() => onToggleBranch(item.row.id)}
    {now}
    open={item.row.id === chosen}
    selected={selected.has(item.row.id)}
    renaming={item.row.id === renaming}
    marksOff={marksOffWhy(item, marksOff)}
    showNode={sections === null}
    onclick={(event) => {
      onRowClick(item.row.id, event);
    }}
    onMenu={(anchor) => {
      onMenu(item, anchor);
    }}
    onAct={(action) => {
      onAct(item, action);
    }}
    onRename={(title) => {
      onRename(item, title);
    }}
    onDismiss={() => {
      onDismiss(item);
    }}
  />
{/snippet}

<!-- Pinned and active branches come before the shelves, whose heads stay at the foot of the list as it scrolls (TH180). -->
<ul class="list" aria-label="Threads" bind:this={list} {@attach motion}>
  {#if sections !== null}
    {#each sections as section (section.node.id)}
      <NodeHead node={section.node} count={section.rows.length} />
      {#each section.rows as item (item.row.id)}{@render row(item, 'card', 'list')}{/each}
    {/each}
  {:else}
    {#each parts.pinned as item (item.row.id)}{@render row(item, 'card', 'list')}{/each}
    {#if needing > 0}<li class="heading" aria-hidden="true">Needs you<span class="count">{needing}</span></li>{/if}
    {#each parts.active as item (item.row.id)}{@render row(item, 'card', 'list')}{/each}
  {/if}
  <!-- One order on each size: Needs you, Bots, then the dock (R-761, THR-278). -->
  <BotSection />
  <!-- The sessions of other computers that the person imported, each with its node (THR-286). -->
  <SessionSection />
  {#each keys as key, at (key)}
    <Shelf
      title={SHELF_TITLES[key]}
      count={parts[key].length}
      open={shelves.has(key)}
      first={at === 0}
      below={keys.length - 1 - at}
      controls="{id}-{key}"
      onToggle={() => {
        void toggleShelf(key);
      }}
    />
    {#if shelves.has(key)}
      <li class="shelf-rows" id="{id}-{key}">
        <ul aria-label={SHELF_TITLES[key]}>
          {#if key === 'working'}
            {#each parts.working as item (item.row.id)}{@render row(item, 'card', 'list')}{/each}
          {:else if key === 'snoozed'}
            {#each parts.snoozed as item (item.row.id)}{@render row(item, 'slim', 'snoozed')}{/each}
          {:else}
            {#each parts.settled.slice(0, settledShown) as item (item.row.id)}{@render row(item, 'slim', 'settled')}{/each}
            {#if parts.settled.length > settledShown}
              <li class="more-row">
                <button
                  type="button"
                  class="more"
                  onclick={() => {
                    settledShown += 25;
                  }}><CodeIcon name="chevron-down" />Show {Math.min(parts.settled.length - settledShown, 25)} more</button
                >
              </li>
            {/if}
          {/if}
        </ul>
      </li>
    {/if}
  {/each}
</ul>

<style>
  .list,
  .shelf-rows ul {
    display: flex;
    flex-direction: column;
    gap: var(--border-thin);
    margin: 0;
    padding: 0;
  }

  .list {
    position: relative;
    flex: 1;
    padding: var(--space-2) var(--space-2) 0;
  }

  .shelf-rows {
    /* The head of the shelf stays in sight over its first row. */
    scroll-margin-block-start: var(--code-shelf);
  }

  .shelf-rows,
  .more-row,
  .heading {
    list-style: none;
  }

  .heading {
    display: flex;
    align-items: center;
    padding: var(--space-2) var(--space-2) var(--space-1);
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
    font-weight: var(--weight-medium);
  }

  .heading .count {
    margin-inline-start: auto;
    font-weight: var(--weight-regular);
    font-variant-numeric: tabular-nums;
  }

  .more {
    display: flex;
    gap: var(--code-row-pad-inline);
    align-items: center;
    inline-size: 100%;
    block-size: var(--code-slim);
    padding: 0 var(--code-row-pad-inline);
    border: 0;
    border-radius: var(--radius-md);
    background: none;
    color: var(--code-quiet-text);
    font: inherit;
    font-size: var(--code-text-body);
    cursor: pointer;
  }

  .more:hover {
    background: var(--surface-hover);
    color: var(--text);
  }

  .more:focus-visible {
    outline: none;
    box-shadow: inset 0 0 0 var(--border-focus) var(--focus-ring);
  }
</style>
