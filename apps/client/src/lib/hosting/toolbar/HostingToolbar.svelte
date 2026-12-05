<script lang="ts" generics="P extends string, S extends string">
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
    action?: Snippet;
    /** The time of the last read, in milliseconds since the epoch; Refresh and the time are left out without `onrefresh`. */
    readAt?: number | null;
    busy?: boolean;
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
    action,
    readAt = null,
    busy = false,
    onrefresh,
  }: Props = $props();

  const id = $props.id();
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
<div class="toolbar" role="toolbar" aria-label="{find}, choices and Refresh">
  {#if pills !== undefined && pill !== undefined}
    <Segmented label={pillsLabel} size="sm" options={pills} bind:value={pill} />
  {/if}
  <span class="search">
    <label class="hidden" for="{id}-search">{find}</label>
    <Input id="{id}-search" type="search" icon="carbon:search" placeholder={find} aria-keyshortcuts="/" bind:value={search} onkeydown={onsearchkeydown} />
  </span>
  {#if machines !== undefined}
    <label class="choice">Machine
      <Select bind:value={machine}>
        <option value="">All machines</option>
        {#each machines as each (each.id)}<option value={each.id}>{each.name}</option>{/each}
      </Select>
    </label>
  {/if}
  {#if sorts !== undefined && sort !== undefined}
    <label class="choice">Sort
      <Select bind:value={sort}>
        {#each sorts as each (each.value)}<option value={each.value}>{each.label}</option>{/each}
      </Select>
    </label>
  {/if}
  {@render extra?.()}
  <span class="grow"></span>
  {@render action?.()}
  {#if onrefresh !== undefined}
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
</style>
