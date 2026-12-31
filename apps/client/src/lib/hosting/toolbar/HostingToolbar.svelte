<script lang="ts" generics="P extends string, S extends string">
  import { usePage } from '$lib/page/workspace/context';
  const panelPage = usePage();
  import type { Snippet } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import Segmented from '$lib/forms/segmented/Segmented.svelte';
  import { Clock } from './clock.svelte';
  import { opensSearch, readWords, type Choice, type MachineChoice, type Pill } from './toolbar';

  interface Props {
    /** The words of the search field, which are also its label. */
    find: string;
    search: string;
    onsearchkeydown?: (event: KeyboardEvent) => void;
    /** The pills with their counts and their name for a screen reader; none when the list has no choice. */
    pills?: readonly Pill<P>[];
    pillsLabel?: string;
    pill?: P;
    /** The machines of the choice Machine; the choice is left out when the list has none. */
    machines?: readonly MachineChoice[];
    machine?: string;
    sorts?: readonly Choice<S>[];
    sort?: S;
    /** The choices of the list that come between Sort and the main action. */
    extra?: Snippet;
    switcher?: Snippet;
    action?: Snippet;
    /** The time of the last read, in milliseconds since the epoch; Refresh and the time are left out without `onrefresh`. */
    readAt?: number | null;
    busy?: boolean;
    fleet?: boolean;
    onrefresh?: () => void;
  }

  let {
    find,
    search = $bindable(),
    onsearchkeydown,
    pills,
    pillsLabel = 'Show',
    pill = $bindable(),
    machines,
    machine = $bindable(''),
    sorts,
    sort = $bindable(),
    extra,
    switcher,
    action,
    readAt = null,
    busy = false,
    fleet = false,
    onrefresh,
  }: Props = $props();

  const id = $props.id();
  const inventory = $derived(switcher !== undefined && machines !== undefined);
  const clock = new Clock();
  const words = $derived(readWords(readAt, clock.now));
  const AGE_MS = 15_000;

  $effect(() => {
    if (onrefresh === undefined) return;
    const timer = setInterval(() => { clock.tick(); }, AGE_MS);
    return () => {
      clearInterval(timer);
    };
  });

  /** HSE-021: `/` opens the search, unless a field has the focus or a dialog over the list is open. */
  function slash(event: KeyboardEvent): void {
    if (!panelPage.active) return;
    const field = document.getElementById(`${id}-search`);
    if (field === null || !opensSearch(event, document.activeElement)) return;
    const dialog = document.querySelector('[aria-modal="true"]');
    if (dialog !== null && !dialog.contains(field)) return;
    event.preventDefault();
    field.focus();
  }
</script>

<svelte:window onkeydown={slash} />

<!-- HSE-021: one toolbar in one order for each list of Hosting: pills, search, Machine, Sort, main action, last read. -->
<div class="toolbar" class:inventory class:fleet role="toolbar" aria-label="{find}, choices and Refresh">
  {#if pills !== undefined && pill !== undefined}
    <Segmented label={pillsLabel} size="sm" options={pills} bind:value={pill} />
  {/if}
  {@render switcher?.()}
  <span class="search">
    <label class="hidden" for="{id}-search">{find}</label>
    <Input id="{id}-search" type="search" icon="carbon:search" placeholder={find} aria-keyshortcuts="/" bind:value={search} onkeydown={onsearchkeydown} />
  </span>
  {#if machines !== undefined}
    <label class="choice"><span class:hidden={inventory}>Machine</span>
      <Select bind:value={machine}>
        <option value="">All machines</option>
        {#each machines as each (each.id)}<option value={each.id}>{each.name}</option>{/each}
      </Select>
    </label>
  {/if}
  {#if sorts !== undefined && sort !== undefined}
    <label class="choice"><span class:hidden={inventory}>Sort</span>
      <Select bind:value={sort}>
        {#each sorts as each (each.value)}<option value={each.value}>{each.label}</option>{/each}
      </Select>
    </label>
  {/if}
  {#if !inventory}
    {@render extra?.()}
    <span class="grow"></span>
    {@render action?.()}
  {:else}
    {#if !fleet && onrefresh !== undefined}<FormButton icon="carbon:renew" label="Refresh" {busy} onclick={onrefresh} />{/if}
    {@render action?.()}
    <div class="secondary">
      {#if fleet && onrefresh !== undefined}<FormButton size="sm" icon="carbon:renew" label="Refresh" {busy} onclick={onrefresh} />{/if}
      {#if onrefresh !== undefined}<span class="read">{words}</span>{/if}
      {@render extra?.()}
    </div>
  {/if}
  {#if onrefresh !== undefined && !inventory}
    <span class="read">{words}</span>
    <FormButton size="sm" icon="carbon:renew" {busy} onclick={onrefresh}>Refresh</FormButton>
  {/if}
</div>

<style>
  .toolbar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
  }

  .inventory {
    display: grid;
    grid-template-columns: minmax(0, 1.5fr) minmax(0, 1fr) minmax(0, 0.8fr) auto auto;
    gap: var(--space-3);
    margin-block-end: var(--space-2);
  }

  .inventory :global(.segmented) { inline-size: fit-content; max-inline-size: 100%; }
  .inventory :global(.segmented:first-child) { grid-area: 1 / 1 / 2 / 4; }
  .inventory :global(.segmented:nth-child(2)) { grid-area: 1 / 3 / 2 / -1; justify-self: end; }
  .inventory .choice, .inventory .search { min-inline-size: 0; inline-size: auto; }
  .inventory .search :global(.with-icon), .inventory .choice :global(.select) { inline-size: 100%; }
  .inventory .search { grid-column: 1; }

  .secondary {
    grid-column: 1 / -1;
    display: flex;
    gap: var(--space-2);
    align-items: center;
    flex-wrap: wrap;
  }

  .secondary .read { margin-inline-end: auto; }

  .fleet {
    display: flex;
    gap: var(--space-2);
    margin-block-end: var(--space-3);
  }
  .fleet :global(.segmented:first-child) { margin-inline-end: auto; }
  .fleet .search { flex: 1 1 10rem; max-inline-size: 16rem; }
  @container (min-width: 29rem) and (max-width: 43rem) {
    .fleet :global(.segmented:first-child) { flex-basis: 100%; }
  }
  .fleet .secondary {
    flex: 1 0 100%;
    column-gap: var(--space-4);
    row-gap: var(--space-1);
  }

  .fleet .secondary :global(a) {
    display: inline-flex;
    align-items: center;
    min-block-size: var(--target-min-desktop);
  }

  @container (max-width: 50rem) {
    .fleet .secondary {
      display: grid;
      grid-template-columns: auto minmax(0, 1fr);
      column-gap: var(--space-2);
      justify-items: start;
    }
    .fleet .secondary :global(button:not(.icon-only)) { max-inline-size: 100%; white-space: normal; block-size: auto; }
  }
  .fleet .choice { max-inline-size: 11rem; }
  .fleet .secondary .read { margin-inline-end: auto; }


  @container (max-width: 40rem) {
    .inventory { display: flex; gap: var(--space-2); }
    .inventory .search { flex-basis: 100%; }
    .inventory .choice { flex: 1 0 calc(var(--space-16) + var(--space-6)); }
    .inventory .choice:first-of-type { flex: 2 0 calc(var(--space-16) * 2); }
    .secondary { flex-basis: 100%; }
    .toolbar :global(.segmented) { max-inline-size: 100%; flex-wrap: wrap; block-size: auto; }
    .toolbar :global(.segmented button) { min-block-size: var(--target-min-desktop); padding-inline: var(--space-2); }
  }

  /* Keep the three controls together while the labels fit, then wrap Sort. */
  @media (min-width: 768px) {
    @container (max-width: 40rem) {
      .inventory.fleet .search { flex-basis: min(100%, 14.25rem); }
      .inventory.fleet .choice { flex-basis: min(100%, 6.25rem); }
      .inventory.fleet .choice:first-of-type { flex-basis: min(100%, 10rem); }
    }
  }

  .search {
    inline-size: calc(var(--space-16) * 4);
    max-inline-size: 100%;
  }

  .grow {
    flex: 1;
  }

  .choice {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .read {
    color: var(--text-secondary);
    font-size: var(--text-sm);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .hidden {
    position: absolute;
    inline-size: 1px;
    block-size: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }

  /* HSE-012: on a phone the parts fill whole rows: the pills, the search, the choices with Refresh, then the rest. */
  @media (max-width: 767.98px) {
    .toolbar, .toolbar.fleet { display: flex; gap: var(--space-2); }
    .toolbar > :global(.segmented), .toolbar .search { flex: 1 0 100%; max-inline-size: none; }
    .toolbar :global(.segmented) { flex-wrap: wrap; block-size: auto; }
    .toolbar :global(.segmented button) {
      flex: 1 1 auto;
      justify-content: center;
      min-inline-size: var(--target-min-touch);
      min-block-size: var(--target-min-touch);
    }
    .toolbar .search :global(.with-icon) { inline-size: 100%; }
    .toolbar .choice { flex: 1 1 9rem; min-inline-size: 0; max-inline-size: none; }
    .toolbar.fleet .choice { flex-basis: 6rem; }
    .toolbar.fleet .choice:first-of-type { flex-basis: 7.5rem; }
    .toolbar .choice > :global(.select) { flex: 1; min-inline-size: 0; }
    .toolbar .choice > span:first-child {
      position: absolute;
      inline-size: 1px;
      block-size: 1px;
      overflow: hidden;
      clip-path: inset(50%);
    }
    .grow { display: none; }
    .toolbar .secondary { display: contents; }
    .toolbar .secondary .read { flex: 1 0 100%; }
    .read { margin-inline-end: auto; }
    .toolbar .secondary > :global(:is(a, button):not(.icon-only)) {
      flex: 1 1 calc(50% - var(--space-2));
      min-inline-size: 0;
      block-size: auto;
      min-block-size: var(--target-min-touch);
      text-align: center;
      white-space: normal;
    }
  }
</style>
