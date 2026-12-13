<script lang="ts">
  import AlpineJobs from './remote/AlpineJobs.svelte';
  import type { AndroidHost } from './remote/inventory.svelte';
  import { watchAndroidStatus } from './remote/watch';
  import { resolve } from '$app/paths';
  import ContainerPane from '$lib/containers/ContainerPane.svelte';
  import ContainerActionDialog from '$lib/containers/action/ContainerActionDialog.svelte';
  import InventorySummaryLink from '$lib/containers/summary/InventorySummaryLink.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Segmented from '$lib/forms/segmented/Segmented.svelte';
  import ErrorState from '$lib/states/ErrorState.svelte';
  import ApplicationName from './ApplicationName.svelte';
  import ApplicationPlacement from './ApplicationPlacement.svelte';
  import ApplicationEvidence from './source/ApplicationEvidence.svelte';
  import { needingYou, placeGroups, type ApplicationRow, type Show, type View } from './list';
  import ComposeApply from './compose/ComposeApply.svelte';
  import { installRows } from './installs/installs';
  import InstallRows from './installs/InstallRows.svelte';
  import AdoptedProject from './adopted/AdoptedProject.svelte';
  import { adoption } from './adopted/adopted';
  import HostingRowActions from './HostingRowActions.svelte';
  import RemoveApplication from './removal/RemoveApplication.svelte';
  import HostingToolbar from './toolbar/HostingToolbar.svelte';
  import type { HostingStore } from './store.svelte';
  import ResourceUsage from './usage/ResourceUsage.svelte';

  /** HSE-002 and HSE-009: one inventory group for each machine. */
  /** `oninstall` opens the picker of the Catalogue with a machine chosen (HSE-022); without it, the link opens the Catalogue. */
  const { store, oninstall, showConnections = false, showConfiguration = false, canReadUsage = false, onReadInventory }: {
    store: HostingStore; oninstall?: (machineId: string) => void; showConnections?: boolean; showConfiguration?: boolean;
    canReadUsage?: boolean; onReadInventory?: () => Promise<void>;
  } = $props();

  const readInventory = () => onReadInventory?.() ?? store.load();

  let inventoryTable: HTMLTableElement | undefined = $state();
  let actionTarget = $state.raw<{
    machineId: string; machineName: string; containerId: string; name: string; returnTo: () => HTMLElement | undefined;
  } | null>(null);

  // Retain the action target if the container disappears from the inventory after a refresh.
  function chooseAction(machine: { id: string; name: string }, container: { id: string; name: string }, opener: HTMLElement): void {
    actionTarget = { machineId: machine.id, machineName: machine.name, containerId: container.id, name: container.name,
      returnTo: () => opener.isConnected ? opener : inventoryTable };
  }

  const groups = $derived(placeGroups(store.places, { search: store.search, machine: store.machine, show: store.show, view: store.view, sort: store.sort.value }));
  const all = $derived(placeGroups(store.places, { search: '', machine: '', show: 'all', view: store.view }).flatMap((group) => group.rows));
  /** HOST-034: the same list, with each container of each machine as its own row. */
  const VIEWS = [
    { value: 'applications' as View, label: 'Applications' },
    { value: 'containers' as View, label: 'Containers' },
  ];
  const phones = $derived(store.android?.hosts ?? []);
  const androidOnly = $derived(store.only?.androidNode || phones.some((host) => host.machine.id === store.machine)
    || (phones.length > 0 && !store.places.length));
  const mobile = $derived(store.view === 'applications' ? phones.flatMap((host) => host.rows) : []);
  function watchHost(host: AndroidHost) {
    return () => watchAndroidStatus(() => {
      if (store.status !== 'loading' && !store.android?.reading) void host.refreshStatus();
    });
  }

  const options = $derived([
    { value: 'all' as Show, label: 'All', count: all.length + mobile.length },
    { value: 'needs-you' as Show, label: 'Needs you', count: needingYou(store.places, store.view) + (store.view === 'applications' ? phones.filter((host) => host.attention).length : 0) },
    { value: 'not-managed' as Show, label: 'Not managed', count: all.filter((row) => row.managedApplicationId === null).length },
  ]);
  $effect(() => () => { store.stopFollowing(); });
  const count = (n: number, word: string) => `${String(n)} ${word}${n === 1 ? '' : 's'}`;
  /** HOST-021: a row says Up to date only when the hub said so of each of its containers. */
  function update(row: ApplicationRow): string {
    if (row.newer === null) return '';
    if (row.newer > 0) return 'Newer image';
    if (row.containers.length === 1) return row.containers[0]?.update?.words ?? 'Not known';
    return row.containers.every((container) => container.update?.state === 'UP_TO_DATE') ? 'Up to date' : 'Not known';
  }
</script>

{#if store.status === 'failed'}
  <ErrorState message={store.problem} onRetry={() => void readInventory()} />
{:else}
  <HostingToolbar find={store.only === null ? 'Find on all machines' : androidOnly ? 'Find an application' : 'Find a container'} bind:search={store.search} pills={options} bind:pill={store.show}
    machines={store.only === null ? [...store.places, ...phones.map((host) => host.machine)] : undefined} bind:machine={store.machine} sorts={store.sort.choices} bind:sort={store.sort.value}
    readAt={store.readAt} busy={store.status === 'loading' || store.usageReading || store.android?.changing} onrefresh={() => void readInventory()}>
    {#snippet extra()}
      {#if !androidOnly || store.view === 'containers'}
        <Segmented label="List" size="sm" options={VIEWS} bind:value={store.view} />
        {#if canReadUsage}
          <FormButton size="sm" tone={store.usageVisible ? 'secondary' : 'ghost'} aria-pressed={store.usageVisible}
            busy={store.usageReading && !store.usageVisible} onclick={() => void store.toggleUsage(readInventory)}>Resource use</FormButton>
        {/if}
        <FormButton size="sm" tone="ghost" icon="carbon:update-now" busy={store.updatesStatus === 'loading'} onclick={() => void store.checkUpdates()}>Look for newer images</FormButton>
      {/if}
    {/snippet}
    {#snippet action()}
      {#if store.view === 'applications' && !androidOnly}
        <ComposeApply calls={store.apply} onlyId={store.only?.id ?? null} preferredId={store.only?.id ?? store.machine} onApplied={(id) => store.applied(id)} onQueued={(apply, name) => { store.follow(apply, name); }} />
      {/if}
    {/snippet}
  </HostingToolbar>
  {#if store.updatesStatus === 'failed'}<p class="note problem" role="alert">{store.updatesProblem}</p>{/if}
  <div style:container-type="inline-size">
    <table bind:this={inventoryTable} tabindex="-1">
      <caption>The applications and the containers of each machine</caption>
      <thead>
        <tr><th scope="col">{store.view === 'containers' ? 'Container' : 'Application or container'}</th><th scope="col">State</th><th scope="col">Updates</th><th scope="col"><span class="hidden">Container controls</span></th></tr>
      </thead>
      {#each phones as host (host.machine.id)}
        {@const rows = host.filtered(store.search)}
        {#if (!store.machine || store.machine === host.machine.id) && store.view === 'applications' && store.show !== 'not-managed' && (store.show === 'all' || host.attention) && (!store.search.trim() || rows.length)}
          <tbody {@attach watchHost(host)}>
            <tr class="group">
              <th scope="rowgroup" colspan="4">
                {host.machine.name} · Android · PRoot {host.fingerprint}
                <span role="status">
                {#if host.pending.startsWith('stop-')} · Stopping…
                {:else if host.pending.startsWith('start-')} · Starting…
                {:else if host.busy || store.android?.reading} · Reading…
                {:else if host.message} · {host.message}
                {:else if !host.status} · No confirmed result. Check Remote deployments on the phone and refresh.
                {:else if host.status.paused} · Paused for device resources
                {:else if !host.apps.length && host.status.alpineEnabled == null} · <a href={resolve('/hosting/catalogue')}>Install from the catalogue</a>{/if}
                </span>
              </th>
            </tr>
            {#each rows as app (app.id)}
              <tr>
                <th scope="row">{app.name}</th>
                <td>{app.active ? host.status?.paused ? 'Paused' : app.id === 'alpine' ? 'Enabled' : 'Running' : 'Stopped'}</td>
                <td>{app.id === 'alpine' ? 'Alpine pipelines' : 'Bundled'}</td>
                <td class="action"><FormButton disabled={store.status === 'loading' || host.busy || (!app.active && !host.canStart)}
                  onclick={() => host.run(`${app.active ? 'stop' : 'start'}-${app.id}`)}>{app.active ? 'Stop' : 'Start'}</FormButton></td>
              </tr>
              {#if app.id === 'alpine' && app.active}
                <tr class="pipeline"><td colspan="4">{#key host}<AlpineJobs {host} />{/key}</td></tr>
              {/if}
            {/each}
          </tbody>
        {/if}
      {/each}
      {#each groups as group (group.id)}
        <tbody>
          <tr class="group">
            <th scope="rowgroup" colspan="4">
              <span class="name">{group.name}</span>
              {#if group.empty}· Nothing installed{:else if group.status === 'ready'}· {count(group.rows.length, 'item')}{/if}
              <span class="summary state {group.tone}"><span class="dot" aria-hidden="true"></span>{group.state}</span>
              {#if group.status === 'ready' && !group.empty}<span class="summary">{group.summary}</span>{/if}
              {#if group.empty && oninstall !== undefined}<button type="button" class="summary to" onclick={() => { oninstall(group.id); }}>Install from the catalogue</button>
              {:else if group.empty}<a class="summary to" href={resolve('/hosting/catalogue')}>Install from the catalogue</a>{/if}
              {#if group.status === 'loading'}<span class="summary">Reading…</span>{/if}
              {#if group.status === 'failed'}<span class="summary problem">{group.problem}</span>{/if}
            </th>
          </tr>
          {#if store.view === 'applications'}<InstallRows rows={installRows(store.installs, group.id, store.places.find((place) => place.id === group.id)?.containers ?? [])} logs={store.logs} onlog={(id) => void store.toggleLog(id)} ondismiss={(id) => { store.dismiss(id); }} />{/if}
          {#each group.rows as row (row.key)}
            {@const opens = row.grouped}
            {@const single = row.containers[0]}
            {@const open = store.open.includes(row.key)}
            <tr id={`hosting-row-${row.key}`} class:wash={row.needsYou} class:container-row={!opens} class={row.tone} data-selection-id={row.selectionId}>
              <th scope="row">
                <ApplicationName {row} machineId={group.id} {open} ontoggle={() => { store.toggle(row.key); }} />
                {#if canReadUsage && store.usageVisible}<ResourceUsage rows={row.containers} />{/if}
              </th>
              <td>
                <span class="state {row.tone}"><span class="dot" aria-hidden="true"></span>{row.state}</span>
                {#if row.grouped}<span class="sub">{row.runningCount} of {row.containers.length} running</span>{/if}
              </td>
              <td class="sub">{update(row)}</td>
              <td class="action">{#if !opens && single !== undefined}<HostingRowActions {store} {showConnections} machineId={group.id} machineName={group.name} container={single} onaction={(opener) => { chooseAction(group, single, opener); }} />{:else if row.projectControls}<RemoveApplication {store} machineId={group.id} machineName={group.name} {row} />{/if}</td>
            </tr>
            {#if opens && open}
              {#if store.only === null || row.managedApplicationId !== null || row.folder !== null || row.files.length > 0}
                <tr class="inner started">
                  <th scope="row" colspan="4"><ApplicationPlacement {row} selectedMachine={store.only !== null} /></th>
                </tr>
              {/if}
              {#if row.managedApplicationId !== null}
                <!-- HOST-036: the result of each install, update and removal, with its time and its actor. -->
                <tr class="inner history">
                  <td colspan="4"><ApplicationEvidence history={store.history} source={store.source} configuration={showConfiguration ? store.configuration : undefined}
                    applicationId={row.managedApplicationId} deviceId={group.id} /></td>
                </tr>
              {/if}
              {@const adopted = row.projectControls ? adoption(row) : null}
              {#if adopted !== null}
                <tr class="inner adopted"><td colspan="4"><AdoptedProject {store} machineId={group.id} machineName={group.name} {row} adoption={adopted} /></td></tr>
              {/if}
              {#each row.containers as container (container.id)}
                <tr class="inner">
                  <th scope="row">
                    <InventorySummaryLink machine={group.id} container={container.id} name={container.name} /> <span class="sub">Container of {row.name}</span>
                    {#if canReadUsage && store.usageVisible}<ResourceUsage rows={[container]} />{/if}
                  </th>
                  <td title={container.status}><span class="state {container.tone}"><span class="dot" aria-hidden="true"></span>{container.state}</span></td>
                  <td class="sub">{container.update?.words ?? ''}</td>
                  <td class="action"><HostingRowActions {store} {showConnections} machineId={group.id} machineName={group.name} {container} onaction={(opener) => { chooseAction(group, container, opener); }} /></td>
                </tr>
              {/each}
            {/if}
          {/each}
        </tbody>
      {/each}
    </table>
  </div>
  {#if store.pane !== null}<ContainerPane store={store.pane.store} name={store.pane.name} />{/if}
{/if}

{#if actionTarget !== null}
  {@const target = actionTarget}
  <ContainerActionDialog calls={store.actions} deviceId={target.machineId} deviceName={target.machineName}
    containerId={target.containerId} name={target.name} returnTo={target.returnTo}
    onClose={() => { actionTarget = null; }} observe={() => store.refreshMachine(target.machineId)} />
{/if}

<style>
  .note {
    margin: var(--space-2) 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  table {
    inline-size: 100%;
    table-layout: fixed;
    border-collapse: separate;
    border-spacing: 0;
    color: var(--text);
    font-size: var(--text-sm);
  }

  caption,
  .hidden {
    position: absolute;
    inline-size: 1px;
    block-size: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }

  th,
  td {
    box-sizing: border-box;
    padding: var(--space-2) var(--space-3);
    border-block-end: var(--border-thin) solid var(--border-subtle);
    font-weight: var(--weight-regular);
    text-align: start;
    vertical-align: middle;
  }

  thead th {
    color: var(--text-secondary);
    font-weight: var(--weight-medium);
  }

  thead th:nth-child(2),
  thead th:nth-child(3) {
    inline-size: 20%;
  }

  thead th:nth-child(4) {
    inline-size: calc(var(--control-lg) * 4 + var(--space-6));
  }

  .action {
    text-align: end;
    white-space: nowrap;
  }

  .group th {
    background: var(--surface-sunken);
    color: var(--text-secondary);
    font-weight: var(--weight-medium);
  }

  .name {
    color: var(--text);
  }

  .summary {
    margin-inline-start: var(--space-3);
    font-weight: var(--weight-regular);
  }

  .to {
    padding: 0;
    border: 0;
    background: none;
    color: var(--accent);
    font: inherit;
    cursor: pointer;
  }

  /* A row that needs the operator has the wash of its status, as in Routes (HSE-002). */
  .wash.down {
    background: var(--status-down-wash);
  }

  .wash.warning,
  .wash.unknown {
    background: var(--status-degraded-wash);
  }

  .inner th {
    padding-inline-start: var(--space-6);
  }

  .sub {
    display: block;
    color: var(--text-secondary);
  }

  td.sub {
    display: table-cell;
  }

  .state {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    white-space: nowrap;
  }

  /* The dot repeats the word beside it; colour is never the only sign (MAT-005). */
  .dot {
    inline-size: var(--space-2);
    block-size: var(--space-2);
    border-radius: var(--radius-pill);
    background: var(--status-unknown);
  }

  .up .dot {
    background: var(--status-up);
  }

  .down .dot {
    background: var(--status-down);
  }

  .warning .dot {
    background: var(--status-warning);
  }

  /* HSE-012: keep actions beside the state when the inventory cannot fit table columns. */
  @container (max-width: 40rem) {
    thead {
      display: none;
    }

    tbody tr:not(.group) {
      display: grid;
      grid-template-columns: minmax(0, 1fr) auto;
      border-block-end: var(--border-thin) solid var(--border-subtle);
    }

    tbody tr:not(.group) > * {
      grid-column: 1;
      padding-block: 0;
      border: 0;
    }

    tbody tr:not(.group) > th {
      padding-block-start: var(--space-2);
    }

    tbody tr:not(.group) > td:nth-last-child(2) {
      padding-block-end: var(--space-2);
    }

    tbody tr:not(.group) > .action {
      grid-row: 1 / span 3;
      grid-column: 2;
      align-self: center;
    }

    tbody tr.container-row > th {
      grid-column: 1 / -1;
    }

    tbody tr.container-row > .action {
      grid-row: 2 / span 2;
    }

    .group th {
      display: block;
    }
  }
  .pipeline td { grid-column: 1 / -1; white-space: normal; }
</style>
