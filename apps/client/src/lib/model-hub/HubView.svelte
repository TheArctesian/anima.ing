<script lang="ts">
  import Segmented from '$lib/forms/segmented/Segmented.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import ErrorState from '$lib/states/ErrorState.svelte';
  import LoadingState from '$lib/states/LoadingState.svelte';
  import type { LibraryStore } from '$lib/model-library/store.svelte';
  import type { ModelHubScope, ModelHubSort } from './api';
  import RepositoryDetail from './RepositoryDetail.svelte';
  import RepositoryList from './RepositoryList.svelte';
  import type { HubStore } from './store.svelte';

  /**
   * Hosting > Models > Hugging Face (task L1-NEW-browse of compute-plan.md; LIBM-004; Frame 14 of the hosting mockup): the
   * search of the approved organisations, or of each owner when the community search is on, the sort, the featured list of
   * Anima, and the selected repository with its add to the library, its variants, their fit and Pull.
   */
  const { store, library }: { store: HubStore; library: LibraryStore } = $props();
  const SORTS: readonly { value: ModelHubSort; label: string }[] = [
    { value: 'DOWNLOADS', label: 'Downloads' },
    { value: 'LIKES', label: 'Likes' },
    { value: 'TRENDING', label: 'Trending' },
    { value: 'NEWEST', label: 'Newest' },
  ];
  const scopes = $derived<{ value: ModelHubScope; label: string }[]>(
    store.settings.community ? [{ value: 'APPROVED', label: 'Approved' }, { value: 'COMMUNITY', label: 'Community' }] : [{ value: 'APPROVED', label: 'Approved' }],
  );
  let timer: ReturnType<typeof setTimeout> | undefined;

  function typed(): void {
    clearTimeout(timer);
    timer = setTimeout(() => void store.search(), 400);
  }
</script>

{#if store.status === 'failed' && store.results.length === 0}
  <ErrorState message={store.problem} onRetry={() => void store.load()} />
{:else}
  <div class="split">
    <section class="pane" aria-label="Models on Hugging Face">
      <form class="tools" role="search" onsubmit={(event) => { event.preventDefault(); clearTimeout(timer); void store.search(); }}>
        <Input icon="carbon:search" type="search" maxlength={80} placeholder="Search Hugging Face" aria-label="Search Hugging Face" bind:value={store.text} oninput={typed} />
        <div class="row">
          <Segmented label="Look at" size="sm" options={scopes} bind:value={store.scope} onchange={() => void store.search()} />
          <Select aria-label="Sort" bind:value={store.sort} onchange={() => void store.search()}>
            {#each SORTS as sort (sort.value)}<option value={sort.value}>{sort.label}</option>{/each}
          </Select>
        </div>
      </form>
      {#if store.status === 'loading' && store.results.length === 0}
        <LoadingState label="Searching Hugging Face" />
      {:else}
        <div class="list">
          <RepositoryList {store} title="Featured by Anima" repositories={store.featured} />
          <RepositoryList {store} title="Results" repositories={store.others} />
          {#if store.results.length === 0}<p class="note">Hugging Face found no model with GGUF, MLX or safetensors files.</p>{/if}
        </div>
        <p class="note" role="status">
          {#if store.status === 'failed'}{store.problem}{:else if store.readAt !== null}Read from Hugging Face at {new Date(store.readAt).toLocaleTimeString()}.{/if}
          {#if store.leftOut > 0} {store.leftOut} approved organisations were not searched: only 8 are.{/if}
        </p>
      {/if}
    </section>
    <RepositoryDetail {store} {library} />
  </div>
{/if}

<style>
  .split {
    display: grid;
    grid-template-columns: calc(var(--space-16) * 5 + var(--space-10)) minmax(0, 1fr);
    gap: var(--space-4);
    align-items: start;
  }

  .pane {
    display: flex;
    flex-direction: column;
    min-block-size: 0;
    overflow: hidden;
    border-radius: var(--radius-lg);
    background: var(--surface-raised);
  }

  .tools {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-3) var(--space-4);
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    align-items: center;
    justify-content: space-between;
  }

  .list {
    overflow-y: auto;
  }

  .note {
    margin: 0;
    padding: var(--space-3) var(--space-4);
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  @media (max-width: 900.98px) {
    .split {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
