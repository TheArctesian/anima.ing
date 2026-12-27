<script lang="ts">
  import Versions from '$lib/updates/compatibility/Versions.svelte';
  import { tick } from 'svelte';
  import Workspace from '$lib/hosting/workspace/Workspace.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import BrandMark from '$lib/brands/BrandMark.svelte';
  import EmptyState from '$lib/states/EmptyState.svelte';
  import ErrorState from '$lib/states/ErrorState.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import LoadingState from '$lib/states/LoadingState.svelte';
  import CatalogueEntryPane from './CatalogueEntryPane.svelte';
  import { RecipeReview } from './plan/review.svelte';
  import CatalogueList from './CatalogueList.svelte';
  import { category, entryMark, featured, TIER_LABELS } from './entry';
  import { fits, installTarget, type CatalogueMachine } from './runs';
  import type { CatalogueStore } from './store.svelte';

  /**
   * Tasks H38, H39 and H55: the catalogue of applications that ships with Anima, the list on the left and the
   * description of the selected entry on the right. `machines` says where each program runs and where it can run
   * (HSE-023); `installOn` names the machine that the picker chose (HSE-022), where Install queues the entry (task H60).
   */
  const { store, machines = [], installOn = null, picker = false }: {
    store: CatalogueStore;
    picker?: boolean;
    machines?: readonly CatalogueMachine[];
    installOn?: { readonly id: string; readonly name: string } | null;
  } = $props();
  const shown = $derived(store.shown);
  const picks = $derived(picker || !store.unfiltered ? [] : featured(store.entries));
  let details = $state<HTMLElement>();
  const position = $derived(store.groups.flatMap((group) => group.entries).map((entry) => entry.id));
  const index = $derived(position.indexOf(shown?.id ?? ''));
  const review = $derived(store.status === 'ready' && shown ? new RecipeReview(shown.id, installOn?.id) : null);
  let opener: { id: string; button: HTMLButtonElement } | undefined;

  async function viewRecipe(id: string, button: HTMLButtonElement): Promise<void> {
    opener = { id, button };
    store.select(id);
    await tick();
    if (details !== undefined) details.scrollTop = 0;
    // A picker keeps its list in the same dialog. Move directly to the chosen recipe.
    if (picker && details) {
      details.focus({ preventScroll: true });
      details.scrollIntoView?.({ block: 'start' });
    } else if (details?.closest('[role="dialog"]') === null) details.focus({ preventScroll: true });
  }
  async function closeRecipe(): Promise<void> {
    const button = opener?.id === store.selected ? opener.button : undefined;
    opener = undefined;
    store.select(null);
    await tick();
    if (button?.isConnected) button.focus();
  }

  const machineFits = $derived(shown === null ? [] : fits(shown, machines, store.hardware));
</script>

<section class="catalogue" class:picker aria-label="Catalogue">
  {#if store.status === 'failed'}
    {#if store.incompatible}
      <ErrorState message="This hub does not support the catalogue request." onRetry={() => void store.load()}>
        {#snippet cause()}<Versions />{/snippet}
      </ErrorState>
    {:else}
      <ErrorState message={store.problem} onRetry={() => void store.load()} />
    {/if}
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
    {#snippet recipe(full: boolean)}
      {#if shown !== null && review}
        <div class="detail" data-recipe-detail bind:this={details} tabindex="-1" role="group" aria-label="{shown.name} recipe">
          {#key shown.id}
            <CatalogueEntryPane entry={shown} workspace={!picker} {full} {review} {machineFits} {machines} fixedPlanTarget={installOn} loadPlan={(entry, device) => store.plan(entry, device)} loadOverrides={(entry) => store.overrideAvailable(entry)} installOn={installTarget(machineFits, installOn)} installs={store.installs} onclose={() => void closeRecipe()} />
          {/key}
        </div>
      {/if}
    {/snippet}
    {#if picker}
      <div class="split" class:with-detail={shown !== null}>
        <CatalogueList {store} {machines} onopen={(id, button) => void viewRecipe(id, button)} />
        {@render recipe(false)}
      </div>
    {:else}
      <Workspace title={shown?.name ?? ''} subtitle={shown ? category(shown) : ''} identity={shown?.id ?? ''}
        open={shown !== null} onclose={() => void closeRecipe()} inspector={recipe}
        previous={index > 0 ? () => store.move(-1) : undefined}
        next={index >= 0 && index < position.length - 1 ? () => store.move(1) : undefined}>
        {#if picks.length > 0}
          <section class="featured" hidden={shown !== null} aria-label="Featured recipes">
            <h3>Featured recipes</h3>
            <ul class="picks">
              {#each picks as recipe (recipe.id)}
                <li>
                  <button type="button" aria-label="View {recipe.name} recipe" class="pick" onclick={(event) => void viewRecipe(recipe.id, event.currentTarget)}>
                    <BrandMark mark={entryMark(recipe)} />
                    <span class="recipe"><strong>{recipe.name}</strong><span>{recipe.description}</span></span>
                    <span class="tier">{TIER_LABELS[recipe.tier]} · {recipe.version}</span>
                    <span class="explore">View recipe <Icon name="carbon:arrow-right" size="sm" /></span>
                  </button>
                </li>
              {/each}
            </ul>
          </section>
        {/if}
        <CatalogueList {store} {machines} refresh onopen={(id, button) => void viewRecipe(id, button)} />
      </Workspace>
    {/if}
  {/if}
</section>

<style>
  .catalogue {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-inline-size: 0;
    container-type: inline-size;
  }

  .picker { flex: none; container-name: catalogue-picker; }

  .explore {
    display: inline-flex;
    grid-column: 3;
    grid-row: 1 / span 2;
    align-items: center;
    align-self: center;
    gap: var(--space-2);

    color: var(--accent);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  .featured h3 {
    margin: 0 0 var(--space-2);
    font-size: var(--text-md);
    font-weight: var(--weight-medium);
  }

  .picks {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 16rem), 1fr));
    gap: var(--space-3);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .pick {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    grid-template-rows: auto auto;
    align-items: start;
    gap: var(--space-1) var(--space-3);
    inline-size: 100%;
    block-size: 100%;
    padding: var(--space-4);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-lg);
    background: var(--surface-raised);
    color: var(--text);
    font: inherit;
    text-align: start;
    cursor: pointer;
  }

  .picks li { container-type: inline-size; }
  @container (max-width: 28rem) {
    .pick { grid-template-columns: auto minmax(0, 1fr); }
    .explore { grid-column: 2; grid-row: 3; margin-block-start: var(--space-1); }
  }

  @container (width < 19rem) {
    .detail :global(.pane:not(.workspace)) { padding: var(--space-2); }
  }

  .pick:hover {
    background: var(--surface-hover);
  }

  .pick:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-thin);
  }

  .recipe {
    display: grid;
    gap: var(--space-1);
    color: var(--text-secondary);
    font-size: var(--text-sm);
    overflow-wrap: anywhere;
  }

  .recipe strong {
    color: var(--text);
    font-size: var(--text-lg);
    font-weight: var(--weight-medium);
  }

  .tier {
    grid-column: 2;
    overflow-wrap: anywhere;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .split {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-4);
    align-items: start;
  }

  .with-detail {
    grid-template-columns: minmax(20rem, 2fr) minmax(0, 3fr);
  }

  .split > :global(*) {
    max-block-size: 70vh;
  }

  .detail {
    min-inline-size: 0;
    overflow: auto;
  }

  :global(.surface:has([data-hosting-sheet] [data-recipe-detail]) > h2) {
    overflow-wrap: anywhere;
    min-block-size: max(var(--target-min-touch), var(--space-8));
    padding-inline-end: max(var(--space-6), var(--target-min-touch));
  }

  :global(.surface:has([data-hosting-sheet] [data-recipe-detail]) > [data-dismiss]) {
    min-inline-size: var(--target-min-touch);
    min-block-size: var(--target-min-touch);
    inset-block-start: var(--space-5);
    inset-inline-end: var(--space-2);
  }

  @media (max-width: 390px) {
    :global(.surface[role="dialog"]:has([data-hosting-sheet] [data-recipe-detail])) {
      max-inline-size: 100%;
    }
  }

  .detail:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-thin);
    border-radius: var(--radius-lg);
  }

  @container (max-width: 46rem) {
    .with-detail {
      grid-template-columns: minmax(0, 1fr);
    }

    .split > :global(.list), .detail {
      max-block-size: none;
      overflow: visible;
    }
  }
</style>
