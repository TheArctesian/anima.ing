<script lang="ts">
  import { SvelteMap } from 'svelte/reactivity';
  import PanelSummary from '$lib/forms/disclosure/PanelSummary.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import type { HubResult } from '$lib/hub/hub';
  import { formatBytes, formatSpeed } from '$lib/metrics/units';
  import type { FitMachine, FitRequest, ModelFit } from './api';
  import FitBadge from './FitBadge.svelte';
  import type { LibraryStore } from './store.svelte';

  const { store, address }: { store: LibraryStore; address: string } = $props();
  const MAX_CONTEXT = 2_147_483_647;
  const number = new Intl.NumberFormat();
  let machines = $state.raw<HubResult<readonly FitMachine[]> | null>(null);
  let loadingMachines = $state(false);
  let chosen = $state('');
  const deviceId = $derived(store.deviceId ?? chosen);
  const canCompare = $derived(store.deviceId !== undefined || (machines?.ok === true && machines.value.some((machine) => machine.id === deviceId)));
  let context = $state<number | null>(8192);
  let pending = $state.raw<FitRequest | null>(null);
  let answer = $state.raw<{ request: FitRequest; result: HubResult<ModelFit | null> } | null>(null);
  let generation = 0;

  const nameCounts = $derived.by(() => {
    const counts = new SvelteMap<string, number>();
    for (const machine of machines?.ok ? machines.value : []) {
      counts.set(machine.name, (counts.get(machine.name) ?? 0) + 1);
    }
    return counts;
  });
  const busy = $derived(matches(pending, address, deviceId, context));
  const visible = $derived(answer !== null && matches(answer.request, address, deviceId, context) ? answer.result : null);

  function matches(request: FitRequest | null, variant: string, device: string, tokens: number | null): boolean {
    return request?.address === variant && request.deviceId === device && request.contextTokens === tokens;
  }

  async function loadMachines(): Promise<void> {
    loadingMachines = true;
    machines = await store.fitMachines();
    loadingMachines = false;
  }

  function onToggle(event: Event & { currentTarget: HTMLDetailsElement }): void {
    if (store.deviceId === undefined && event.currentTarget.open && machines === null && !loadingMachines) void loadMachines();
  }

  function machineLabel(machine: FitMachine): string {
    return (nameCounts.get(machine.name) ?? 0) > 1 ? `${machine.name} (${machine.id})` : machine.name;
  }

  async function compare(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (busy || !canCompare) return;
    if (typeof context !== 'number' || !Number.isInteger(context) || context < 1 || context > MAX_CONTEXT) return;
    const request: FitRequest = { address, deviceId, contextTokens: context };
    const read = ++generation;
    pending = request;
    answer = null;
    const result = await store.compareFit(request);
    if (read !== generation) return;
    pending = null;
    answer = { request, result };
  }
</script>

<details ontoggle={onToggle}>
  <PanelSummary label={store.deviceId === undefined ? 'Compare fit on a machine' : 'Compare fit on this machine'} />
  <div class="content">
    <p class="variant">{address}</p>
    {#if store.deviceId !== undefined || (machines?.ok === true && machines.value.length > 0)}
      <form onsubmit={compare}>
        {#if store.deviceId !== undefined}
          <div class="target"><span>Target machine</span><strong>{store.machines[0]?.place.name ?? store.deviceId}</strong></div>
        {:else if machines?.ok}
          <label>
            <span>Target machine</span>
            <Select bind:value={chosen} required wrap>
              <option value="">Choose a machine</option>
              {#each machines.value as machine (machine.id)}<option value={machine.id}>{machineLabel(machine)}</option>{/each}
            </Select>
          </label>
        {/if}
        <label>
          <span>Context tokens</span>
          <Input type="number" bind:value={context} min={1} max={MAX_CONTEXT} step={1} required />
        </label>
        <FormButton type="submit" size="sm" reflow {busy}>{busy ? 'Estimating…' : 'Estimate'}</FormButton>
      </form>
    {:else if loadingMachines}
      <p role="status">Reading machines…</p>
    {:else if machines !== null && !machines.ok}
      <p class="problem" role="alert">{machines.error.message}</p>
      <div><FormButton size="sm" onclick={() => void loadMachines()}>Read again</FormButton></div>
    {:else if machines?.ok}
      <p>No machines are registered on this hub.</p>
    {/if}

    {#if visible !== null}
      {#if !visible.ok}
        <p class="problem" role="alert">{visible.error.message}</p>
      {:else if visible.value === null}
        <p role="status">The hub has no hardware estimate for this machine.</p>
      {:else}
        {@const fit = visible.value}
        <div class="result" role="status">
          <div class="verdict"><strong>{fit.place.name}</strong><FitBadge {fit} /></div>
          <p>{fit.reason}</p>
          {#if fit.speed}<p>{formatSpeed(fit.speed)} · {fit.speed.basis}</p>{/if}
          <dl>
            {#if fit.contextTokens != null}
              <div><dt>Estimated context</dt><dd>{number.format(fit.contextTokens)} tokens</dd></div>
            {/if}
            {#if fit.largestContext != null}
              <div><dt>Fitting context</dt><dd>{number.format(fit.largestContext)} tokens</dd></div>
            {/if}
            {#if fit.neededBytes != null}
              <div><dt>{fit.state === 'REDUCED_CONTEXT' ? 'Memory at fitting context' : 'Memory needed'}</dt><dd>{formatBytes(fit.neededBytes)}</dd></div>
            {/if}
            {#if fit.usableBytes != null}
              <div><dt>Memory available to models</dt><dd>{formatBytes(fit.usableBytes)}</dd></div>
            {/if}
          </dl>
        </div>
      {/if}
    {/if}
  </div>
</details>

<style>
  details {
    margin-inline: var(--space-4);
    padding-inline: var(--space-3);
    overflow-wrap: anywhere;
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    background: var(--surface-base);
  }

  @container (max-width: 20rem) {
    details { margin-inline: var(--space-2); padding-inline: var(--space-2); }
  }

  @media (max-width: 767.98px) {
    form :global(input) { min-block-size: var(--target-min-touch); }
  }

  .content {
    display: grid;
    gap: var(--space-3);
    padding-block-end: var(--space-3);
    grid-template-columns: minmax(0, 1fr);
  }

  form {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    align-items: end;
  }

  .target { display: grid; gap: var(--space-1); overflow-wrap: anywhere; }

  label {
    display: grid;
    flex: 1 1 8rem;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-1);
    min-inline-size: 0;
  }

  label,
  dt,
  .variant {
    color: var(--text-secondary);
  }

  .variant {
    overflow-wrap: anywhere;
    font-family: var(--font-mono);
  }

  p,
  dl,
  dd {
    margin: 0;
  }

  .problem {
    color: var(--status-down-text);
  }

  .result {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-2);
    padding-block-start: var(--space-2);
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  .verdict {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    align-items: center;
    justify-content: space-between;
  }

  .verdict :global(.badge) {
    box-sizing: border-box;
    max-inline-size: 100%;
    min-block-size: var(--space-5);
    block-size: auto;
    white-space: normal;
  }

  dl {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 9rem), 1fr));
    gap: var(--space-2);
  }
</style>
