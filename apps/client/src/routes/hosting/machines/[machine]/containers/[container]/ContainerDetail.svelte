<script lang="ts">
  import { resolve } from '$app/paths';
  import { usePage } from '$lib/page/workspace/context';
  const page = usePage();
  import { inventoryApi, inventoryIdentity, type InventorySummary } from '$lib/containers/summary/api';
  import ErrorState from '$lib/states/ErrorState.svelte';
  import { useHub } from '$lib/hub/context';

  const inventory = inventoryApi(useHub());
  const machine = $derived(page.params.machine ?? '');
  const container = $derived(page.params.container ?? '');
  let summary = $state<InventorySummary | null>(null);
  let back: HTMLAnchorElement;
  let request = $state(0);
  let busy = $state(true);
  let problem = $state('');
  const date = new Intl.DateTimeFormat(undefined, { dateStyle: 'medium', timeStyle: 'short' });

  const stateWords: Record<InventorySummary['observedState'], string> = {
    RUNNING: 'Running', EXITED: 'Exited', RESTARTING: 'Restarting', PAUSED: 'Paused',
    CREATED: 'Created', REMOVING: 'Removing', DEAD: 'Dead', UNKNOWN: 'Unknown',
  };
  const healthWords: Record<InventorySummary['observedHealth'], string> = {
    HEALTHY: 'Healthy', UNHEALTHY: 'Unhealthy', STARTING: 'Starting', NONE: 'None reported',
  };

  async function load(deviceId: string, containerId: string, signal: AbortSignal): Promise<void> {
    if (!inventoryIdentity(deviceId, containerId)) {
      busy = false;
      problem = 'Use the exact device and container IDs from the inventory.';
      return;
    }
    const result = await inventory(deviceId.toLowerCase());
    if (signal.aborted) return;
    if (result.ok) summary = result.value.containers.find((row) => row.containerId.toLowerCase() === containerId.toLowerCase()) ?? null;
    else problem = result.error.message;
    busy = false;
  }

  function retry(event?: MouseEvent): void {
    if (event?.detail === 0) back.focus();
    request += 1;
  }

  $effect(() => {
    void request;
    const abort = new AbortController();
    summary = null;
    problem = '';
    busy = true;
    void load(machine, container, abort.signal);
    return () => abort.abort();
  });
</script>

<section class="inventory" aria-label="Container inventory summary">
  <a bind:this={back} href={resolve('/hosting/machines/[machine]', { machine })}>Back to machine</a>
  {#if summary !== null}
    <header>
      <p>Container inventory</p>
      <h2>{summary.name}</h2>
      <p class="image"><code>{summary.image}</code></p>
    </header>
    <dl class="facts" aria-label="Observed container state">
      <div><dt>Observed state</dt><dd>{stateWords[summary.observedState]}</dd></div>
      <div><dt>Observed health</dt><dd>{healthWords[summary.observedHealth]}</dd></div>
      <div><dt>Created</dt><dd>{summary.createdAt === null ? 'Unknown' : date.format(new Date(summary.createdAt))}</dd></div>
    </dl>
    <section class="ports" aria-label="Observed ports">
      <h3>Observed ports</h3>
      {#if summary.ports.length > 0}
        <ul>{#each summary.ports as port, index (index)}<li><code>{port}</code></li>{/each}</ul>
      {:else}<p>No ports reported.</p>{/if}
    </section>
    <details>
      <summary>Container references</summary>
      <dl>
        <div><dt>Device ID</dt><dd><code>{machine}</code></dd></div>
        <div><dt>Container ID</dt><dd><code>{summary.containerId}</code></dd></div>
        <div><dt>Managed application</dt><dd>{#if summary.managedApplicationId === null}Unassigned{:else}<code>{summary.managedApplicationId}</code>{/if}</dd></div>
      </dl>
    </details>
  {:else}
    <h2>Container inventory</h2>
    {#if busy}<p role="status">Reading the container inventory…</p>
    {:else if problem !== '' && inventoryIdentity(machine, container)}
      <ErrorState message={problem} onRetry={retry} />
    {:else if problem !== ''}<p role="alert">{problem}</p>
    {:else}<p>No matching container on this device.</p>{/if}
  {/if}
</section>

<style>
  .inventory { display: grid; grid-template-columns: minmax(0, 1fr); overflow-wrap: anywhere; gap: var(--space-5); max-inline-size: 52rem; }
  .inventory > a { justify-self: start; color: var(--accent); text-underline-offset: 0.15em; }
  header { display: grid; gap: var(--space-2); }
  h2, h3, p, dl, dd, ul { margin: 0; }
  h3, header > p { font-size: var(--text-sm); }
  p, dd { color: var(--text-secondary); }
  .facts { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(10rem, 100%), 1fr)); gap: var(--space-4); padding: var(--space-4); background: var(--surface-base); border: var(--border-thin) solid var(--border-subtle); border-radius: var(--radius-md); }
  dt { font-weight: var(--weight-medium); }
  dd { margin-block-start: var(--space-1); }
  .ports { display: grid; gap: var(--space-3); }
  .ports ul { padding-inline-start: var(--space-5); }
  details { border-block-start: var(--border-thin) solid var(--border-subtle); padding-block-start: var(--space-3); }
  details dl { display: grid; gap: var(--space-3); margin-block-start: var(--space-3); }
  summary { cursor: pointer; }

  @media (max-width: 767.98px), (pointer: coarse) {
    .inventory > a, summary, .inventory :global(button) {
      min-block-size: var(--target-min-touch);
      align-content: center;
    }
  }

  /* Keep the retry action above the fixed navigation when large text wraps. */
  @container (width < 17rem) {
    .inventory { gap: var(--space-3); }
    .inventory :global([role='alert']) { padding: var(--space-2) 0; }
    .inventory :global(button) { min-block-size: max(var(--target-min-touch), var(--space-8)); }
  }
</style>
