<script lang="ts">
  import { resolve } from '$app/paths';
  import FormButton from '$lib/forms/FormButton.svelte';
  import AlpineJobs from './AlpineJobs.svelte';
  import type { AndroidHost } from './inventory.svelte';
  import { watchAndroidStatus } from './watch';
  import type { HostingStore } from '../store.svelte';

  const { store, phones, fleet = false }: { store: HostingStore; phones: readonly AndroidHost[]; fleet?: boolean } = $props();
  function watchHost(host: AndroidHost) {
    return () => watchAndroidStatus(() => {
      if (store.status !== 'loading' && !store.android?.reading) void host.refreshStatus();
    });
  }
</script>

{#each phones as host (host.machine.id)}
  {@const rows = host.filtered(store.search)}
  <tbody {@attach watchHost(host)}>
    <tr class="group">
      <th scope="rowgroup" colspan={fleet ? 6 : 4}>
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
      <tr class="workload">
        <th scope="row">{app.name}</th>
        {#if fleet}<td>{host.machine.name}</td>{/if}
        <td>{app.active ? host.status?.paused ? 'Paused' : app.id === 'alpine' ? 'Enabled' : 'Running' : 'Stopped'}</td>
        {#if fleet}
          <td class="reading" aria-label="CPU unavailable">—</td>
          <td class="reading" aria-label="Memory unavailable">—</td>
        {:else}
          <td>{app.id === 'alpine' ? 'Alpine pipelines' : 'Bundled'}</td>
        {/if}
        <td class="action"><FormButton disabled={store.status === 'loading' || host.busy || (!app.active && !host.canStart)}
          onclick={() => host.run(`${app.active ? 'stop' : 'start'}-${app.id}`)}>{app.active ? 'Stop' : 'Start'}</FormButton></td>
      </tr>
      {#if app.id === 'alpine' && app.active}
        <tr class="pipeline"><td colspan={fleet ? 6 : 4}>{#key host}<AlpineJobs {host} />{/key}</td></tr>
      {/if}
    {/each}
  </tbody>
{/each}

<style>
  th, td {
    padding: var(--space-2) var(--space-3);
    border-block-end: var(--border-thin) solid var(--border-subtle);
    text-align: start;
    font-weight: var(--weight-regular);
    overflow-wrap: anywhere;
  }
  .group th { background: var(--surface-sunken); color: var(--text-secondary); }
  .group a { color: var(--accent); text-underline-offset: 0.15em; }
  .action { text-align: end; }
  .reading { color: var(--text-secondary); }
  @container (max-width: 44rem) {
    .reading { display: none; }
  }
  @container (max-width: 40rem) {
    tbody, tr, th, td { display: block; }
    .workload { display: grid; grid-template-columns: minmax(0, 1fr) auto; align-items: center; }
    .workload > * { grid-column: 1; border: 0; padding-block: 0; }
    .workload .action { grid-column: 2; grid-row: 1 / span 3; }
  }

  @media (max-width: 767.98px) {
    .group th { padding-inline: 0; }
    .group a { display: inline-flex; align-items: center; min-block-size: var(--target-min-touch); }
    .workload { padding-block: var(--space-2); border-block-end: var(--border-thin) solid var(--border-subtle); }
    .workload th { font-weight: var(--weight-medium); }
    .workload td:not(.action) { color: var(--text-secondary); }
  }
</style>
