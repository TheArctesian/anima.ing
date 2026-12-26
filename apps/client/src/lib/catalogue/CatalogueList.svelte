<script lang="ts">
  import { tick } from 'svelte';
  import BrandMark from '$lib/brands/BrandMark.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import RecipeRow from './details/RecipeRow.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import HostingToolbar from '$lib/hosting/toolbar/HostingToolbar.svelte';
  import EmptyState from '$lib/states/EmptyState.svelte';
  import { CLASS_LABELS, SHELL_REASON, TIER_LABELS, entryMark, rowLine, unreviewed, type ClassChoice, type TierChoice } from './entry';
  import { runsOn, type CatalogueMachine } from './runs';
  import type { CatalogueStore } from './store.svelte';

  /**
   * Tasks H39 and H55: the entries of the catalogue in groups by category, with a search and a choice of the tier, so
   * that the list holds about 200 entries. A row is drawn as a model of the Library (HSE-022): the mark (HSE-020), the
   * name, the tier, one line, and the facts with the machines where the program runs. Only the list scrolls; each group
   * head stays at the top while its rows pass. The arrow keys move the selection from row to row, also from the search.
   */
  /** `refresh` adds the time of the last read and Refresh to the toolbar (HSE-021); the picker has neither. */
  const { store, machines = [], refresh = false, onopen }: {
    store: CatalogueStore;
    machines?: readonly CatalogueMachine[];
    refresh?: boolean;
    onopen?: (id: string, button: HTMLButtonElement) => void;
  } = $props();

  function activate(id: string, button: HTMLButtonElement): void {
    if (onopen === undefined) store.select(id === store.selected ? null : id);
    else onopen(id, button);
  }

  function facts(entry: (typeof store.entries)[number]): string {
    const where = runsOn(entry, machines);
    return where.length === 0 ? rowLine(entry) : `${rowLine(entry)} · Runs on ${where.join(', ')}`;
  }
  const TIERS: readonly TierChoice[] = ['ALL', 'TESTED', 'GENERATED'];
  const CLASSES: readonly ClassChoice[] = ['ALL', 'APPLICATION', 'SHELL'];
  const tags = $derived([...new Set(store.entries.flatMap((entry) => entry.tags))].sort((left, right) => left.localeCompare(right)));
  const tierOptions = $derived(TIERS.map((value) => ({ value, label: TIER_LABELS[value], count: store.counts[value] })));
  const groups = $derived(store.groups);
  const shown = $derived(groups.reduce((sum, group) => sum + group.entries.length, 0));
  let list = $state<HTMLElement>();

  async function arrow(event: KeyboardEvent): Promise<void> {
    const step = event.key === 'ArrowDown' ? 1 : event.key === 'ArrowUp' ? -1 : 0;
    if (step === 0) return;
    event.preventDefault();
    store.move(step);
    await tick();
    list?.querySelector<HTMLButtonElement>('button[aria-pressed="true"]')?.focus();
  }
</script>

<section class="list" class:inventory={refresh} aria-label="Entries">
  <div class="tools">
    <HostingToolbar find="Search by name, ID or tag" bind:search={store.search} onsearchkeydown={(event) => void arrow(event)} pills={tierOptions} pillsLabel="Tier" bind:pill={store.tier}
      readAt={store.readAt} busy={store.status === 'loading'} onrefresh={refresh ? () => void store.load() : undefined} />
  </div>
  <div class="results">
    <label class="choice">Class
      <Select wrap bind:value={store.classChoice}>
        {#each CLASSES as value (value)}<option {value}>{CLASS_LABELS[value]}</option>{/each}
      </Select>
    </label>
    <label class="choice">Tag
      <Select wrap bind:value={store.tag}>
        <option value="">All tags</option>
        {#each tags as tag (tag)}<option value={tag}>{tag}</option>{/each}
      </Select>
    </label>
    <p class="shown" role="status">{shown} {shown === 1 ? 'entry' : 'entries'}</p>
    {#if shown > 0 && !store.unfiltered}
      <FormButton reflow size="sm" tone="ghost" onclick={() => store.clearFilters()}>Clear filters</FormButton>
    {/if}
  </div>
  {#if shown === 0}
    <EmptyState title="No entry matches the search" line="Clear the filters to see the full catalogue.">
      {#snippet action()}
        <FormButton reflow size="sm" onclick={() => { store.clearFilters(); }}>Clear filters</FormButton>
      {/snippet}
    </EmptyState>
  {:else}
    {#if refresh}
      <div class="columns" aria-hidden="true">
        <span>Recipe</span><span>Tier</span><span>Version</span><span>Network ports</span><span>Image match</span>
      </div>
    {/if}
    <ul class="groups" bind:this={list}>
      {#each groups as group (group.category)}
        <li>
          <h4 class="head">{group.category}<span class="count">{group.entries.length}</span></h4>
          <ul class="entries">
            {#each group.entries as entry (entry.id)}
              <li>
                <button type="button" class="entry" aria-pressed={entry.id === store.selected} onkeydown={(event) => void arrow(event)} onclick={(event) => { activate(entry.id, event.currentTarget); }}>
                  {#if refresh}
                    <RecipeRow {entry} {machines} />
                  {:else}
                  <BrandMark mark={entryMark(entry)} />
                  <span class="name">{entry.name}{#if entry.class === 'SHELL'}<span class="mark">Shell</span>{/if}{#if unreviewed(entry)}<span class="mark">Not reviewed</span>{/if}</span>
                  <span class="mark">{TIER_LABELS[entry.tier]}</span>
                  <span class="line">{entry.description}</span>
                  <span class="line">{facts(entry)}</span>
                  {#if entry.class === 'SHELL'}<span class="line quiet">{SHELL_REASON}</span>{/if}
                  {/if}
                </button>
              </li>
            {/each}
          </ul>
        </li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  .list {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-block-size: 0;
    min-inline-size: 0;
    container-type: inline-size;
    padding-block-start: var(--space-4);
    border: var(--border-thin) solid var(--border-subtle);
    overflow: hidden;
    border-radius: var(--radius-lg);
    background: var(--surface-raised);
  }

  .inventory { border: 0; border-radius: 0; background: none; }
  .inventory .groups { max-block-size: 70dvh; }
  .inventory .entry, .columns {
    grid-template-columns: minmax(0, 2.5fr) repeat(4, minmax(0, 1fr));
    gap: var(--space-3);
    overflow-wrap: anywhere;
    font-variant-numeric: tabular-nums;
  }
  .columns {
    display: grid;
    align-items: end;
    padding: var(--space-2) var(--space-4);
    font-size: var(--text-sm);
    color: var(--text-secondary);
  }
  @container (max-width: 44rem) {
    .columns { display: none; }
    .inventory .entry { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  }
  .tools {
    padding-inline: var(--space-4);
  }

  .choice {
    display: inline-flex;
    min-inline-size: 0;
    max-inline-size: 100%;
    align-items: center;
    gap: var(--space-2);
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .results {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: start;
    gap: var(--space-2);
    padding-inline: var(--space-4);
  }

  .shown {
    margin: 0;
    margin-inline-start: auto;
    color: var(--text-secondary);
    font-size: var(--text-sm);
    font-variant-numeric: tabular-nums;
  }

  .groups,
  .entries {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .groups {
    padding-block-end: var(--space-1);
    flex: 1;
    min-block-size: 0;
    overflow: auto;
  }

  .head {
    position: sticky;
    inset-block-start: 0;
    z-index: var(--layer-sticky);
    display: flex;
    gap: var(--space-3);
    margin: 0;
    padding: var(--space-2) var(--space-4);
    overflow-wrap: anywhere;
    background: var(--surface-base);
    color: var(--text);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  .count {
    color: var(--text-secondary);
    font-variant-numeric: tabular-nums;
  }

  /* As a model of the Library (Frame 9): the mark beside the lines, the tier at the end of the first. */
  .entry {
    display: grid;
    grid-template-columns: var(--control-md) minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--space-1) var(--space-3);
    inline-size: 100%;
    min-block-size: var(--control-lg);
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

  .list:not(.inventory) .entry > :global(:first-child) {
    grid-row: span 3;
    align-self: start;
  }

  .entry:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: calc(-1 * var(--border-focus));
  }

  .entry:hover {
    background: var(--surface-hover);
  }

  .entry[aria-pressed='true'] {
    background: var(--surface-selected);
    box-shadow: inset var(--border-focus) 0 var(--accent);
  }

  .name {
    display: flex;
    flex-wrap: wrap;
    min-inline-size: 0;
    overflow-wrap: anywhere;
    font-size: var(--text-md);
    align-items: center;
    gap: var(--space-2);
    font-weight: var(--weight-medium);
  }

  .line {
    grid-column: 2 / -1;
    overflow: hidden;
    color: var(--text-secondary);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .quiet {
    color: var(--text-tertiary);
  }

  /* A neutral mark, as the mark of an image in the list of containers: the tier and the class are not a status. */
  .mark {
    flex: none;
    font-size: var(--text-sm);
    padding: 0 var(--space-2);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-pill);
    color: var(--text-secondary);
    font-weight: var(--weight-regular);
    white-space: nowrap;
  }
  @container (max-width: 28rem) {
    .entry {
      grid-template-columns: var(--control-md) minmax(0, 1fr);
    }

    .line { white-space: normal; overflow-wrap: anywhere; }

    .entry > .mark {
      grid-column: 2;
      justify-self: start;
    }
  }

  @container (min-width: 50rem) {
    .list:not(.inventory) .entries {
      display: grid;
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }

    .entries > li:last-child:nth-child(odd) { grid-column: 1 / -1; }

    .entry {
      block-size: 100%;
    }
  }

  /* A stacked picker uses the dialog body as its single scrolling area. */
  @container catalogue-picker (max-width: 46rem) {
    .groups { flex: none; overflow: visible; }
  }

  @container (max-width: 19rem) {
    .tools, .results, .entry, .head { padding-inline: var(--space-2); }
    .choice { display: grid; grid-template-columns: minmax(0, 1fr); inline-size: 100%; }
    .tools :global(.segmented button) {
      flex-basis: 100%;
      white-space: normal;
      min-inline-size: 0;
      overflow-wrap: anywhere;
      min-block-size: var(--target-min-touch);
      block-size: auto;
    }
    .head { position: static; }
    .inventory .groups { flex: none; max-block-size: none; overflow: visible; }
    .entry { line-height: var(--leading-tight); }
    .inventory .entry { gap: var(--space-1); padding-block: var(--space-2); }
    .entry, .inventory .entry { grid-template-columns: minmax(0, 1fr); }
    .list:not(.inventory) .entry > :global(:first-child) { display: none; }
    .entry > .mark, .line { grid-column: 1; }
    .mark { white-space: normal; overflow-wrap: anywhere; }
  }
</style>
