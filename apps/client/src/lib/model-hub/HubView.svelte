<script lang="ts">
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
  let first = $state<number | null>(30);
  let form = $state<HTMLFormElement>();
  let detail = $state<HTMLElement>();
  let returnTo = $state<HTMLButtonElement>();
  let importing = $state<string | null>(null);

  function submit(event: SubmitEvent): void {
    event.preventDefault();
    if (typeof first !== 'number' || !Number.isInteger(first) || first < 1 || first > 50) return;
    store.first = first;
    void store.search();
  }

  async function choose(name: string, control: HTMLButtonElement): Promise<void> {
    store.selected = name;
    await tick();
    if (detail === undefined || form === undefined || detail.getBoundingClientRect().left >= form.getBoundingClientRect().right) return;
    returnTo = control;
    await tick();
    detail?.focus({ preventScroll: true });
    detail?.scrollIntoView({ block: 'start' });
  }

  function back(): void {
    (returnTo?.isConnected === true ? returnTo : form?.querySelector('input'))?.focus();
    returnTo = undefined;
  }

  async function findFeatured(name: string, control: HTMLButtonElement): Promise<void> {
    if (!store.results.some((entry) => entry.repository === name)) {
      store.text = name.slice(name.indexOf('/') + 1);
      await store.search();
    }
    if (store.results.some((entry) => entry.repository === name)) await choose(name, control);
    else form?.querySelector('input')?.focus();
  }
</script>

<div class="browser">
<div class="split">
  <section class="pane" aria-label="Models on Hugging Face">
    <form class="tools" role="search" bind:this={form} onsubmit={submit}>
      <div class="query">
        <Input icon="carbon:search" type="search" maxlength={80} placeholder="Model or repository name" aria-label="Search Hugging Face" bind:value={store.text} />
        <FormButton tone="primary" type="submit" size="sm" disabled={!store.settingsLoaded}>Search</FormButton>
      </div>
      <div class="filters">
        <label class="scope">
          <span>Search scope</span>
          <Select bind:value={store.scope}>
            <option value="APPROVED">Approved publishers</option>
            {#if store.settings.community}<option value="COMMUNITY">Community</option>{/if}
          </Select>
        </label>
        <label>
          <span>Sort</span>
          <Select bind:value={store.sort}>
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
      <RepositoryList {store} repositories={store.results} onselect={(name, control) => void choose(name, control)} />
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
  <div class="detail">
    {#if store.repository !== undefined}
      <section class="selected" aria-label="Selected repository" tabindex="-1" bind:this={detail}>
        {#if returnTo !== undefined}
          <div class="back"><FormButton size="sm" icon="carbon:arrow-left" onclick={back}>Back to results</FormButton></div>
        {/if}
        <RepositoryDetail {store} {library} onadd={(repository) => { importing = repository; }} />
      </section>
    {/if}
    {#if store.settingsLoaded}<CommunityPolicy {store} />{/if}
  </div>
</div>
</div>
{#if importing !== null}
  <RepositoryImport {store} {library} initialRepository={importing} onClose={() => { importing = null; }} />
{/if}

<style>
  .browser { container-type: inline-size; }
  .split {
    display: grid;
    grid-template-columns: minmax(20rem, 42%) minmax(0, 1fr);
    gap: var(--space-4);
    align-items: start;
  }

  .pane {
    min-inline-size: 0;
    border-radius: var(--radius-lg);
    background: var(--surface-raised);
  }

  .tools,
  .detail {
    display: grid;
    gap: var(--space-3);
    min-inline-size: 0;
  }

  .tools {
    padding: var(--space-4);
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
    scroll-margin-block-start: var(--space-4);
    gap: var(--space-2);
    min-inline-size: 0;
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

  @container (max-width: 43rem) {
    .split {
      grid-template-columns: minmax(0, 1fr);
    }

    .back {
      display: block;
    }
  }
</style>
