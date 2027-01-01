<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import { Clock } from '$lib/hosting/toolbar/clock.svelte';
  import HostingToolbar from '$lib/hosting/toolbar/HostingToolbar.svelte';
  import { readWords } from '$lib/hosting/toolbar/toolbar';
  import EmptyState from '$lib/states/EmptyState.svelte';
  import AddRoute from '../AddRoute.svelte';
  import type { DomainsStore } from '../domains/store.svelte';
  import TablePanel from '../panel/TablePanel.svelte';
  import { summary, type RouteFilter } from '../route';
  import type { RoutesStore } from '../store.svelte';
  import HostsTable from './HostsTable.svelte';
  import RouteRemoval from './RouteRemoval.svelte';
  import { VIEW_TITLES, inOrder } from './views';

  /** One list of the routes of the hub, laid out as the tables of a reverse proxy manager (HOST-076). */
  const { store, dns, now, fill = false }: { store: RoutesStore; dns?: DomainsStore; now: () => Date; fill?: boolean } = $props();
  const id = $props.id();
  const title = $derived(VIEW_TITLES[store.view]);
  const routes = $derived(inOrder(store.visible, store.view, now()));
  const FILTERS: readonly (readonly [RouteFilter, string])[] = [['ALL', 'All'], ['NEEDS_YOU', 'Needs you'], ['PROVEN', 'DNS proven'], ['PUBLIC', 'Public'], ['PRIVATE', 'Private']];
  const hiding = $derived(store.visible.length < store.viewRoutes.length);
  const clock = new Clock();
  let asked = $state<string | null>(null);
  const removed = $derived(store.routes.find((route) => route.id === asked));

  $effect(() => {
    const timer = setInterval(() => { clock.tick(); }, 15_000);
    return () => { clearInterval(timer); };
  });
</script>

<TablePanel {title} {fill}>
  {#snippet actions()}
    <div class="tools">
      <HostingToolbar find="Find a route" machines={store.machines} bind:machine={store.machine} bind:search={store.search}>
        {#snippet extra()}
          <label class="choice"><span>Show</span>
            <Select bind:value={store.filter}>
              {#each FILTERS as [value, label] (value)}<option {value}>{label} ({store.counts[value]})</option>{/each}
            </Select>
          </label>
        {/snippet}
        {#snippet action()}
          <FormButton icon="carbon:renew" label="Check all" aria-describedby={hiding ? `${id}-scope` : undefined} busy={store.checking.size > 0} onclick={() => void store.checkAll()} />
          <AddRoute onadd={() => { store.add(); }} />
        {/snippet}
      </HostingToolbar>
    </div>
  {/snippet}
  {#if routes.length > 0}
    <HostsTable {store} {dns} {routes} {title} {now} onremove={(route) => { asked = route.id; }} />
  {:else if hiding}
    <EmptyState title="No route matches this choice" line="Change the search, the machine or what the list shows.">
      {#snippet action()}<FormButton onclick={() => { store.showAll(); }}>Show all</FormButton>{/snippet}
    </EmptyState>
  {:else}
    <EmptyState title="No {title.toLowerCase()} yet" line="A new route is private by default." />
  {/if}
  {#snippet foot()}
    <span>{summary(store.viewRoutes)}</span>
    <span>{readWords(store.readAt, clock.now)}</span>
    <FormButton size="sm" tone="ghost" icon="carbon:renew" busy={store.status === 'loading'} onclick={() => void store.load()}>Refresh</FormButton>
    {#if hiding}<span id="{id}-scope">Check all includes hidden routes</span>{/if}
  {/snippet}
</TablePanel>
{#if removed}<RouteRemoval {store} route={removed} open onclose={() => { asked = null; }} />{/if}

<style>
  .tools { flex: 1 1 auto; min-inline-size: 0; }
  .tools :global(.toolbar) { justify-content: flex-end; gap: var(--space-2); }
  .tools :global(.toolbar > .grow) { display: none; }
  .tools :global(.toolbar > .search) { flex: 0 1 calc(var(--space-16) * 3); }

  .choice { display: inline-flex; align-items: center; gap: var(--space-2); }

  .tools :global(.choice > span:first-child) {
    position: absolute;
    inline-size: 1px;
    block-size: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }

  /* The title and the two actions share the first row; the search and the choices follow it. */
  @container route-panel (max-width: 48rem) {
    .tools, .tools :global(.toolbar) { display: contents; }
    .tools :global(.toolbar > button) { order: 1; }
    .tools :global(.toolbar > button:first-of-type) { margin-inline-start: auto; }
    .tools :global(.toolbar > .search) { order: 2; flex: 1 0 100%; }
    .tools :global(.search > .with-icon) { inline-size: 100%; }
    .tools :global(.toolbar > .choice) { order: 3; flex: 1 1 8rem; min-inline-size: 0; }
    .tools :global(.choice > .select) { flex: 1; min-inline-size: 0; }
  }
</style>
