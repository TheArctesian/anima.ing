<script lang="ts">
  import { resolve } from '$app/paths';
  import { page } from '$app/state';
  import InventorySummaryLink from '$lib/containers/summary/InventorySummaryLink.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import { volumeDetailApi, volumeEvidence, type ObservedVolume } from '$lib/hosting/storage/api';
  import { useHub } from '$lib/hub/context';
  import { needsNewerHub } from '$lib/hub/hub';
  import ErrorState from '$lib/states/ErrorState.svelte';

  const detail = volumeDetailApi(useHub());
  const machine = $derived(page.params.machine ?? '');
  const name = $derived(page.url.searchParams.get('volume') ?? '');
  let volume = $state<ObservedVolume | null>(null);
  let problem = $state('');
  let requiresUpdate = $state(false);
  let busy = $state(true);
  let request = $state(0);

  async function load(deviceId: string, selected: string, signal: AbortSignal): Promise<void> {
    if (deviceId === '' || selected === '') {
      busy = false;
      problem = 'Choose a volume from Storage.';
      return;
    }
    const result = await detail(deviceId);
    if (signal.aborted) return;
    if (result.ok) volume = result.value.containerStorage.volumes.find((row) => row.name === selected) ?? null;
    else if (needsNewerHub(result.error)) requiresUpdate = true;
    else problem = result.error.message;
    busy = false;
  }

  $effect(() => {
    void request;
    const abort = new AbortController();
    volume = null;
    problem = '';
    requiresUpdate = false;
    busy = true;
    void load(machine, name, abort.signal);
    return () => abort.abort();
  });

  function refresh(): void {
    request += 1;
  }
</script>

<section class="volume" aria-label="Volume details">
  <nav aria-label="Volume location">
    <a href={resolve('/hosting/storage')}>Back to Storage</a>
    <a href={resolve('/hosting/machines/[machine]', { machine })}>View machine</a>
  </nav>
  <header>
    <h2>{name || 'Volume details'}</h2>
    <FormButton size="sm" icon="carbon:renew" onclick={refresh} {busy}>Refresh</FormButton>
  </header>

  {#if busy}
    <p role="status">Reading the volume…</p>
  {:else if requiresUpdate}
    <p>Update the Hub to read volume details and consumer identities. Machine totals are still available in Storage.</p>
  {:else if problem !== ''}
    <ErrorState message={problem} onRetry={refresh} />
  {:else if volume === null}
    <p>No matching volume on this machine.</p>
  {:else}
    {@const evidence = volumeEvidence(volume)}
    <dl class="facts">
      <div><dt>Use reported by Docker</dt><dd>{evidence.state}</dd></div>
      <div><dt>Reported size</dt><dd>{volume.size.trim() === '' || volume.size.trim().toUpperCase() === 'N/A' ? 'Not reported' : volume.size}</dd></div>
      <div><dt>Driver</dt><dd>{volume.driver || 'Not reported'}</dd></div>
      <div><dt>Reported references</dt><dd>{volume.containerCount ?? 'Unknown'}</dd></div>
    </dl>
    <section aria-label="Observed consumers">
      <h3>Observed consumers</h3>
      {#if volume.observedConsumers.length === 0 && evidence.unidentified.length === 0}
        <p>No consumer identified in this read.</p>
      {:else}
        <ul>
          {#each volume.observedConsumers as consumer (consumer.containerId)}
            <li><InventorySummaryLink {machine} container={consumer.containerId} name={consumer.name} /></li>
          {/each}
          {#each evidence.unidentified as consumer (consumer)}
            <li>{consumer} <span>· ID unavailable</span></li>
          {/each}
        </ul>
      {/if}
      {#if evidence.note !== ''}<p>{evidence.note}</p>{/if}
    </section>
    <p class="retention">Storage reports use during the read. An unused report does not establish that deletion is safe.</p>
  {/if}
</section>

<style>
  .volume { display: grid; max-inline-size: 54rem; gap: var(--space-5); }
  nav, header { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-3); }
  nav a { color: var(--accent); text-underline-offset: 0.15em; }
  header { justify-content: space-between; }
  h2 { overflow-wrap: anywhere; }
  h2, h3, p, dl, dd, ul { margin: 0; }
  h3, dt { font-weight: var(--weight-medium); }
  p, dd, span { color: var(--text-secondary); }
  .facts { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: var(--space-4); padding: var(--space-4); border: var(--border-thin) solid var(--border-subtle); border-radius: var(--radius-md); background: var(--surface-base); }
  dd { margin-block-start: var(--space-1); overflow-wrap: anywhere; }
  section[aria-label='Observed consumers'] { display: grid; gap: var(--space-3); }
  ul { display: grid; gap: var(--space-2); padding-inline-start: var(--space-4); overflow-wrap: anywhere; }
  .retention { border-block-start: var(--border-thin) solid var(--border-subtle); padding-block-start: var(--space-3); }
</style>
