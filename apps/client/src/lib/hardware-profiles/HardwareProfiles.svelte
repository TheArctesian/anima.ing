<script lang="ts">
  import ErrorState from '$lib/states/ErrorState.svelte';
  import LoadingState from '$lib/states/LoadingState.svelte';
  import { listed, type HardwareProfileStore } from './store.svelte';

  /**
   * AOS-051: the GPU hardware profiles of Anima OS below the Catalogue, read only. Each row gives the facts of one module
   * of os/profiles/; nothing here enables a profile on a device, which is a change of the system on that computer (AOS-010).
   */
  const { store }: { store: HardwareProfileStore } = $props();
</script>

<section class="profiles" aria-labelledby="hardware-profiles">
  <h2 id="hardware-profiles">Hardware profiles</h2>
  {#if store.status === 'failed'}
    <ErrorState message={store.problem} onRetry={() => void store.load()} />
  {:else if store.status !== 'ready'}
    <LoadingState label="Loading the hardware profiles" />
  {:else}
    <p class="note">{store.notice}</p>
    <table>
      <caption>The GPU hardware profiles of Anima OS</caption>
      <thead>
        <tr>
          <th scope="col">Profile</th><th scope="col">PCI vendor</th><th scope="col">Firmware</th>
          <th scope="col">Graphics packages</th><th scope="col">Review</th>
        </tr>
      </thead>
      <tbody>
        {#each store.profiles as profile (profile.name)}
          <tr>
            <th scope="row"><b>{profile.vendor}</b> <span class="quiet mono">{profile.name}</span></th>
            <td class="mono">{profile.pciVendor}</td>
            <td class="mono">{listed(profile.firmware)}</td>
            <td class="mono" class:quiet={profile.graphicsPackages.length === 0}>{listed(profile.graphicsPackages)}</td>
            <td class:quiet={!profile.reviewed}>{profile.reviewed ? 'Reviewed by Anima' : 'Not reviewed'}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  {/if}
</section>

<style>
  .profiles {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin-block-start: var(--space-6);
    min-inline-size: 0;
  }

  h2 {
    margin: 0;
    color: var(--text);
    font-size: var(--text-md);
    font-weight: var(--weight-medium);
  }

  .note {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  table {
    inline-size: 100%;
    border-collapse: separate;
    border-spacing: 0;
    color: var(--text);
    font-size: var(--text-sm);
  }

  @container (max-width: 40rem) {
    table { table-layout: fixed; overflow-wrap: anywhere; }
    table :is(th, td) { padding-inline: var(--space-1); }
  }

  caption {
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

  b {
    font-weight: var(--weight-medium);
  }

  .mono {
    font-family: var(--font-mono);
  }

  .quiet {
    color: var(--text-secondary);
  }
</style>
