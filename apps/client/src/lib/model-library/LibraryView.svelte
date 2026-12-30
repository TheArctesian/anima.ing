<script lang="ts">
  import Workspace from '$lib/hosting/workspace/Workspace.svelte';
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
  let reviewed = $state('');
  const opened = $derived(reviewed !== '' && reviewed === store.selected);
  const index = $derived(store.results.findIndex(({ name }) => name === store.selected));
  function step(offset: number): void {
    const next = store.results[index + offset];
    if (next) { reviewed = next.name; store.select(next.name); }
  }
  let detail = $state<HTMLElement>();

  async function openModel(name: string): Promise<void> {
    reviewed = name;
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
  <Workspace title={store.selected} identity={store.selected} subtitle={store.model?.publisher ?? undefined}
    open={opened && !!store.model} onclose={() => { reviewed = ''; }}
    previous={index > 0 ? () => step(-1) : undefined}
    next={index >= 0 && index + 1 < store.results.length ? () => step(1) : undefined}>
    <ModelList {store} {opened} onopen={(name) => void openModel(name)} />
    {#snippet inspector(full: boolean)}
      {#if store.model}
        <div data-model-detail class="selected" class:full role="group" aria-label="{store.model.name} details" bind:this={detail}>
          {#if index < 0}<p role="status">This model is outside the current filters.</p>{/if}
          <ModelDetail {store} model={store.model} />
        </div>
      {/if}
    {/snippet}
  </Workspace>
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

  .selected { min-inline-size: 0; container-type: inline-size; }
  .selected:not(.full) :global(.pane) { padding-inline: 0; background: transparent; }

  /* Keep the gutter on wider inspectors. The sheet already respects safe areas. */
  @media (max-width: 390px) {
    :global(.surface[role="dialog"]:has([data-hosting-sheet] > [data-model-detail])) {
      max-inline-size: 100%;
    }

    :global(.body:has(> [data-hosting-sheet] > [data-model-detail])) {
      padding-inline: min(var(--space-2), 3vw);
    }
  }
</style>
