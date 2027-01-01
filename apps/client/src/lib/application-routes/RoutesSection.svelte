<script lang="ts">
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
  import Modal from '$lib/forms/modal/Modal.svelte';
  import { RouteAdding } from './adding/store.svelte';
  import RouteDetails from './RouteDetails.svelte';
  import DnsDialogs from './domains/dialogs/DnsDialogs.svelte';
  import DomainsPanel from './domains/DomainsPanel.svelte';
  import type { DomainsStore } from './domains/store.svelte';
  import WaitingChanges from './domains/WaitingChanges.svelte';
  import HostsPanel from './hosts/HostsPanel.svelte';
  import RouteViews from './hosts/RouteViews.svelte';
  import { inOrder } from './hosts/views';
  import { NOT_LINUX, kindAndAccess } from './route';
  import type { RoutesStore } from './store.svelte';

  /**
   * Task H21: the body of the section Routes of Hosting (mockup routes, Frames 1, 1b and 3). The hub is the proxy; each
   * route sends a name to one application on one machine. Add a route is the main action of the toolbar of the list (HSE-021), and of the empty list.
   */
  interface Props {
    store: RoutesStore;
    adder: AddCalls;
    /** The connected DNS accounts; left out where the page of one machine shows its routes. */
    dns?: DomainsStore;
    /** The address of the hub, for an approval in a browser. */
    origin?: string;
    embedded?: boolean;
    now?: () => Date;
  }

  const { store, adder, dns, origin = '', now = () => new Date(), embedded = false }: Props = $props();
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
  const visible = $derived(inOrder(store.visible, store.view, now()));
  const index = $derived(visible.findIndex((route) => route.id === store.selected));
  function step(offset: number): void {
    store.select(visible[index + offset]?.id ?? null);
  }
  const START = { hosts: 'WEB', domains: 'WEB', certificates: 'WEB', redirects: 'REDIRECT', streams: 'TCP_STREAM' } as const;
  // A new draft each time Add a route opens.
  const adding = $derived(store.adding ? new RouteAdding(adder, store.hosted, (added) => {
    store.added(added);
    void dns?.propose(added.route, store.routes);
  }, START[store.view]) : null);
  const names = $derived([...new Set(dns?.domains.map((domain) => domain.name) ?? [])].toSorted((a, b) => a.localeCompare(b)));

  function leaveForm(): void {
    if (adding?.sending !== true) store.adding = false;
  }

  $effect(() => {
    void store.open();
    if (dns?.status === 'idle') void dns.load();
  });
  // The records say why a name is not proven, so they are read for the domains of those names only.
  $effect(() => {
    if (dns?.status !== 'ready') return;
    for (const { name, proof } of store.routes) {
      const domain = proof === 'PROVEN' ? undefined : dns.holder(name);
      if (domain) void dns.readRecords(domain);
    }
  });
</script>

<div class="routes" class:fill={!embedded}>
  {#if store.removalNote !== ''}<p class="note" role="status" tabindex="-1" bind:this={removalStatus}>{store.removalNote}</p>{/if}
  {#if dns && dns.note !== ''}<p class="offer" role="status">{dns.note}</p>{/if}
  {#if dns}
    <WaitingChanges {dns} {now} />
    {#if dns.status === 'ready' && dns.accounts.length === 0 && store.view !== 'domains' && dns.providers[0]}
      {@const provider = dns.providers[0]}
      <div class="offer">
        <div><b>Connect {provider.name}</b><p class="note">See all your domains, and let Anima add the DNS record for each new route.</p></div>
        <FormButton tone="primary" onclick={() => { dns.dialog = { kind: 'connect', provider, replaces: null }; }}>Connect</FormButton>
      </div>
    {/if}
  {/if}
  {#if embedded}<RouteViews {store} />{/if}
  {#if dns && store.view === 'domains'}
    <DomainsPanel {dns} routes={store.routes} onadd={(domain) => { store.add(domain); }} />
  {:else if store.notLinux}
    <Notice tone="warning" title={NOT_LINUX} />
  {:else if store.status === 'failed'}
    <ErrorState message={store.problem} onRetry={() => void store.load()} />
  {:else if store.status !== 'ready'}
    <LoadingState label="Loading the routes" />
  {:else if shown === null && store.selected !== null}
    <EmptyState title="Route unavailable" line="Open another route from the inventory for this sign-in.">
      {#snippet action()}<FormButton onclick={() => { store.select(null); }}>Back to routes</FormButton>{/snippet}
    </EmptyState>
  {:else if store.routes.length === 0}
    <EmptyState
      title="No routes yet"
      line="A new route is private by default. Choose a name, application and machine, then review what the Hub needs before it can serve traffic."
    >
      {#snippet action()}<AddRoute onadd={() => { store.add(); }} />{/snippet}
    </EmptyState>
    <p class="note">Adding a route does not verify domain ownership or approve public access.</p>
  {:else}
    {#if embedded}
      {#if shown}
        {#key shown.id}<RouteDetails {store} route={shown} {now} embedded full />{/key}
      {:else}
        <HostsPanel {store} {dns} {now} fill={!embedded} />
      {/if}
    {:else}
    <Workspace title={shown?.name ?? ''} identity={shown?.id} open={shown !== null}
      subtitle={shown ? kindAndAccess(shown) : undefined} onclose={() => store.select(null)}
      previous={index > 0 ? () => step(-1) : undefined}
      next={index >= 0 && index + 1 < visible.length ? () => step(1) : undefined}>
      <div class="list">
        <HostsPanel {store} {dns} {now} fill={!embedded} />
        {#if store.hosted}
          <p class="note">Streams of TCP and UDP need a hub that you host: this hub is hosted by Anima.ing, and its front door has no address of its own for this hub yet.</p>
        {/if}
      </div>
      {#snippet inspector(full: boolean)}
        {#if shown}
          {#if index < 0}<p class="note" role="status">This route is outside the current list filters.</p>{/if}
          {#key shown.id}<RouteDetails {store} {dns} route={shown} {now} {full} />{/key}
        {/if}
      {/snippet}
    </Workspace>
    {/if}
  {/if}
</div>

<Modal open={adding !== null} title="Add a route" onClose={leaveForm} closeOnScrim={false} dismissible reflow solid lowered width={9}>
  {#if adding !== null}<AddRouteForm {adding} domains={names} domain={store.addingAt} oncancel={leaveForm} />{/if}
</Modal>
{#if dns}<DnsDialogs {dns} {origin} onconnected={() => { store.show('domains'); }} />{/if}

<style>
  .offer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-4);
    padding: var(--space-3) var(--space-4);
    border-radius: var(--radius-control);
    background: var(--accent-tint);
  }

  .offer > :global(button) { flex: none; }
  p.offer { margin: 0; }
  .offer b { font-weight: var(--weight-medium); }

  .list,
  .routes {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    container-type: inline-size;
    min-inline-size: 0;
  }

  /* The panel reaches the end of the window, below the title line and above the end of the page. */
  @media (min-width: 768px) {
    .fill { min-block-size: calc(100dvh - var(--space-16) * 2); }
    .fill > :global(.workspace), .fill :global(.inventory:not([hidden])) { display: flex; flex-direction: column; flex: 1; }
    .fill > :global(.workspace > .split) { flex: 1; }
    .fill :global(.split > .inventory) { align-self: stretch; }
    .fill .list { flex: 1; }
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
