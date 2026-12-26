<script lang="ts">
  import type { Snippet } from 'svelte';
  import Disclosure from '$lib/forms/disclosure/Disclosure.svelte';
  import { phoneLayout } from '$lib/nav/phone/layout.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import Notice from '$lib/states/Notice.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Segmented from '$lib/forms/segmented/Segmented.svelte';
  import HostingToolbar from '$lib/hosting/toolbar/HostingToolbar.svelte';
  import AddRoute from './AddRoute.svelte';
  import StatusWord from './StatusWord.svelte';
  import type { ApplicationRoute } from './api';
  import { certificateGroups, certificateStatus, kindAndAccess, needsYou, proofStatus, summary, target, traffic, type RouteFilter, type RouteView } from './route';
  import type { RoutesStore } from './store.svelte';

  /** Frame 1 of the mockup routes: the routes of the hub, one row each, with the choice of which to show and Check all. */
  const { store, now = () => new Date() }: { store: RoutesStore; now?: () => Date } = $props();
  const id = $props.id();
  const counts = $derived(store.counts);
  const options = $derived<{ value: RouteFilter; label: string; count: number }[]>([
    { value: 'ALL', label: 'All', count: counts.ALL },
    { value: 'NEEDS_YOU', label: 'Needs you', count: counts.NEEDS_YOU },
    { value: 'PROVEN', label: 'DNS proven', count: counts.PROVEN },
    { value: 'PUBLIC', label: 'Public', count: counts.PUBLIC },
    { value: 'PRIVATE', label: 'Private', count: counts.PRIVATE },
  ]);
  const busy = $derived(store.checking.size > 0);
  // Check all also visits filtered rows. The inspector already reports its own failure.
  const failures = $derived(store.routes.filter(route => route.id !== store.selected && store.checkProblems.has(route.id)));
  const firstFailure = $derived(failures[0]);
  const views: { value: RouteView; label: string }[] = [
    { value: 'routes', label: 'Routes' },
    { value: 'redirects', label: 'Redirects' },
    { value: 'certificates', label: 'Certificates' },
  ];
  const unproven = $derived(counts.ALL - counts.PROVEN);
  const dns = $derived(String(unproven) + (unproven === 1 ? ' needs DNS' : ' need DNS'));
  const filterLabel = $derived([
    'Filters and view',
    store.view === 'routes' ? '' : views.find(view => view.value === store.view)?.label,
    unproven > 0 && store.filter === 'ALL' ? dns : '',
    store.filter === 'ALL' ? '' : options.find(option => option.value === store.filter)?.label,
  ].filter(Boolean).join(' · '));
  const certificates = $derived(certificateGroups(store.visible, now()));
</script>

{#snippet filterGroup(counted: Snippet)}
  <Disclosure inline={!phoneLayout()} icon="carbon:filter" label={filterLabel}>
    <div class="totals">
      <span><b>{counts.PROVEN} / {counts.ALL}</b> DNS proven</span>
      <span><b>{counts.PRIVATE}</b> private</span>
      <span><b>{counts.PUBLIC}</b> public</span>
      <span class:attention={counts.PROVEN !== counts.ALL}><b>{counts.ALL - counts.PROVEN}</b> {counts.ALL - counts.PROVEN === 1 ? 'needs' : 'need'} DNS</span>
    </div>
    <div class="views">
      <Segmented label="Route view" size="sm" options={views} bind:value={store.view} />
      <div class="actions">
        {#if store.visible.length < store.routes.length}
          <span id="{id}-scope" class="note">Check all includes hidden routes</span>
        {/if}
        <FormButton size="sm" tone="ghost" aria-describedby={store.visible.length < store.routes.length ? id + '-scope' : undefined} {busy} onclick={() => void store.checkAll()}>Check all</FormButton>
      </div>
    </div>
    {@render counted()}
  </Disclosure>
{/snippet}

<div class="filters">
  <HostingToolbar {filterGroup} find="Find a route" machines={store.machines} bind:machine={store.machine} bind:search={store.search} pills={options} bind:pill={store.filter} readAt={store.readAt} busy={store.status === 'loading'} onrefresh={() => void store.load()}>
    {#snippet action()}<AddRoute onadd={() => { store.adding = true; }} />{/snippet}
  </HostingToolbar>
</div>
<p class="note">{summary(store.viewRoutes)}</p>
{#if firstFailure && !busy}
  <Notice
    tone="error"
    title={failures.length === 1 ? 'Route check failed' : `${String(failures.length)} route checks failed`}
    line={`${firstFailure.name} — ${store.checkProblems.get(firstFailure.id) ?? ''}`}
  />
{/if}

{#snippet rows(list: readonly ApplicationRoute[], label: string)}
  <ul class="table" aria-label={label}>
    <li class="head" aria-hidden="true"><span>Name and access</span><span>Target</span><span>Proof and certificate</span><span class="end">Traffic</span><span></span></li>
    {#each list as route (route.id)}
      {@const proof = proofStatus(route)}
      {@const certificate = certificateStatus(route, now())}
      {@const to = target(route, store.deviceNames)}
      {@const passed = traffic(route)}
      <li class:need={needsYou(route, now())}>
        <button type="button" class="row" aria-pressed={store.selected === route.id} onclick={() => { store.select(route.id); }}>
          <span class="cell"><b class="name"><Icon name="carbon:earth" size="sm" />{route.name}</b><span class="sec">{kindAndAccess(route)}</span></span>
          <span class="cell"><span>{to.head}</span><span class="sec target">{to.detail}</span></span>
          <span class="cell">
            {#if store.checkProblems.has(route.id)}<StatusWord tone="degraded" label="Check failed" />{/if}
            <StatusWord tone={proof.tone} label={proof.label} />
            <StatusWord tone={certificate.tone} label={certificate.label} />
          </span>
          <span class="cell end"><span>{passed.head}</span><span class="sec">{passed.detail}</span></span>
          <span class="chevron"><Icon name="carbon:chevron-right" size="sm" /></span>
        </button>
      </li>
    {:else}
      <li class="none">No route matches this choice.</li>
    {/each}
  </ul>
{/snippet}

{#if store.view === 'certificates'}
  {#each certificates as group (group.tone)}
    <section class="certificate-group" aria-label={group.label}>
      <h3>{group.label}</h3>
      {@render rows(group.routes, `${group.label} certificates`)}
    </section>
  {:else}
    <p class="note">No certificate status matches this choice.</p>
  {/each}
{:else}
  {@render rows(store.visible, 'Routes')}
{/if}

<style>
  .totals, .views { flex-basis: 100%; }
  .filters :global(.disclosure:not(.inline)) { flex: 1 0 100%; min-inline-size: 0; }
  .filters :global(.disclosure > button) { min-block-size: var(--target-min-touch); overflow-wrap: anywhere; }
  .filters :global(.region .segmented) { max-inline-size: 100%; flex-wrap: wrap; block-size: auto; }
  .filters :global(.region .segmented button) { min-block-size: var(--control-sm); white-space: normal; overflow-wrap: anywhere; }

  .totals {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2) var(--space-5);
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }
  .totals b { font-size: var(--text-md); color: var(--text); margin-inline-end: var(--space-1); }
  .attention, .attention b { color: var(--status-warning-text); }

  .actions,
  .views {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    align-items: center;
    gap: var(--space-3);
  }

  .filters :global(.toolbar .search) {
    inline-size: calc(var(--space-16) * 3);
  }

  @container (max-width: 46rem) {
    .filters :global(.inline .region > .segmented) { flex-basis: 100%; }
    .filters :global(.toolbar .search) { flex: 1 1 10rem; min-inline-size: 0; }
  }

  /* At large text sizes leave room for the native search clear button and the machine name. */
  @container (max-width: 12rem) {
    .filters :global(.toolbar .search .lead) { inset-inline-start: var(--space-1); }
    .filters :global(.toolbar .search input) {
      padding-inline: calc(var(--icon-sm) + var(--space-2)) var(--space-1);
    }
    .filters :global(.toolbar .choice select) {
      padding-inline: var(--space-1) calc(var(--icon-sm) + var(--space-2));
    }
    .filters :global(.toolbar .choice .chevron) { inset-inline-end: var(--space-1); }
  }

  .chevron {
    align-self: center;
    color: var(--text-tertiary);
  }

  .note {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .table {
    margin: 0;
    padding: 0;
    list-style: none;
    border-block-end: var(--border-thin) solid var(--border-subtle);
  }

  .head,
  .row {
    display: grid;
    grid-template-columns: minmax(0, 1.4fr) minmax(0, 1.2fr) minmax(0, 1.3fr) minmax(0, 0.9fr) auto;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-4);
  }

  .head {
    color: var(--text-tertiary);
    font-size: var(--text-xs);
  }

  li + li {
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  .row {
    inline-size: 100%;
    border: 0;
    background: none;
    color: var(--text);
    font: inherit;
    text-align: start;
    cursor: pointer;
  }

  .row:hover {
    background: var(--surface-hover);
  }

  .row[aria-pressed='true'] {
    background: var(--surface-selected);
    box-shadow: inset var(--border-focus) 0 var(--accent);
  }
  .row:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: calc(var(--border-focus) * -1);
  }

  .need {
    box-shadow: inset var(--border-focus) 0 var(--status-degraded);
  }

  .cell {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    overflow-wrap: anywhere;
    min-inline-size: 0;
    font-size: var(--text-sm);
  }

  .end {
    text-align: end;
  }

  .name,
  .target {
    overflow-wrap: anywhere;
  }

  .name {
    display: flex;
    align-items: baseline;
    gap: var(--space-2);
    font-weight: var(--weight-medium);
    color: var(--text);
  }

  .sec {
    color: var(--text-secondary);
  }

  .certificate-group {
    display: grid;
    gap: var(--space-2);
    min-inline-size: 0;
  }

  .certificate-group h3 {
    margin: 0;
    font-size: var(--text-base);
    font-weight: var(--weight-medium);
  }

  @container (max-width: 37rem) {
    .chevron { display: none; }
    .head { display: none; }
    .row { grid-template-columns: repeat(2, minmax(0, 1fr)); }
    .end { text-align: start; }
  }

  @container (max-width: 26rem) {
    .row { grid-template-columns: minmax(0, 1fr); gap: var(--space-2); }
    .cell { flex-direction: row; flex-wrap: wrap; gap: var(--space-1) var(--space-3); }
    .name { inline-size: 100%; font-size: var(--text-md); }
  }

  .none {
    padding: var(--space-3) var(--space-4);
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }
</style>
