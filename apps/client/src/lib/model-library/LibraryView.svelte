<script lang="ts">
  import { resolve } from '$app/paths';
  import { tick } from 'svelte';
  import EmptyState from '$lib/states/EmptyState.svelte';
  import ErrorState from '$lib/states/ErrorState.svelte';
  import LoadingState from '$lib/states/LoadingState.svelte';
  import ModelDetail from './ModelDetail.svelte';
  import ModelList from './ModelList.svelte';
  import type { LibraryStore } from './store.svelte';

  /** The Library of Hosting (task L1-20): the list of the models beside the selected model (Frame 9 of the hosting mockup). */
  const { store }: { store: LibraryStore } = $props();
  let detail = $state<HTMLElement>();

  async function openModel(name: string): Promise<void> {
    store.select(name);
    await tick();
    detail?.querySelector('h2')?.focus();
  }
</script>

{#if store.deviceId !== undefined}
  <div class="target">
    <a href={resolve('/hosting/machines/[machine]', { machine: store.deviceId })}>Back to machine</a>
    <span>Fit estimates for this machine</span>
  </div>
{/if}

{#if store.status === 'failed'}
  <ErrorState message={store.problem} onRetry={() => void store.load()} />
{:else if store.status !== 'ready' && store.models.length === 0}
  <LoadingState label="Reading the library" />
{:else if store.models.length === 0}
  <EmptyState title="The library has no model" line="Add one from Hugging Face with anima model add and the name of its repository." />
{:else}
  <div class="library">
    <div class="split">
      <ModelList {store} onopen={(name) => void openModel(name)} />
      {#if store.model !== undefined}
        <div class="selected" role="group" aria-label="{store.model.name} details" bind:this={detail}>
          <ModelDetail {store} model={store.model} />
        </div>
      {/if}
    </div>
  </div>
{/if}

<style>
  .target {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2) var(--space-4);
    align-items: baseline;
    margin-block-end: var(--space-4);
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .target a { color: var(--accent); }

  .library {
    container-type: inline-size;
  }

  .selected {
    min-inline-size: 0;
  }

  .split {
    display: grid;
    grid-template-columns: calc(var(--space-16) * 4 + var(--space-10)) minmax(0, 1fr);
    gap: var(--space-4);
    align-items: start;
  }

  @container (max-width: 42rem) {
    .split {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
