<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import ConfirmModal from '$lib/forms/modal/ConfirmModal.svelte';
  import Notice from '$lib/states/Notice.svelte';
  import type { ApplicationRoute } from './api';
  import { makePublicRefusal, removalBody, removalDetails, routeChecks } from './checks';
  import DnsRecords from './DnsRecords.svelte';
  import { bytes, count, deviceName, kindAndAccess, serving, shownTime, target } from './route';
  import StatusWord from './StatusWord.svelte';
  import type { RoutesStore } from './store.svelte';

  /** Frame 3: the page of one route, read from the list. Check now and Remove call the hub; Make public stays off. */
  const { store, route, now = () => new Date() }: { store: RoutesStore; route: ApplicationRoute; now?: () => Date } = $props();
  const id = $props.id();
  const device = $derived(deviceName(route, store.deviceNames));
  const servingNow = $derived(serving(route));
  const to = $derived(target(route, store.deviceNames));
  const problem = $derived(store.checkProblems.get(route.id));
  let removing = $state(false);
</script>

<div class="toolbar">
  <nav class="crumb" aria-label="Breadcrumb">
    <button type="button" class="back" onclick={() => { store.select(null); }}>Routes</button>
    <span aria-hidden="true">/</span>
    <h3 class="mono">{route.name}</h3>
  </nav>
  <StatusWord tone={servingNow.tone} label={route.waitsFor === null ? servingNow.label : `Not serving · ${servingNow.label}`} />
  <span class="grow"></span>
  <FormButton busy={store.checking.has(route.id)} onclick={() => void store.check(route.id)}>Check now</FormButton>
</div>
{#if problem !== undefined}<Notice tone="error" title="The hub did not check the route" line={problem} />{/if}

{#if store.sameSiteAsHub.has(route.id)}<Notice tone="warning" title="This name shares a domain with the hub" line="The cookie attribute SameSite does not stop a request from a page of this application to the hub. Prefer a domain of its own." />{/if}
{#if route.proof !== 'PROVEN'}<DnsRecords {route} />{/if}

<div class="evidence">
  <section class="card rows" aria-label="Route">
    <div class="row"><span>Kind and access</span><span>{kindAndAccess(route)}</span></div>
    <div class="row"><span>Target</span><span>{to.head}, <span class="mono">{to.detail}</span></span></div>
    {#if route.protocol !== null}<div class="row"><span>Protocol</span><span class="mono">{route.protocol}</span></div>{/if}
    <dl class="identity" aria-label="Target identifiers">
      <div><dt>Route ID</dt><dd class="mono">{route.id}</dd></div>
      <div><dt>Application ID</dt><dd class="mono">{route.applicationId}</dd></div>
      <div><dt>Device ID</dt><dd class="mono">{route.deviceId}</dd></div>
    </dl>
  </section>

  <ul class="card checks" aria-label="Checks">
    {#each routeChecks(route, device, now()) as check (check.title)}
      <li><div>{check.title}<p>{check.detail}</p></div><StatusWord tone={check.tone} label={check.label} /></li>
    {/each}
    <li><span>Last DNS check</span>
      {#if route.checkedAt === null}<span>Not checked</span>
      {:else}<time datetime={route.checkedAt} title={route.checkedAt}>{shownTime(route.checkedAt)}</time>{/if}
    </li>
  </ul>
</div>

{#if route.access === 'PRIVATE'}
  <section class="card" aria-label="Make public">
    <div class="toolbar">
      <div class="grow"><b>Make public</b><p class="note">Anyone on the internet reaches the application at {route.name}.</p></div>
      <FormButton aria-disabled="true" aria-describedby="{id}-consent">Make public</FormButton>
    </div>
    <p class="why" id="{id}-consent">{makePublicRefusal(route, device)}</p>
  </section>
{/if}

<section class="card stats" aria-label="Traffic">
  <div><span class="label">Requests</span><b title={String(route.requests)}>{count(route.requests)}</b></div>
  <div><span class="label">Bytes received</span><b title="{String(route.bytesIn)} bytes">{bytes(route.bytesIn)}</b></div>
  <div><span class="label">Bytes sent</span><b title="{String(route.bytesOut)} bytes">{bytes(route.bytesOut)}</b></div>
  <div><span class="label">Refused</span><b title={String(route.refused)}>{count(route.refused)}</b></div>
</section>

<section class="card" aria-label="Remove">
  <div class="toolbar">
    <div class="grow"><b>Remove this route</b><p class="note">Review the link that ends here and the application it reaches.</p></div>
    <FormButton tone="danger" disabled={store.pendingRemovals.has(route.id)} onclick={() => { removing = true; }}>Remove route</FormButton>
  </div>
</section>

<ConfirmModal
  solid
  open={removing}
  title="Remove {route.name}?"
  body={removalBody(route, to)}
  lines={removalDetails(route, store.routes, device)}
  confirmLabel="Remove route"
  onConfirm={() => store.remove(route.id)}
  onCancel={() => { removing = false; }}
/>

<style>
  .toolbar {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    flex-wrap: wrap;
  }

  .grow {
    flex: 1 1 auto;
    min-inline-size: 0;
  }

  .crumb {
    display: flex;
    align-items: baseline;
    gap: var(--space-2);
    min-inline-size: 0;
  }

  .crumb h3 {
    margin: 0;
    overflow-wrap: anywhere;
    font-size: var(--text-lg);
    font-weight: 400;
  }

  .back {
    padding: 0;
    border: 0;
    background: none;
    color: var(--accent);
    font: inherit;
    cursor: pointer;
  }

  .back:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }

  .card {
    margin: 0;
    padding: var(--space-4);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    background: var(--surface-raised);
  }

  .evidence {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-3);
    align-items: start;
  }

  .rows,
  .checks {
    display: flex;
    flex-direction: column;
    padding-block: 0;
    list-style: none;
  }

  .row,
  .checks li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-4);
    padding-block: var(--space-3);
    font-size: var(--text-sm);
  }

  .row + .row,
  .checks li + li {
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  p {
    margin: var(--space-1) 0 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .why {
    margin-block-start: var(--space-3);
  }

  .identity {
    display: grid;
    gap: var(--space-2);
    margin: 0;
    padding-block: var(--space-3);
    border-block-start: var(--border-thin) solid var(--border-subtle);
    font-size: var(--text-xs);
  }

  .identity dt { color: var(--text-secondary); }
  .identity dd { margin: 0; }

  .mono {
    font-family: var(--font-mono);
    overflow-wrap: anywhere;
  }

  @media (max-width: 1000px) {
    .evidence { grid-template-columns: minmax(0, 1fr); }
  }

  .stats {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    padding: 0;
  }

  .stats div {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    padding: var(--space-4);
  }

  .stats div + div {
    border-inline-start: var(--border-thin) solid var(--border-subtle);
  }

  .label {
    color: var(--text-secondary);
    font-size: var(--text-xs);
  }

  .stats b {
    font-size: var(--text-xl);
    font-variant-numeric: tabular-nums;
    font-weight: 400;
  }

  @media (max-width: 640px) {
    .stats { grid-template-columns: repeat(2, minmax(0, 1fr)); }
    .stats div + div { border-inline-start: 0; }
    .stats div:nth-child(even) { border-inline-start: var(--border-thin) solid var(--border-subtle); }
    .stats div:nth-child(n+3) { border-block-start: var(--border-thin) solid var(--border-subtle); }
  }
</style>
