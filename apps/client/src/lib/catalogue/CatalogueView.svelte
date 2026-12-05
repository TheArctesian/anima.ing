<script lang="ts">
  import EmptyState from '$lib/states/EmptyState.svelte';
  import ErrorState from '$lib/states/ErrorState.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import LoadingState from '$lib/states/LoadingState.svelte';
  import CatalogueEntryPane from './CatalogueEntryPane.svelte';
  import CatalogueList from './CatalogueList.svelte';
  import { fits, installTarget, type CatalogueMachine } from './runs';
  import type { CatalogueStore } from './store.svelte';

  /**
   * Tasks H38, H39 and H55: the catalogue of applications that ships with Anima, the list on the left and the
   * description of the selected entry on the right. `machines` says where each program runs and where it can run
   * (HSE-023); `installOn` names the machine that the picker chose (HSE-022), where Install queues the entry (task H60).
   */
  const { store, machines = [], installOn = null }: {
    store: CatalogueStore;
    machines?: readonly CatalogueMachine[];
    installOn?: { readonly id: string; readonly name: string } | null;
  } = $props();
  const shown = $derived(store.shown);
  const machineFits = $derived(shown === null ? [] : fits(shown, machines));
</script>

<section class="catalogue" aria-label="Catalogue">
  {#if store.status === 'failed'}
    <ErrorState message={store.problem} onRetry={() => void store.load()} />
  {:else if store.status !== 'ready'}
    <LoadingState label="Loading the catalogue" />
  {:else if store.entries.length === 0}
    <EmptyState
      title="No apps to install yet"
      line="The catalogue shows the apps that Anima can install on a machine. This hub has no app to show now."
    >
      {#snippet action()}
        <FormButton onclick={() => void store.load()}>Check again</FormButton>
      {/snippet}
    </EmptyState>
  {:else}
    <p class="about">The applications that ship with Anima. The hub reads this list from its own program and connects to no machine.</p>
    <div class="split">
      <CatalogueList {store} {machines} refresh={installOn === null} />
      {#if shown !== null}
        <CatalogueEntryPane entry={shown} {machineFits} installOn={installTarget(machineFits, installOn)} installs={store.installs} onclose={() => { store.select(null); }} />
      {/if}
    </div>
  {/if}
</section>

<style>
  .catalogue {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-inline-size: 0;
  }

  .about {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  /* The list keeps its place when the description closes (Frame 3 of device-containers-v2). */
  .split {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-4);
    align-items: start;
  }

  /* Only the list and the description scroll, each in its own column. */
  .split > :global(*) {
    max-block-size: 70vh;
  }
</style>
