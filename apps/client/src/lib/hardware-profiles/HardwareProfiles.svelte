<script lang="ts">
  import ErrorState from '$lib/states/ErrorState.svelte';
  import LoadingState from '$lib/states/LoadingState.svelte';
  import type { HardwareProfile } from './api';
  import { listed, type HardwareProfileStore } from './store.svelte';

  /**
   * AOS-051: the GPU hardware profiles of Anima OS below the Catalogue, read only. Each row gives the facts of one module
   * of os/profiles/; nothing here enables a profile on a device, which is a change of the system on that computer (AOS-010).
   */
  const { store }: { store: HardwareProfileStore } = $props();

  const labels = ['PCI vendor', 'Firmware', 'Graphics packages', 'Review'];

  function facts(profile: HardwareProfile) {
    return [
      { value: profile.pciVendor, mono: true },
      { value: listed(profile.firmware), mono: true },
      { value: listed(profile.graphicsPackages), mono: true, quiet: profile.graphicsPackages.length === 0 },
      { value: profile.reviewed ? 'Reviewed by Anima' : 'Not reviewed', quiet: !profile.reviewed },
    ];
  }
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
          <th scope="col">Profile</th>
          {#each labels as label (label)}<th scope="col">{label}</th>{/each}
        </tr>
      </thead>
      <tbody>
        {#each store.profiles as profile (profile.name)}
          <tr>
            <th scope="row"><b>{profile.vendor}</b> <span class="quiet mono">{profile.name}</span></th>
            {#each facts(profile) as fact, i (labels[i])}
              <td class:mono={fact.mono} class:quiet={fact.quiet}>{fact.value}</td>
            {/each}
          </tr>
        {/each}
      </tbody>
    </table>
    {#each store.profiles as profile (profile.name)}
      <article aria-labelledby={'gpu-' + profile.name}>
        <h3 id={'gpu-' + profile.name}>{profile.vendor} <span class="quiet mono">{profile.name}</span></h3>
        <dl>
          {#each facts(profile) as fact, i (labels[i])}
            <dt>{labels[i]}</dt>
            <dd class:mono={fact.mono} class:quiet={fact.quiet}>{fact.value}</dd>
          {/each}
        </dl>
      </article>
    {/each}
  {/if}
</section>

<style>
  .profiles {
    container: hardware-profiles / inline-size;
    overflow-wrap: anywhere;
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

  article { display: none; }

  @container hardware-profiles (max-width: 46rem) {
    table { display: none; }
    article {
      display: block;
      border-block-start: var(--border-thin) solid var(--border-subtle);
      padding-block: var(--space-3);
      color: var(--text);
      font-size: var(--text-sm);
    }
    h3 {
      margin: 0 0 var(--space-3);
      font-size: var(--text-md);
      font-weight: var(--weight-medium);
    }
    dl {
      display: grid;
      grid-template-columns: minmax(0, 2fr) minmax(0, 3fr);
      gap: var(--space-2);
      margin: 0;
    }
    dt { color: var(--text-secondary); }
    dd { margin: 0; }
  }

  @container hardware-profiles (max-width: 20rem) {
    dl { grid-template-columns: 1fr; gap: var(--space-1); }
    dd + dt { margin-block-start: var(--space-2); }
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
