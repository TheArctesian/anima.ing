<script lang="ts">
  import Workspace from '$lib/hosting/workspace/Workspace.svelte';
  import Segmented from '$lib/forms/segmented/Segmented.svelte';
  import { tick } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import ErrorState from '$lib/states/ErrorState.svelte';
  import LoadingState from '$lib/states/LoadingState.svelte';
  import type { LibraryStore } from '$lib/model-library/store.svelte';
  import type { ModelHubSort } from './api';
  import CommunityPolicy from './CommunityPolicy.svelte';
  import FeaturedRepositories from './FeaturedRepositories.svelte';
  import RepositoryImport from './RepositoryImport.svelte';
  import RepositoryDetail from './RepositoryDetail.svelte';
  import RepositoryList from './RepositoryList.svelte';
  import type { HubStore } from './store.svelte';

  const { store, library }: { store: HubStore; library: LibraryStore } = $props();
  const SORTS: readonly { value: ModelHubSort; label: string }[] = [
    { value: 'DOWNLOADS', label: 'Downloads' },
    { value: 'LIKES', label: 'Likes' },
    { value: 'TRENDING', label: 'Trending' },
    { value: 'NEWEST', label: 'Newest' },
  ];
  let returnTo = $state<HTMLButtonElement>();
  let filter = $state<'all' | 'approved' | 'review'>('all');
  const approved = $derived(store.results.filter((entry) => entry.approved).length);
  const visible = $derived(store.results.filter((entry) => filter === 'all' || entry.approved === (filter === 'approved')));
  const index = $derived(visible.findIndex((entry) => entry.repository === store.selected));
  let reviewed = $state('');
  const open = $derived(!!returnTo && reviewed === store.selected && index >= 0);
  function move(offset: number): void {
    const row = visible[index + offset];
    if (row) { reviewed = row.repository; store.selected = row.repository; }
  }
  let first = $state<number | null>(30);
  let form = $state<HTMLFormElement>();
  let detail = $state<HTMLElement>();
  let importing = $state<string | null>(null);

  function submit(event: SubmitEvent): void {
    event.preventDefault();
    if (typeof first !== 'number' || !Number.isInteger(first) || first < 1 || first > 50) return;
    returnTo = undefined;
    filter = 'all';
    store.first = first;
    void store.search();
  }

  async function choose(name: string, control: HTMLButtonElement): Promise<void> {
    reviewed = name;
    store.selected = name;
    returnTo = control;
    await tick();
    detail?.focus({ preventScroll: true });
    detail?.scrollIntoView({ block: 'start' });
  }

  function back(): void {
    const target = returnTo;
    returnTo = undefined;
    // The full inspector hides the inventory until the next render.
    void tick().then(() => (target?.isConnected === true ? target : form?.querySelector('input'))?.focus());
  }

  async function findFeatured(name: string, control: HTMLButtonElement): Promise<void> {
    filter = 'all';
    if (!store.results.some((entry) => entry.repository === name)) {
      store.text = name.slice(name.indexOf('/') + 1);
      await store.search();
    }
    if (store.results.some((entry) => entry.repository === name)) await choose(name, control);
    else form?.querySelector('input')?.focus();
  }
</script>

<Workspace title={store.selected} sheetTitle="Model" identity={store.selected} subtitle={store.repository?.organisation}
  {open} onclose={back}
  previous={index > 0 ? () => move(-1) : undefined}
  next={index >= 0 && index + 1 < visible.length ? () => move(1) : undefined}>
  <section class="pane" aria-label="Models on Hugging Face">
    {#if store.status === 'ready'}
      <div class="totals">
        <span><b>{store.results.length}</b> {store.results.length === 1 ? 'repository' : 'repositories'}</span>
        <span><b>{store.results.length - approved}</b> from unapproved publishers</span>
      </div>
    {/if}
    <form class="tools" role="search" bind:this={form} onsubmit={submit}>
      <div class="query">
        <Input icon="carbon:search" type="search" maxlength={80} placeholder="Model or repository name" aria-label="Search Hugging Face" bind:value={store.text} />
        <FormButton tone="primary" type="submit" size="sm" disabled={!store.settingsLoaded}>Search</FormButton>
      </div>
      <div class="filters">
        <label class="scope">
          <span>Search scope</span>
          <Select wrap bind:value={store.scope}>
            <option value="APPROVED">Approved publishers</option>
            {#if store.settings.community}<option value="COMMUNITY">Community</option>{/if}
          </Select>
        </label>
        <label>
          <span>Sort</span>
          <Select wrap bind:value={store.sort}>
            {#each SORTS as sort (sort.value)}<option value={sort.value}>{sort.label}</option>{/each}
          </Select>
        </label>
        <label>
          <span>Limit</span>
          <Input type="number" bind:value={first} min={1} max={50} step={1} required />
        </label>
      </div>
      <div class="manual"><FormButton size="sm" icon="carbon:add" onclick={() => { importing = ''; }}>Add repository</FormButton></div>
    </form>

    <FeaturedRepositories repositories={store.settings.featured} onchoose={(name, control) => void findFeatured(name, control)} />

    {#if store.status === 'loading' && store.results.length === 0}
      <LoadingState label="Searching Hugging Face" />
    {:else if store.status === 'failed' && store.results.length === 0}
      <ErrorState message={store.problem} onRetry={() => void (store.settingsLoaded ? store.search() : store.load())} />
    {:else}
      {#if store.results.length}
        <Segmented reflow label="Publisher approval" size="sm"
          options={[{ value: 'all', label: 'All', count: store.results.length }, { value: 'approved', label: 'Approved', count: approved },
            { value: 'review', label: 'Unapproved', count: store.results.length - approved }]}
          bind:value={filter} onchange={() => { returnTo = undefined; }} />
        {#if !visible.length}<p role="status" class="note">No repositories match this publisher filter.</p>{/if}
      {/if}
      <RepositoryList {store} {open} repositories={visible} onselect={(name, control) => void choose(name, control)} />
      {#if store.status === 'ready' && store.results.length === 0}<p class="note">No matching repositories with supported files.</p>{/if}
      <p class="note" role="status">
        {#if store.status === 'loading'}Searching Hugging Face…
        {:else if store.status === 'failed'}{store.problem}
        {:else if store.readAt !== null}
          Read from Hugging Face at {new Date(store.readAt).toLocaleTimeString()}.
          {#if store.leftOut > 0} {store.leftOut} approved publishers were outside the search limit of eight.{/if}
        {/if}
      </p>
    {/if}
  </section>
  {#if store.settingsLoaded}<CommunityPolicy {store} />{/if}
  {#snippet inspector(full: boolean)}
    {#if store.repository !== undefined}
      <section class="selected" class:full aria-label="Selected repository" tabindex="-1" bind:this={detail}>
        <h2 class="identifier">{store.selected}</h2>
        {#if returnTo !== undefined}
          <div class="back"><FormButton size="sm" icon="carbon:arrow-left" onclick={back}>Back to results</FormButton></div>
        {/if}
        <RepositoryDetail {store} {library} onadd={(repository) => { importing = repository; }} />
      </section>
    {/if}
  {/snippet}
</Workspace>
{#if importing !== null}
  <RepositoryImport {store} {library} initialRepository={importing} onClose={() => { importing = null; }} />
{/if}

<style>
  .pane { min-inline-size: 0; container-type: inline-size; }
  .totals { display: flex; gap: var(--space-4); flex-wrap: wrap; margin-block-end: var(--space-3); font-size: var(--text-sm); color: var(--text-secondary); }
  b { color: var(--text); font-size: var(--text-md); }
  .tools {
    display: grid;
    align-items: end;
    gap: var(--space-2);
    min-inline-size: 0;
    padding-block-end: var(--space-3);
    border-block-end: var(--border-thin) solid var(--border-subtle);
  }

  .query {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: var(--space-2);
    align-items: center;
  }

  .filters {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 5rem;
    gap: var(--space-2);
  }

  .manual { justify-self: start; }

  .scope {
    grid-column: 1 / -1;
  }

  label {
    display: grid;
    gap: var(--space-1);
    color: var(--text-secondary);
    font-size: var(--text-xs);
  }

  .selected {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    scroll-margin-block-start: var(--space-4);
    gap: var(--space-2);
    min-inline-size: 0;
  }

  .identifier { display: none; }
  :global([data-hosting-sheet]) .identifier {
    display: block;
    margin: 0;
    font-family: var(--font-mono);
    font-size: var(--text-md);
    font-weight: var(--weight-medium);
    overflow-wrap: anywhere;
  }

  .selected:focus {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }

  .back {
    display: none;
  }

  .note {
    margin: 0;
    padding: var(--space-3) var(--space-4);
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .selected:not(.full) :global(.pane) { padding-inline: 0; background: transparent; }
  @container (min-width: 30rem) {
    .filters { grid-template-columns: minmax(0, 1fr) minmax(0, 0.8fr) 4rem; }
    .scope { grid-column: auto; }
  }
  @container (min-width: 42rem) {
    .tools { grid-template-columns: minmax(0, 1fr) auto; }
    .filters { grid-area: 2 / 1 / 3 / -1; }
  }
  @container (max-width: 43rem) {
    .back { display: block; }
    .back :global(button) {
      inline-size: 100%;
      min-block-size: var(--target-min-touch);
      block-size: auto;
      white-space: normal;
      padding-block: var(--space-2);
    }
  }

  @container (max-width: 24rem) {
    .tools, .query, .filters { grid-template-columns: minmax(0, 1fr); }
    .manual { justify-self: stretch; }
    .tools :global(button) {
      inline-size: 100%;
      white-space: normal;
      block-size: auto;
      padding-block: var(--space-2);
      min-block-size: var(--target-min-touch);
    }
  }
</style>
