<script lang="ts">
  import { resolve } from '$app/paths';
  import { tick } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import { hostingApi, type Machine } from '$lib/hosting/api';
  import InstallOutcome from '$lib/hosting/requests/InstallOutcome.svelte';
  import InstallReceipt from '$lib/hosting/requests/InstallReceipt.svelte';
  import { reviewApi } from '$lib/hosting/requests/api';
  import type { HostingApplyRecoveryInput, HostingApplyRecoverySource, WorkJobState } from '$lib/hub/generated/graphql';
  import { useHub } from '$lib/hub/context';
  import LoadingState from '$lib/states/LoadingState.svelte';
  import { recoveryApi, type RecoveryRow } from './api';

  const { device, application }: { device: string; application: string } = $props();
  const hub = useHub();
  const read = recoveryApi(hub);
  const observation = reviewApi(hub);
  const when = new Intl.DateTimeFormat(undefined, { dateStyle: 'medium', timeStyle: 'short' });
  const STATES: readonly [WorkJobState, string][] = [
    ['QUEUED', 'Queued'], ['CLAIMED', 'Claimed'], ['PREPARING', 'Preparing'], ['RUNNING', 'Running'],
    ['FINISHING', 'Finishing'], ['DONE', 'Completed'], ['FAILED', 'Failed'], ['STOPPED', 'Stopped'],
  ];
  const HEALTH: ReadonlyMap<RecoveryRow['observedHealth'], string> = new Map([
    ['HEALTHY', 'Healthy'], ['UNHEALTHY', 'Unhealthy'], ['NO_CHECK', 'No health check'],
    ['NOT_WAITED', 'Health check was not awaited'], ['UNKNOWN', 'Unknown'],
  ]);
  let machines = $state<readonly Machine[]>([]);
  let target = $state('');
  let applicationId = $state<string | number | null>('');
  let jobState = $state<WorkJobState | ''>('');
  let source = $state<HostingApplyRecoverySource | ''>('');
  let rows = $state<RecoveryRow[]>([]);
  let cursor = $state<string | null>(null);
  let selected = $state<RecoveryRow | null>(null);
  let receipt = $state<HTMLElement>();
  let filters: HTMLFormElement;
  let filter: HostingApplyRecoveryInput = {};
  let loading = $state(true);
  let problem = $state('');
  let generation = 0;

  $effect(() => {
    const initial = { deviceId: device || null, applicationId: application || null };
    target = device;
    applicationId = application;
    void run(initial);
    let current = true;
    void hostingApi(hub).machines().then((result) => {
      if (current && result.ok) machines = result.value;
    });
    return () => { current = false; generation++; };
  });

  async function run(input: HostingApplyRecoveryInput, after: string | null = null, older?: HTMLButtonElement): Promise<void> {
    const token = ++generation;
    loading = true;
    problem = '';
    if (after === null) {
      filter = input;
      rows = [];
      cursor = null;
      selected = null;
    }
    const result = await read({ ...input, after });
    if (token !== generation) return;
    loading = false;
    if (!result.ok) {
      problem = result.error.code === 'FORBIDDEN'
        ? 'This sign-in cannot recover those installs.'
        : 'Could not read install history. Refresh the results to start again.';
      // The failed page removes its button. Respect any focus change during the read.
      if (older === document.activeElement) {
        filters.querySelector<HTMLButtonElement>('button[type="submit"]')?.focus();
      }
      cursor = null;
      return;
    }
    const next = result.value.hostingApplyRecovery;
    rows = after === null ? next.rows : [...rows, ...next.rows];
    cursor = next.nextCursor;
  }

  function applyFilters(event: SubmitEvent): void {
    event.preventDefault();
    void run({
      deviceId: target || null,
      applicationId: typeof applicationId === 'string' ? applicationId.trim() || null : null,
      state: jobState || null,
      source: source || null,
    });
  }

  function machineName(id: string): string {
    return machines.find((machine) => machine.id === id)?.name ?? id;
  }

  async function inspect(row: RecoveryRow): Promise<void> {
    selected = selected?.operationId === row.operationId ? null : row;
    if (selected === null) return;
    await tick();
    receipt?.focus({ preventScroll: true });
    receipt?.scrollIntoView({ block: 'center' });
  }
</script>

<section class="recovery" aria-labelledby="recovery-title">
  <header>
    <h2 id="recovery-title">Recover installs</h2>
    <p>Find an install you started. Check its progress and the last reported application health.</p>
  </header>
  <form bind:this={filters} onsubmit={applyFilters} aria-label="Filter install history">
    <div class="field">
      <label for="recovery-machine">Machine</label>
      <Select id="recovery-machine" bind:value={target}>
        <option value="">Any machine</option>
        {#if target !== '' && machines.every((machine) => machine.id !== target)}
          <option value={target}>{target}</option>
        {/if}
        {#each machines as machine (machine.id)}
          <option value={machine.id}>{machine.name}</option>
        {/each}
      </Select>
    </div>
    <div class="field">
      <label for="recovery-application">Application ID</label>
      <Input id="recovery-application" bind:value={applicationId} placeholder="Any application" />
    </div>
    <div class="field">
      <label for="recovery-state">State</label>
      <Select id="recovery-state" bind:value={jobState}>
        <option value="">Any state</option>
        {#each STATES as [value, label] (value)}
          <option {value}>{label}</option>
        {/each}
      </Select>
    </div>
    <div class="field">
      <label for="recovery-source">Source</label>
      <Select id="recovery-source" bind:value={source}>
        <option value="">Any source</option>
        <option value="HANDOFF">Reviewed handoff</option>
        <option value="DIRECT">Direct submission</option>
      </Select>
    </div>
    <FormButton type="submit" tone="secondary">Refresh results</FormButton>
  </form>

  {#if problem !== ''}<p role="status">{problem}</p>{/if}
  {#if loading && rows.length === 0}
    <LoadingState label="Reading install history" />
  {:else if rows.length === 0 && problem === ''}
    <p class="empty" role="status">No installs match these filters.</p>
  {:else if rows.length > 0}
    <ul class="operations" aria-label="Recovered installs">
      {#each rows as row (row.operationId)}
        <li class:selected={selected?.operationId === row.operationId}>
          <div class="identity">
            <strong>{machineName(row.deviceId)}</strong>
            <span class="muted">{row.source === 'HANDOFF' ? 'Reviewed handoff' : 'Direct submission'}</span>
            <time class="muted" datetime={row.queuedAt}>{when.format(new Date(row.queuedAt))}</time>
          </div>
          <InstallOutcome compact state={STATES.find(([value]) => value === row.state)?.[1] ?? 'Unknown state'}
            health={HEALTH.get(row.observedHealth) ?? 'Health unavailable'} />
          <span class="operation">Operation ID <code>{row.operationId}</code></span>
          {#if row.requestId !== null}
            <a href={resolve('/hosting/requests/[request]', { request: row.requestId })}>Open receipt</a>
          {:else}
            <FormButton size="sm" tone="ghost" aria-expanded={selected?.operationId === row.operationId} onclick={() => void inspect(row)}>Inspect operation</FormButton>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}

  {#if selected !== null}
    {@const row = selected}
    {#key row.operationId}
      <div class="detail" bind:this={receipt} tabindex="-1">
        <InstallReceipt applicationId={row.applicationId} id={row.operationId} observe={() => observation.install({
          jobId: row.operationId, applicationId: row.applicationId, deviceId: row.deviceId,
        })} />
      </div>
    {/key}
  {/if}
  {#if cursor !== null}
    <FormButton tone="secondary" busy={loading} onclick={(event) => { if (!loading) void run(filter, cursor, event.currentTarget); }}>
      Load older installs
    </FormButton>
  {/if}
</section>

<style>
  .recovery {
    display: grid;
    container-type: inline-size;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-4);
  }
  header, form, .field, li > div { display: grid; gap: var(--space-1); }
  h2, p { margin: 0; }
  h2 { font-size: var(--text-lg); font-weight: var(--weight-medium); }
  p, label, .muted, code { color: var(--text-secondary); }
  form {
    grid-template-columns: repeat(4, minmax(0, 1fr)) auto;
    gap: var(--space-3);
    align-items: end;
    padding: var(--space-4);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-lg);
    background: var(--surface-raised);
  }

  .detail {
    scroll-margin-block: var(--space-5);
    border-radius: var(--radius-lg);
    background: var(--surface-raised);
  }

  .detail:focus-visible { outline: var(--border-focus) solid var(--focus-ring); }
  .field { min-inline-size: 0; font-size: var(--text-sm); }
  .field :global(.select), .field :global(.with-icon) { inline-size: 100%; min-inline-size: 0; }
  strong { font-size: var(--text-md); font-weight: var(--weight-medium); }
  .selected { background: var(--surface-selected); box-shadow: inset var(--border-focus) 0 var(--accent); }
  .operation {
    grid-column: 1 / -1;
    grid-row: 2;
    font-size: var(--text-xs);
    color: var(--text-secondary);
    overflow-wrap: anywhere;
  }
  .operation code { margin-inline-start: var(--space-1); }


  .operations {
    display: grid;
    padding: 0;
    margin: 0;
    list-style: none;
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-lg);
    background: var(--surface-raised);
  }

  li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 2fr) minmax(9rem, auto);
    gap: var(--space-2) var(--space-4);
    align-items: center;
    padding: var(--space-3) var(--space-4);
    font-size: var(--text-sm);
  }

  li + li { border-block-start: var(--border-thin) solid var(--border-subtle); }
  code, .identity { min-inline-size: 0; overflow-wrap: anywhere; }
  a { color: var(--accent); justify-self: start; }
  a:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--space-1);
  }

  @media (max-width: 767.98px), (pointer: coarse) {
    a {
      display: inline-flex;
      align-items: center;
      min-block-size: var(--target-min-touch);
    }
  }
  .empty { padding: var(--space-4); }

  @container (max-width: 46rem) {
    form { grid-template-columns: repeat(2, minmax(0, 1fr)); }
    form :global(button) { grid-column: 1 / -1; justify-self: start; }
    li { grid-template-columns: minmax(0, 1fr) auto; gap: var(--space-3); }
    li :global(dl) { grid-column: 1 / -1; grid-row: 2; }
    .operation { grid-row: 3; }
  }

  @container (max-width: 24rem) {
    form, li { grid-template-columns: minmax(0, 1fr); }
    li :global(button) { justify-self: start; }
  }
</style>
