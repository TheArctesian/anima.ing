<script lang="ts">
  import { tick, untrack } from 'svelte';
  import { resolve } from '$app/paths';
  import Tabs from '$lib/tabs/Tabs.svelte';
  import { tabIds } from '$lib/tabs/tabs';
  import EmptyState from '$lib/states/EmptyState.svelte';
  import ErrorState from '$lib/states/ErrorState.svelte';
  import LoadingState from '$lib/states/LoadingState.svelte';
  import { batteryBar } from '$lib/metrics/battery/battery';
  import type { LiveCharges } from '$lib/metrics/battery/charges.svelte';
  import { programIcon } from './programs';
  import { utcDay, type UsageQuery } from './query';
  import { leftOutLine, sourceName, stateWords } from './report/words';
  import type { UsageStore } from './store.svelte';
  import UsageFilters from './UsageFilters.svelte';
  import AccountList from './view/AccountList.svelte';
  import { ALL_REPOSITORIES, FACETS, modelKey, repositoryRows, sessionsOf, type Facet } from './view/facets';
  import { countOf, dayLines, programTotals, repositoryLines, sharedHost, type Picked } from './view/shape';
  import ShareTable, { type ShareRow } from './view/ShareTable.svelte';
  import TotalsCard from './view/TotalsCard.svelte';

  const REPORTS = 'The daemon of each device reports the use of the AI agent programs.';
  /** The daemon is installed for one device, in its settings; the Devices page is where a device is opened. */
  const WHERE_TO_INSTALL = 'To install it, open a device, then Settings, then Daemon.';

  interface Props {
    store: UsageStore;
    query: UsageQuery;
    onQueryChange: (query: UsageQuery) => void;
    onRetry: () => void;
    /**
     * On a hub that Anima.ing hosts: where the daemon of this computer stands, in one sentence (HMD-053). The
     * application installs it with no control, so no action is offered. Not set on any other hub.
     */
    hostedLine?: string;
    /** The time of now; a test gives its own. */
    now?: () => Date;
    /** The latest charge of each battery of each device (MET-032). */
    charges?: Pick<LiveCharges, 'of'>;
  }

  const { store, query, onQueryChange, onRetry, hostedLine, now = () => new Date(), charges }: Props = $props();
  const view = $derived(store.view);
  /** No daemon sent counts, whatever the choices: the whole page is the empty state. */
  const noDaemon = $derived(view !== null && view.everyDevice.length === 0);
  /** The devices whose daemon reads no sessions: an account card says so, not 0 % (AIS-024). */
  const notCounted = $derived(new Set((view?.everyDevice ?? []).filter((each) => each.state !== 'READING').map((each) => each.device.id)));

  /** The program and model that limit the chart: a choice of this page only, since the hub's filter has no model. */
  let picked = $state<Picked | null>(null);
  const keyOf = modelKey;
  const pickedKey = $derived(picked === null ? null : keyOf(picked));
  /** A picked row that the new answer does not have is no choice any more. */
  const shown = $derived(view !== null && picked !== null && view.models.some((row) => keyOf(row) === pickedKey) ? picked : null);

  /** The largest first, in what the page counts (AU-12). */
  const modelRows = $derived<ShareRow[]>(
    (view?.models ?? [])
      .toSorted((one, other) => countOf(other, query.count) - countOf(one, query.count))
      .map((row) => ({ key: keyOf(row), name: sourceName(row.source), detail: row.model ?? 'No model', icon: programIcon(row.source), sums: row })),
  );
  /** Each device that reports, with its counts; one whose daemon sends none has its state and no number (AIS-024). */
  const deviceRows = $derived<ShareRow[]>(
    (view?.states ?? []).map(({ device, state }) => ({
      key: device.id,
      name: device.name,
      system: { os: device.os, distribution: device.distribution },
      state: stateWords(state),
      battery: batteryBar(device.batteries, charges?.of(device.id)),
      sums: view?.devices.find((row) => row.device.id === device.id) ?? null,
    })),
  );
  /** The host of every repository of the page, left out of each name in the list of sessions. */
  const host = $derived(view === null ? '' : sharedHost(repositoryLines(view)));
  /** The time of now, taken again each minute, so "12 minutes ago" and Recent stay true on a page left open (AIS-026). */
  let minute = $state(untrack(() => now().getTime()));
  $effect(() => {
    const timer = setInterval(() => {
      minute = now().getTime();
    }, 60_000);
    return () => {
      clearInterval(timer);
    };
  });
  const only = $derived(shown === null ? '' : `${sourceName(shown.source)} ${shown.model ?? 'No model'}`);

  const id = $props.id();
  /** Which split stands under the chart (AU-14). */
  let facet = $state<Facet>('model');
  const repositories = $derived(view === null ? [] : repositoryRows(view, query.days, utcDay(now().getTime()), host));
  const tabs = $derived(
    FACETS.map((each) => ({ ...each, count: view === null ? undefined : each.id === 'model' ? view.models.length : each.id === 'device' ? deviceRows.length : repositories.length - 1 })),
  );
  const sessionsFor = (kind: Facet) => (key: string) => sessionsOf(kind, key, view?.sessions ?? []);

  let pointer: { x: number; y: number } | undefined;
  let shares = $state<ReturnType<typeof ShareTable>>();

  async function selectFacet(next: string): Promise<void> {
    facet = next as Facet;
    await tick();
    // A tab can sit at the very bottom of the dialog. Reveal the new result without
    // moving focus, then keep the selected tab reachable even on short screens.
    const ids = tabIds(id, facet);
    if (shares) shares.revealFirst(pointer);
    else document.getElementById(ids.panel)?.scrollIntoView?.({ block: 'nearest' });
    document.getElementById(ids.tab)?.scrollIntoView?.({ block: 'nearest', inline: 'nearest' });
  }

  function pickRepository(key: string | null): void {
    onQueryChange({ ...query, repository: key === null || key === ALL_REPOSITORIES ? null : key });
  }

  function pickDevice(key: string | null): void {
    onQueryChange({ ...query, device: key });
  }

  function pick(key: string | null): void {
    const row = key === null ? undefined : view?.models.find((each) => keyOf(each) === key);
    picked = row === undefined ? null : { source: row.source, model: row.model };
  }
</script>

<!-- The use of the AI agent programs (AIS-020), in the dialog of AU-14: the totals with one line for each program, the choices
     directly under the chart, then the use by model, by device and by repository in tabs; each line gives its sessions
     in a tip (AIS-025, AIS-026). At the side, the accounts and their limits (AIS-022). Counts only: the hub holds no
     text of a session. -->
<section class="usage" aria-label="Agent usage">
  {#if noDaemon}
    {#if hostedLine !== undefined}
      <EmptyState title="No use counts yet" line={`${REPORTS} ${hostedLine}`} />
    {:else}
      <EmptyState title="No use counts yet" line={`${REPORTS} ${WHERE_TO_INSTALL}`}>
        {#snippet action()}
          <a class="action" href={resolve('/devices')}>Open Devices</a>
        {/snippet}
      </EmptyState>
    {/if}
  {:else}
    <!-- The result keeps the height of a typical page while it loads, so nothing below it moves (MOT-007). -->
    <div class="result" aria-busy={store.status === 'loading'}>
      {#if view === null && store.status === 'failed'}
        <ErrorState message={`Agent usage did not load. ${store.loadProblem}`} {onRetry} />
      {:else if view === null}
        <LoadingState label="Loading agent usage" rows={8} />
      {:else}
        {#if store.status === 'failed'}
          <ErrorState message={`Agent usage did not load. ${store.loadProblem}`} {onRetry} />
        {/if}
        <div class="columns">
          <div class="main">
            <TotalsCard total={view.total} pricesAsOf={view.pricesAsOf} lines={dayLines(view, query.count, shown, only)} programs={programTotals(view.models, query.count)} count={query.count} {only}>
              {#snippet controls()}
                <UsageFilters {query} devices={view.everyDevice} onChange={onQueryChange} />
              {/snippet}
            </TotalsCard>
            <div class="split" role="group" aria-label="Usage breakdown" onpointermove={(event) => { pointer = { x: event.clientX, y: event.clientY }; }}>
              <Tabs items={tabs} selected={facet} label="Split the use" idPrefix={id} onSelect={(next) => { void selectFacet(next); }} />
              <div role="tabpanel" id={tabIds(id, facet).panel} aria-labelledby={tabIds(id, facet).tab}>
                {#if facet === 'model' && view.total.sessions === 0}
                  <EmptyState title="No use in these days" line="Change the days or the filters." />
                {:else if facet === 'model'}
                  <ShareTable
                    bind:this={shares}
                    label="By model"
                    note="select a row to see only its days above"
                    head="Model"
                    rows={modelRows}
                    count={query.count}
                    picked={shown === null ? null : pickedKey}
                    onPick={pick}
                    sessionsOf={sessionsFor('model')}
                    sessionsLeftOut={view.sessionsLeftOut}
                    {host}
                    now={minute}
                  />
                {:else if facet === 'device'}
                  <ShareTable
                    bind:this={shares}
                    label="By device"
                    note="only devices whose daemon reports; select a row to see only its use; counts only, no text of a session leaves a device"
                    head="Device"
                    rows={deviceRows}
                    count={query.count}
                    picked={query.device}
                    onPick={pickDevice}
                    sessionsOf={sessionsFor('device')}
                    sessionsLeftOut={view.sessionsLeftOut}
                    {host}
                    now={minute}
                  />
                {:else}
                  <ShareTable
                    bind:this={shares}
                    label="By repository"
                    note={`newest use first; select a row to limit the page to its repository${view.repositoriesLeftOut > 0 ? `; ${leftOutLine(view.repositoriesLeftOut)}` : ''}`}
                    head="Repository"
                    rows={repositories}
                    count={query.count}
                    picked={query.repository ?? ALL_REPOSITORIES}
                    onPick={pickRepository}
                    sessionsOf={sessionsFor('repository')}
                    sessionsLeftOut={view.sessionsLeftOut}
                    {host}
                    now={minute}
                  />
                {/if}
              </div>
            </div>
          </div>
          <div class="accounts">
            <AccountList accounts={view.accounts} shares={view.shares} count={query.count} now={minute} {notCounted} />
          </div>
        </div>
      {/if}
    </div>
  {/if}
</section>

<style>
  .usage {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    min-inline-size: 0;
  }

  .result {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-block-size: calc(var(--control-sm) * 14);
  }

  .columns {
    display: grid;
    /* The accounts stand at the trailing side; in a narrow dialog they stand after the tables. */
    grid-template-columns: minmax(0, 1fr) minmax(calc(var(--space-16) * 3.5), calc(var(--space-16) * 4.5));
    gap: var(--space-6);
    align-items: start;
  }

  .main {
    display: flex;
    flex-direction: column;
    gap: var(--space-5);
    min-inline-size: 0;
  }

  .split {
    min-inline-size: 0;
  }

  .action {
    color: var(--accent);
  }

  @media (width <= 60rem) {
    .columns {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
