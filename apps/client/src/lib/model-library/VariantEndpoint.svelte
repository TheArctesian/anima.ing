<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { EndpointCalls, EndpointMachine, EndpointReading } from './endpoint/api';

  const { calls, address }: { calls: EndpointCalls; address: string } = $props();
  let machines = $state.raw<readonly EndpointMachine[]>([]);
  let loadingMachines = $state(false);
  let listed = $state(false);
  let machinesError = $state('');
  let busy = $state(false);
  let target = $state('');
  let reading = $state.raw<EndpointReading | null>(null);
  let problem = $state('');
  let generation = 0;
  const supported = $derived(reading?.device.os === 'MACOS' || reading?.device.os === 'LINUX');
  const unsupported = $derived(reading?.device.os === 'WINDOWS' || reading?.device.os === 'IPADOS');

  async function list(): Promise<void> {
    if (loadingMachines || listed) return;
    loadingMachines = true;
    machinesError = '';
    try {
      const result = await calls.machines();
      if (result.ok) {
        machines = result.value;
        listed = true;
      } else machinesError = result.error.message;
    } finally {
      loadingMachines = false;
    }
  }

  async function read(): Promise<void> {
    const current = ++generation;
    reading = null;
    problem = '';
    busy = target !== '';
    if (target === '') return;
    const result = await calls.read(target, address);
    if (current !== generation) return;
    if (result.ok) reading = result.value;
    else problem = result.error.message;
    busy = false;
  }

  function opened(event: Event): void {
    if (event.currentTarget instanceof HTMLDetailsElement && event.currentTarget.open) void list();
  }
</script>

<details class="endpoint" ontoggle={opened}>
  <summary>Model endpoint</summary>
  <div class="body">
    <div class="target">
      <label>
        Machine
        <select value={target} onchange={(event) => { target = event.currentTarget.value; void read(); }} disabled={loadingMachines || machines.length === 0}>
          <option value="">{loadingMachines ? 'Reading machines' : 'Select a machine'}</option>
          {#each machines as machine (machine.id)}
            <option value={machine.id}>{machine.name}{machines.some((entry) => entry.id !== machine.id && entry.name === machine.name) ? ` · ${machine.id}` : ''}</option>
          {/each}
        </select>
      </label>
      {#if target !== ''}
        <FormButton size="sm" tone="ghost" reflow {busy} pendingLabel="Reading endpoint" onclick={() => void read()}>Read again</FormButton>
      {/if}
    </div>
    {#if machinesError !== ''}
      <p role="alert">{machinesError}</p>
      <FormButton size="sm" tone="ghost" reflow onclick={() => void list()}>Read machines again</FormButton>
    {:else if listed && machines.length === 0}
      <p>The Hub listed no machines.</p>
    {/if}
    {#if problem !== ''}<p role="alert">{problem}</p>{/if}
    {#if reading !== null}
      <dl aria-live="polite">
        <div><dt>Machine</dt><dd>{reading.device.name}</dd></div>
        <div><dt>Variant</dt><dd><code>{address}</code></dd></div>
        <div><dt>Aliases for {reading.model}</dt><dd>{reading.aliases.length === 0 ? 'None' : reading.aliases.join(', ')}</dd></div>
        <div><dt>Local address</dt><dd>{supported ? 'Unavailable off-host · listener unverified' : unsupported ? 'Unsupported on this platform' : 'Platform unknown · listener unverified'}</dd></div>
        <div><dt>Catalogue observation</dt><dd>{reading.catalogueLoads.length === 0 ? 'No eligible entry on this machine' : reading.catalogueLoads.map((load) => load ?? 'Load unknown').join(', ')}</dd></div>
      </dl>
    {/if}
  </div>
</details>

<style>
  .endpoint {
    overflow-wrap: anywhere;
    padding: var(--space-3) var(--space-4);
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  @container (max-width: 20rem) {
    .endpoint {
      padding-inline: var(--space-2);
    }
  }

  summary {
    font-weight: var(--weight-medium);
    cursor: pointer;
  }

  .body {
    grid-template-columns: minmax(0, 1fr);
    display: grid;
    gap: var(--space-3);
    padding-block-start: var(--space-3);
  }

  .target {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--space-2);
  }

  label {
    display: grid;
    min-inline-size: 0;
    max-inline-size: 100%;
    gap: var(--space-1);
  }

  select {
    box-sizing: border-box;
    min-inline-size: 0;
    inline-size: 100%;
    min-block-size: var(--control-md);
    padding-inline: var(--space-2);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-sm);
    background: var(--surface-base);
    color: var(--text);
  }

  @media (max-width: 767.98px) {
    summary {
      box-sizing: border-box;
      min-block-size: var(--target-min-touch);
      padding-block: var(--space-2);
    }

    select { min-block-size: max(var(--control-md), var(--target-min-touch)); }
  }

  dl {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 10rem), 1fr));
    gap: var(--space-3);
  }

  dt { color: var(--text-secondary); }
  dl, dd, p { margin: 0; }
  dd { overflow-wrap: anywhere; }
</style>
