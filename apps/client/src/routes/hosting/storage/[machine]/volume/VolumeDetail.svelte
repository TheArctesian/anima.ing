<script lang="ts">
  import { resolve } from '$app/paths';
  import { usePage } from '$lib/page/workspace/context';
  const page = usePage();
  import InventorySummaryLink from '$lib/containers/summary/InventorySummaryLink.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import { volumeDetailApi, volumeEvidence, type ObservedVolume } from '$lib/hosting/storage/api';
  import { useHub } from '$lib/hub/context';
  import { needsNewerHub } from '$lib/hub/hub';
  import ErrorState from '$lib/states/ErrorState.svelte';

  const detail = volumeDetailApi(useHub());
  const machine = $derived(page.params.machine ?? '');
  const name = $derived(page.url.searchParams.get('volume') ?? '');
  let header: HTMLElement;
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

  function retry(event?: MouseEvent): void {
    if (event?.detail === 0) header.querySelector('button')?.focus();
    refresh();
  }

  function refresh(): void {
    request += 1;
  }
</script>

<section class="volume" aria-label="Volume details">
  <nav aria-label="Volume location">
    <a href={resolve('/hosting/storage')}>Back to Storage</a>
    <a href={resolve('/hosting/machines/[machine]', { machine })}>View machine</a>
  </nav>
  <header bind:this={header}>
    <h2>{name || 'Volume details'}</h2>
    <FormButton size="sm" icon="carbon:renew" onclick={refresh} {busy}>Refresh</FormButton>
  </header>

  {#if busy}
    <p role="status">Reading the volume…</p>
  {:else if requiresUpdate}
    <p>Update the Hub to read volume details and consumer identities. Machine totals are still available in Storage.</p>
  {:else if problem !== ''}
    <ErrorState message={problem} onRetry={retry} />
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
    <p class="identifier">Machine ID <code>{machine}</code></p>
    <aside class="retention" aria-label="Retention">
      <h3>Retention</h3>
      <p>Machine cleanup keeps this volume. An unused report does not establish that deletion is safe.</p>
      <p>Consumer names describe current use. This report does not identify the owner.</p>
    </aside>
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
  {/if}
</section>

<style>
  .volume { overflow-wrap: anywhere; display: grid; grid-template-columns: minmax(0, 1fr); container-type: inline-size; gap: var(--space-5); }
  nav, header { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-3); }
  nav a { color: var(--accent); text-underline-offset: 0.15em; }
  header { justify-content: space-between; }
  h2 { overflow-wrap: anywhere; font-size: var(--text-xl); }
  h3 { font-size: var(--text-lg); }
  h2, h3, p, dl, dd, ul { margin: 0; }
  h3, dt { font-weight: var(--weight-medium); }
  p, dt, span { color: var(--text-secondary); font-size: var(--text-sm); }
  .facts { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: var(--space-4); padding: var(--space-5); background: var(--surface-raised); border-radius: var(--radius-lg); }
  dd { font-size: var(--text-md); font-weight: var(--weight-medium); margin-block-start: var(--space-1); overflow-wrap: anywhere; }
  section[aria-label='Observed consumers'] { display: grid; gap: var(--space-3); }
  ul { padding: 0; list-style: none; overflow-wrap: anywhere; }
  li { border-block-start: var(--border-thin) solid var(--border-subtle); padding-block: var(--space-3); }
  .identifier { overflow-wrap: anywhere; }
  .retention {
    display: grid;
    gap: var(--space-1);
    border-inline-start: var(--border-focus) solid var(--accent);
    padding-inline-start: var(--space-4);
  }

  @media (pointer: coarse), (max-width: 767.98px) {
    nav { row-gap: var(--space-1); }
    nav a, li :global(a) {
      display: inline-flex;
      align-items: center;
      min-block-size: var(--target-min-touch);
      min-inline-size: min(100%, var(--target-min-touch));
      max-inline-size: 100%;
    }
    li { padding-block: var(--space-1); }
    header :global(button) { min-block-size: var(--target-min-touch); }
  }

  @container (max-width: 44rem) {
    .facts { grid-template-columns: repeat(2, minmax(0, 1fr)); padding: var(--space-4); }
  }
  @container (width < 21rem) {
    .facts { grid-template-columns: minmax(0, 1fr); gap: var(--space-3); padding: var(--space-3); }
  }
</style>
