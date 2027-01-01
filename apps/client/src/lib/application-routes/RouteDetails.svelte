<script lang="ts">
  import Odometer from '$lib/motion/odometer/Odometer.svelte';
  import { resolve } from '$app/paths';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Notice from '$lib/states/Notice.svelte';
  import type { ApplicationRoute } from './api';
  import { makePublicRefusal, nextStep, routeChecks } from './checks';
  import DnsRecords from './DnsRecords.svelte';
  import { lacksRecord } from './domains/status';
  import type { DomainsStore } from './domains/store.svelte';
  import RouteRemoval from './hosts/RouteRemoval.svelte';
  import { bytes, count, deviceName, kindAndAccess, serving, shownTime, target } from './route';
  import StatusWord from './StatusWord.svelte';
  import type { RoutesStore } from './store.svelte';

  /** Frame 3: the page of one route, read from the list. Check now and Remove call the hub; Make public stays off. */
  const { store, dns, route, full, embedded = false, now = () => new Date() }: { full: boolean; dns?: DomainsStore; embedded?: boolean; store: RoutesStore; route: ApplicationRoute; now?: () => Date } = $props();
  const id = $props.id();
  const device = $derived(deviceName(route, store.deviceNames));
  const servingNow = $derived(serving(route));
  const to = $derived(target(route, store.deviceNames));
  const problem = $derived(store.checkProblems.get(route.id));
  let removing = $state(false);
  const addable = $derived(lacksRecord(route, dns?.recordsFor(route.name)));
</script>

<div class="review" class:full>
<div class="toolbar">
  {#if embedded}
  <nav class="crumb" aria-label="Breadcrumb">
    <button type="button" class="back" onclick={() => { store.select(null); }}>Routes</button>
    <span aria-hidden="true">/</span>
    <h3 class="mono">{route.name}</h3>
  </nav>
  {:else}
    <div class="grow"><StatusWord tone={servingNow.tone} label={route.waitsFor === null ? servingNow.label : `Not serving · ${servingNow.label}`} /></div>
  {/if}
  {#if addable}<FormButton tone="primary" onclick={() => void dns?.propose(route, store.routes)}>Add the record</FormButton>{/if}
  <FormButton tone={addable ? 'secondary' : 'primary'} busy={store.checking.has(route.id)} onclick={() => void store.check(route.id)}>Check now</FormButton>
</div>
{#if problem !== undefined}<Notice tone="error" title="The hub did not check the route" line={problem} />{/if}

{#if store.sameSiteAsHub.has(route.id)}<Notice tone="warning" title="This name shares a domain with the hub" line="The cookie attribute SameSite does not stop a request from a page of this application to the hub. Prefer a domain of its own." />{/if}
<section class="decision" class:waiting={route.waitsFor !== null} aria-label="Serving status" tabindex="-1" data-autofocus>
  {#if embedded}<StatusWord tone={servingNow.tone} label={route.waitsFor === null ? servingNow.label : `Not serving · ${servingNow.label}`} />{/if}
  <p>{nextStep(route)}</p>
  <p>Checking DNS can start or stop serving if other requirements are met.</p>
</section>

<div class="evidence">
  <section class="card readiness" aria-label="Route requirements">
    <h4>Route readiness</h4>
    <ul class="checks" aria-label="Checks">
    {#each routeChecks(route, device, now()) as check (check.title)}
      <li><div>{check.title}<p>{check.detail}</p></div><StatusWord tone={check.tone} label={check.label} /></li>
    {/each}
    <li><span>Last DNS check</span>
      {#if route.checkedAt === null}<span>Not checked</span>
      {:else}<time datetime={route.checkedAt} title={route.checkedAt}>{shownTime(route.checkedAt)}</time>{/if}
    </li>
    </ul>
  </section>
  <div class="destination">
    <section class="card rows" aria-label="Route">
      <h4>Destination</h4>
      <div class="row"><span>Kind and access</span><span>{kindAndAccess(route)}</span></div>
      <div class="row"><span>Target</span><span>{to.head}, <span class="mono">{to.detail}</span></span></div>
      {#if route.protocol !== null}<div class="row"><span>Protocol</span><span class="mono">{route.protocol}</span></div>{/if}
      {#if route.kind !== 'REDIRECT' && store.deviceNames.has(route.deviceId)}
        <a href={resolve('/hosting/machines/[machine]', { machine: route.deviceId })}>Open {device}</a>
      {/if}
      <details>
        <summary>Target identifiers</summary>
        <dl class="identity" aria-label="Target identifiers">
        <div><dt>Route ID</dt><dd class="mono">{route.id}</dd></div>
        <div><dt>Application ID</dt><dd class="mono">{route.applicationId}</dd></div>
        <div><dt>Device ID</dt><dd class="mono">{route.deviceId}</dd></div>
        </dl>
      </details>
    </section>
    <section class="card stats" aria-label="Traffic">
      <div><span class="label">Requests</span><b title={String(route.requests)}><Odometer value={count(route.requests)} /></b></div>
      <div><span class="label">Bytes received</span><b title="{String(route.bytesIn)} bytes"><Odometer value={bytes(route.bytesIn)} /></b></div>
      <div><span class="label">Bytes sent</span><b title="{String(route.bytesOut)} bytes"><Odometer value={bytes(route.bytesOut)} /></b></div>
      <div><span class="label">Refused</span><b title={String(route.refused)}><Odometer value={count(route.refused)} /></b></div>
    </section>
  </div>


</div>

{#if route.proof !== 'PROVEN'}<DnsRecords {route} />{/if}

{#if route.access === 'PRIVATE'}
  <section class="card" aria-label="Make public">
    <div class="toolbar">
      <div class="grow"><b>Make public</b><p class="note">A public route would let anyone on the internet reach {route.name} once it starts serving.</p></div>
      <FormButton aria-disabled="true" aria-describedby="{id}-consent">Make public</FormButton>
    </div>
    <p class="why" id="{id}-consent">{makePublicRefusal(route, device)}</p>
  </section>
{/if}

<section class="card" aria-label="Remove">
  <div class="toolbar">
    <div class="grow"><b>Remove this route</b><p class="note">Review the link that ends here and the application it reaches.</p></div>
    <FormButton reflow tone="danger" disabled={store.removing.has(route.id) || store.pendingRemovals.has(route.id)} onclick={() => { removing = true; }}>Remove route</FormButton>
  </div>
</section>

<RouteRemoval {store} {route} open={removing} onclose={() => { removing = false; }} />

</div>

<style>
  .review {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-3);
    container-type: inline-size;
    overflow-wrap: anywhere;
    font-size: var(--text-sm);
  }
  .decision.waiting p { color: var(--text); }
  .decision.waiting { border-inline-start-color: var(--status-warning); background: var(--status-warning-tint); }
  a { display: block; margin-block-end: var(--space-3); color: var(--accent); text-underline-offset: 0.15em; }
  .full h4 { font-size: var(--text-lg); }

  .decision {
    padding: var(--space-3) var(--space-4);
    border-inline-start: var(--border-focus) solid var(--accent);
    background: var(--surface-raised);
    font-size: var(--text-md);
  }

  h4 {
    margin: 0;
    padding-block: var(--space-4) var(--space-2);
    font-size: var(--text-md);
    font-weight: var(--weight-medium);
  }

  details {
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  summary {
    padding-block: var(--space-3);
    color: var(--accent);
    font-size: var(--text-sm);
    cursor: pointer;
  }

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
    font-weight: var(--weight-regular);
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
    padding-block: var(--space-4);
    border-block-start: var(--border-thin) solid var(--border-subtle);
    overflow-wrap: anywhere;
  }

  .evidence {
    display: grid;
    grid-template-columns: minmax(0, 3fr) minmax(0, 2fr);
    gap: var(--space-3);
    align-items: start;
  }

  .readiness,
  .rows { padding-block: 0; }

  .checks {
    margin: 0;
    padding: 0;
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

  @container (max-width: 48rem) {
    .evidence { grid-template-columns: minmax(0, 1fr); }
  }

  .destination {
    display: grid;
    gap: var(--space-3);
    grid-template-columns: minmax(0, 1fr);
  }

  .stats {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    padding: 0;
  }

  .stats div {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    padding: var(--space-3);
  }

  .stats div:nth-child(n+3) { border-block-start: var(--border-thin) solid var(--border-subtle); }

  .stats div:nth-child(even) {
    border-inline-start: var(--border-thin) solid var(--border-subtle);
  }

  .label {
    color: var(--text-secondary);
    font-size: var(--text-xs);
  }

  .stats b {
    font-size: var(--text-lg);
    overflow-wrap: anywhere;
    font-variant-numeric: tabular-nums;
    font-weight: var(--weight-regular);
  }

  @container (max-width: 32rem) {
    .checks li { align-items: start; padding-block: var(--space-2); }
    .checks li > div { flex: 1 1 58%; }
    .checks li :global(.word) { max-inline-size: 42%; }
    .row { align-items: start; flex-wrap: wrap; gap: var(--space-2); }
    .row span:last-child { margin-inline-start: auto; }

  }
</style>
