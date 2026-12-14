<script lang="ts">
  import EmptyState from '$lib/states/EmptyState.svelte';
  import ErrorState from '$lib/states/ErrorState.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import LoadingState from '$lib/states/LoadingState.svelte';
  import Notice from '$lib/states/Notice.svelte';
  import AddRoute from './AddRoute.svelte';
  import type { AddCalls } from './adding/api';
  import AddRouteForm from './adding/AddRouteForm.svelte';
  import { RouteAdding } from './adding/store.svelte';
  import RouteDetails from './RouteDetails.svelte';
  import RouteList from './RouteList.svelte';
  import { NOT_LINUX } from './route';
  import type { RoutesStore } from './store.svelte';

  /**
   * Task H21: the body of the section Routes of Hosting (mockup routes, Frames 1, 1b and 3). The hub is the proxy; each
   * route sends a name to one application on one machine. Add a route is the main action of the toolbar of the list (HSE-021), and of the empty list.
   */
  const { store, adder, now }: { store: RoutesStore; adder: AddCalls; now?: () => Date } = $props();
  const shown = $derived(store.shown);
  // A new draft each time Add a route opens.
  const adding = $derived(store.adding ? new RouteAdding(adder, store.hosted, (added) => { store.added(added); }) : null);
  $effect(() => {
    void store.open();
  });
</script>

<div class="routes">
  {#if store.removalNote !== ''}<p class="note" role="status">{store.removalNote}</p>{/if}
  {#if store.notLinux}
    <Notice tone="warning" title={NOT_LINUX} />
  {:else if store.status === 'failed'}
    <ErrorState message={store.problem} onRetry={() => void store.load()} />
  {:else if store.status !== 'ready'}
    <LoadingState label="Loading the routes" />
  {:else if adding !== null}
    <AddRouteForm {adding} oncancel={() => { store.adding = false; }} />
  {:else if shown !== null}
    <RouteDetails {store} route={shown} {now} />
  {:else if store.selected !== null}
    <EmptyState title="Route unavailable" line="Open another route from the inventory for this sign-in.">
      {#snippet action()}<FormButton onclick={() => { store.select(null); }}>Back to routes</FormButton>{/snippet}
    </EmptyState>
  {:else if store.routes.length === 0}
    <EmptyState
      title="No routes yet"
      line="A route sends a name of yours, for example photos.example.com, to one application on one of your machines. The hub is the proxy and gets the certificate. A new route is private: only your devices on the network of Anima reach it, until you make it public."
    >
      {#snippet action()}<AddRoute onadd={() => { store.adding = true; }} />{/snippet}
    </EmptyState>
    <p class="note">Adding the first route turns on the proxy of the hub. Until then nothing listens for the internet.</p>
  {:else}
    <p class="note">The hub is the proxy: each route sends a name of yours to one application on one machine.</p>
    <RouteList {store} {now} />
    {#if store.hosted}
      <p class="note">Streams of TCP and UDP need a hub that you host: this hub is hosted by Anima.ing, and its front door has no address of its own for this hub yet.</p>
    {/if}
  {/if}
</div>

<style>
  .routes {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding-block: var(--space-3);
    min-inline-size: 0;
  }

  .note {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

</style>
