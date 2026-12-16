<script lang="ts">
  import { resolve } from '$app/paths';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import CleanUpDialog from '../cleanup/CleanUpDialog.svelte';
  import type { CleanUpCalls } from '../cleanup/api';
  import { setupProblem } from '../readiness/observations';
  import ErrorState from '$lib/states/ErrorState.svelte';
  import HostingToolbar from '../toolbar/HostingToolbar.svelte';
  import Workspace from '../workspace/Workspace.svelte';
  import UsageMap from './UsageMap.svelte';
  import ResourceUsage from './ResourceUsage.svelte';
  import { series } from './area';
  import DockerUsage from './DockerUsage.svelte';
  import type { VolumeStore } from './store.svelte';
  import { volumeGroups, volumePills } from './volumes';

  /**
   * HSE-015, stage 1: the volumes of all machines in one list, one group for each machine as in Applications (HSE-002),
   * read only. A volume that no container uses is marked. Stage 2 adds the actions of a volume.
   */
  const { store, machineDetail = false, cleanUp }: { store: VolumeStore; machineDetail?: boolean; cleanUp?: CleanUpCalls } = $props();
  let reviewing = $state<{ id: string; name: string } | null>(null);
  const pending = $derived(store.places.some((place) => place.status === 'loading'));
  const failed = $derived(store.places.filter((place) => place.status === 'failed').length);

  const groups = $derived(volumeGroups(store.places, { search: store.search, machine: store.machine, show: store.show, sort: store.sort.value }, machineDetail));
  let key = $state('');
  const resources = $derived(groups.flatMap((group) => group.rows.map((row) => ({ group, row }))));
  const index = $derived(resources.findIndex((resource) => resource.row.key === key));
  const current = $derived(resources[index]);
  const withImages = $derived(!machineDetail && groups.some((group) => group.rows.some((row) => row.image)));
  function step(offset: number): void {
    key = resources[index + offset]?.row.key ?? '';
  }
</script>

{#if cleanUp && reviewing}
  <CleanUpDialog calls={cleanUp} machine={reviewing} onClose={() => { reviewing = null; }} />
{/if}

{#snippet inventory()}
{#if store.status === 'failed'}
  <ErrorState message={store.problem} onRetry={() => void store.load()} />
{:else}
  <HostingToolbar find={machineDetail ? 'Find a volume' : 'Find a resource'} bind:search={store.search} pills={volumePills(store.places, machineDetail, store.show)} bind:pill={store.show} machines={machineDetail ? undefined : store.places} bind:machine={store.machine}
    sorts={store.sort.choices} bind:sort={store.sort.value} readAt={store.readAt} busy={store.status === 'loading'} onrefresh={() => void store.load()} />
  {#if !machineDetail}
    <p class="hint">Docker reports current use. Cleanup excludes volumes, including those marked “Not used”.</p>
  {/if}
  {#if groups.length === 0 && !pending && store.status === 'ready'}
    <div class="empty">
      <span role="status">{store.places.length === 0 ? 'No machines found.' : 'No resources match in the available reports.'}</span>
      {#if store.search !== '' || store.machine !== '' || store.show !== 'all'}
        <FormButton size="sm" onclick={() => { store.machine = ''; store.show = 'all'; store.search = ''; }}>Clear filters</FormButton>
      {/if}
    </div>
  {/if}
  {#if failed > 0 && (store.search.trim() !== '' || store.show !== 'all')}
    <p class="hint">Machine reports unavailable across the fleet · {failed}</p>
  {/if}
  <div class="inventory">
    <table>
      <caption>Storage on each machine</caption>
      {#each groups as group (group.id)}
        {@const place = store.places.find((each) => each.id === group.id)}
        <tbody>
          <tr class="group">
            <th scope="rowgroup" colspan={withImages ? 4 : 3}>
              <div class="heading">
                <Icon name="carbon:bare-metal-server" />
                {#if machineDetail}
                  <span class="name">{group.name}</span>
                {:else}
                  <a class="name" href={resolve('/hosting/machines/[machine]', { machine: group.id })}>{group.name}</a>
                {/if}
                {#if group.empty}· No volumes{/if}
                <span class="summary state {group.tone}"><span class="dot" aria-hidden="true"></span>{group.state}</span>
                {#if group.status === 'ready' && !group.empty}<span class="summary">{group.summary}</span>{/if}
                {#if group.status === 'loading'}<span class="summary">Reading…</span>{/if}
                {#if cleanUp && store.status === 'ready' && place && !place.androidNode && setupProblem(place.setup) === null && group.status === 'ready'}
                  <span class="review">
                    <FormButton size="sm" icon="carbon:trash-can" aria-label="Review cleanup on {group.name}" onclick={() => { reviewing = { id: group.id, name: group.name }; }}>Review cleanup</FormButton>
                  </span>
                {/if}
              </div>
              {#if group.status === 'failed'}<span class="summary problem">{group.problem}</span>{/if}
              {#if !machineDetail && group.status === 'ready'}
                <div class="totals">
                  {#each group.usage.filter((entry) => ['Local Volumes', 'Images'].includes(entry.type)) as entry (entry.type)}
                    <span><strong>{entry.size || 'Not reported'}</strong> {entry.type}</span>
                  {/each}
                </div>
                <UsageMap {group} selected={key} select={(row) => { key = row.key; }} />
              {/if}
              {#if group.status === 'ready'}<DockerUsage usage={group.usage} images={group.images} expanded={machineDetail} />{/if}
            </th>
          </tr>
          {#if group.rows.length}
            <tr class="group columns">
              <th scope="col">{withImages ? 'Name' : 'Volume'}</th>
              {#if withImages}<th scope="col">Type</th>{/if}
              <th scope="col">Used by</th><th scope="col">Size</th>
            </tr>
          {/if}
          {#each group.rows as row (row.key)}
            <tr class:selected={row.key === key}>
              <th scope="row" class="volume">
                {#if machineDetail}
                  <a href="{resolve('/hosting/storage/[machine]/volume', { machine: group.id })}?volume={encodeURIComponent(row.name)}">{row.name}</a>
                {:else}
                  <button type="button" class="inspect" aria-pressed={row.key === key} onclick={() => { key = row.key; }}>
                    <span class="swatch" style:background="var(--{series(row)})"></span>{row.name}
                  </button>
                {/if}
                {#if row.driver !== ''}<span class="driver">Driver {row.driver}</span>{/if}
              </th>
              {#if withImages}<td class="kind">{row.image ? 'Image' : 'Volume'}</td>{/if}
              <td class="sub">{#if row.unused}<span class="mark">Not used</span>{:else}{row.usedBy}{/if}</td>
              <td class="size">{row.size}</td>
            </tr>
          {/each}
        </tbody>
      {/each}
    </table>
  </div>
{/if}

{/snippet}

{#if machineDetail}
  {@render inventory()}
{:else}
  <Workspace title={current?.row.name ?? ''} identity={key} open={!!current && store.status === 'ready'}
    subtitle={current?.group.name} onclose={() => { key = ''; }}
    previous={index > 0 ? () => step(-1) : undefined}
    next={index + 1 < resources.length ? () => step(1) : undefined}>
    {@render inventory()}
    {#snippet inspector(full: boolean)}
      {#if current}<ResourceUsage {...current} {full} />{/if}
    {/snippet}
  </Workspace>
{/if}

<style>
  .totals { display: flex; gap: var(--space-3); flex-wrap: wrap; }
  .totals:not(:empty) { margin-block-start: var(--space-2); }
  strong { color: var(--text); font-size: var(--text-md); font-variant-numeric: tabular-nums; }
  .inspect {
    padding: 0;
    background: transparent;
    border: 0;
    font: inherit;
    color: inherit;
    cursor: pointer;
    text-align: start;
    min-block-size: var(--space-6);
    overflow-wrap: anywhere;
  }
  .inspect:hover { text-decoration: underline; }
  .swatch {
    display: inline-block;
    margin-inline-end: var(--space-2);
    inline-size: var(--space-3);
    block-size: var(--space-3);
    border-radius: var(--radius-sm);
  }
  .selected { background: var(--surface-selected); }
  .selected th { box-shadow: inset var(--border-focus) 0 var(--accent); }

  .inventory { container-type: inline-size; }
  .heading, .empty {
    display: flex;
    gap: var(--space-2) var(--space-3);
    flex-wrap: wrap;
    align-items: center;
  }

  .review { margin-inline-start: auto; }
  .empty { justify-content: center; padding: var(--space-5); }
  .hint, .empty { color: var(--text-secondary); font-size: var(--text-sm); }
  .problem { display: block; margin-block-start: var(--space-2); color: var(--status-warning-text); }
  .name { font-size: var(--text-md); text-underline-offset: 0.15em; }
  tbody tr:not(.group):is(:hover, :focus-within) { background: var(--surface-hover); }
  table {
    inline-size: 100%;
    table-layout: auto;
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
    padding: var(--space-3) var(--space-4);
    border-block-end: var(--border-thin) solid var(--border-subtle);
    font-weight: var(--weight-regular);
    text-align: start;
    vertical-align: middle;
    overflow-wrap: anywhere;
  }

  .columns th {
    color: var(--text-secondary);
    font-weight: var(--weight-medium);
  }

  .columns th:nth-last-child(2) {
    inline-size: 28%;
  }

  .columns th:last-child {
    inline-size: 15%;
    text-align: end;
  }

  .size {
    font-variant-numeric: tabular-nums;
    text-align: end;
  }

  .group th {
    background: var(--surface-base);
    color: var(--text-secondary);
    font-weight: var(--weight-medium);
  }

  .name {
    color: var(--text);
  }

  .volume {
    font-weight: var(--weight-medium);
  }

  .volume a {
    color: var(--accent);
    text-underline-offset: 0.15em;
  }

  .summary {
    font-weight: var(--weight-regular);
  }

  .sub,
  .driver {
    color: var(--text-secondary);
  }

  .driver {
    display: block;
    font-weight: var(--weight-regular);
  }

  /* The mark is a word with a border that repeats it (MAT-005). */
  .mark {
    padding: 0 var(--space-2);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-pill);
    color: var(--text-secondary);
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

  /* HSE-012: on a phone a row is the name of the volume, with what uses it and its size below it, under the header of
     its machine; the column heads are not shown. */
  @container (max-width: 34rem) {
    .columns {
      display: none;
    }

    tbody tr:not(.group) {
      display: grid;
      grid-template-columns: minmax(0, 1fr) auto;
      border-block-end: var(--border-thin) solid var(--border-subtle);
    }

    tbody tr:not(.group) > * {
      padding-block: 0;
      border: 0;
    }

    tbody tr:not(.group) > th {
      grid-column: 1 / span 2;
      padding-block-start: var(--space-2);
    }

    tbody tr:not(.group) > td {
      padding-block-end: var(--space-2);
    }

    tbody tr:has(.kind) {
      grid-template-columns: auto minmax(0, 1fr) auto;
    }
    tbody tr:has(.kind) > th { grid-column: 1 / -1; }
    .kind { color: var(--text-secondary); padding-inline-end: 0; }
    .group th {
      display: block;
    }
  }
</style>
