<script lang="ts">
  import { tick } from 'svelte';
  import { overlayCovers } from '$lib/overlay/overlay.svelte';
  import Workspace from '$lib/hosting/workspace/Workspace.svelte';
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
  import { NOT_LINUX, certificateGroups, kindAndAccess } from './route';
  import type { RoutesStore } from './store.svelte';

  /**
   * Task H21: the body of the section Routes of Hosting (mockup routes, Frames 1, 1b and 3). The hub is the proxy; each
   * route sends a name to one application on one machine. Add a route is the main action of the toolbar of the list (HSE-021), and of the empty list.
   */
  const { store, adder, now, embedded = false }: { embedded?: boolean;  store: RoutesStore; adder: AddCalls; now?: () => Date } = $props();
  let section: HTMLDivElement;
  function cancelDraft(event: MouseEvent): void {
    store.adding = false;
    if (event.detail === 0) void tick().then(() => section?.querySelector<HTMLButtonElement>('[data-add-route]')?.focus());
  }
  let removalStatus = $state<HTMLParagraphElement>();
  // Wait for the confirmation and inspector to release focus before revealing a new receipt.
  let announced = '';
  $effect(() => {
    const note = store.removalNote;
    const status = removalStatus;
    if (!status || !note || note === announced || store.status !== 'ready' || overlayCovers()) return;
    const frame = requestAnimationFrame(() => {
      announced = note;
      const active = document.activeElement;
      if (store.selected && store.selected !== store.removalRouteId) return;
      const returned = active instanceof HTMLElement && active.dataset.routeId === store.removalRouteId
        && status.parentElement?.contains(active);
      if (active !== document.body && active !== status && !returned) return;
      status.focus({ preventScroll: true });
      if (document.activeElement === status) status.scrollIntoView?.({ block: 'center' });
    });
    return () => cancelAnimationFrame(frame);
  });
  const shown = $derived(store.shown);
  const visible = $derived(store.view === 'certificates'
    ? certificateGroups(store.visible, now?.() ?? new Date()).flatMap((group) => group.routes) : store.visible);
  const index = $derived(visible.findIndex((route) => route.id === store.selected));
  function step(offset: number): void {
    store.select(visible[index + offset]?.id ?? null);
  }
  // A new draft each time Add a route opens.
  const adding = $derived(store.adding ? new RouteAdding(adder, store.hosted, (added) => { store.added(added); }) : null);
  $effect(() => {
    void store.open();
  });
</script>

<div class="routes" bind:this={section}>
  {#if store.removalNote !== ''}<p class="note" role="status" tabindex="-1" bind:this={removalStatus}>{store.removalNote}</p>{/if}
  {#if store.notLinux}
    <Notice tone="warning" title={NOT_LINUX} />
  {:else if store.status === 'failed'}
    <ErrorState message={store.problem} onRetry={() => void store.load()} />
  {:else if store.status !== 'ready'}
    <LoadingState label="Loading the routes" />
  {:else if adding !== null}
    <AddRouteForm {adding} oncancel={cancelDraft} />
  {:else if shown === null && store.selected !== null}
    <EmptyState title="Route unavailable" line="Open another route from the inventory for this sign-in.">
      {#snippet action()}<FormButton onclick={() => { store.select(null); }}>Back to routes</FormButton>{/snippet}
    </EmptyState>
  {:else if store.routes.length === 0}
    <EmptyState
      title="No routes yet"
      line="A new route is private by default. Choose a name, application and machine, then review what the Hub needs before it can serve traffic."
    >
      {#snippet action()}<AddRoute onadd={() => { store.adding = true; }} />{/snippet}
    </EmptyState>
    <p class="note">Adding a route does not verify domain ownership or approve public access.</p>
  {:else}
    {#if embedded}
      {#if shown}
        {#key shown.id}<RouteDetails {store} route={shown} {now} embedded full />{/key}
      {:else}
        <RouteList {store} {now} />
      {/if}
    {:else}
    <Workspace title={shown?.name ?? ''} identity={shown?.id} open={shown !== null}
      subtitle={shown ? kindAndAccess(shown) : undefined} onclose={() => store.select(null)}
      previous={index > 0 ? () => step(-1) : undefined}
      next={index >= 0 && index + 1 < visible.length ? () => step(1) : undefined}>
      <div class="list">
        <RouteList {store} {now} />
        {#if store.hosted}
          <p class="note">Streams of TCP and UDP need a hub that you host: this hub is hosted by Anima.ing, and its front door has no address of its own for this hub yet.</p>
        {/if}
      </div>
      {#snippet inspector(full: boolean)}
        {#if shown}
          {#if index < 0}<p class="note" role="status">This route is outside the current list filters.</p>{/if}
          {#key shown.id}<RouteDetails {store} route={shown} {now} {full} />{/key}
        {/if}
      {/snippet}
    </Workspace>
    {/if}
  {/if}
</div>

<style>
  .list,
  .routes {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    container-type: inline-size;
    min-inline-size: 0;
  }

  .note:focus {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-thin);
  }

  .note {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

</style>
