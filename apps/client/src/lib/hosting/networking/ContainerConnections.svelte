<script lang="ts">
  import type { ContainerNetwork } from '$lib/containers/api';
  import type { ContainerRow } from '$lib/containers/rows';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import type { HubResult } from '$lib/hub/hub';

  const { container, machineName, read, opener, onClose }: {
    container: ContainerRow;
    machineName: string;
    read: () => Promise<HubResult<readonly ContainerNetwork[]>>;
    opener: HTMLElement;
    onClose: () => void;
  } = $props();

  let status = $state<'reading' | 'ready' | 'failed'>('reading');
  let problem = $state('');
  let networks = $state.raw<readonly ContainerNetwork[]>([]);
  const memberships = $derived(networks.filter((network) => network.containers.includes(container.name)));

  async function load(): Promise<void> {
    status = 'reading';
    const result = await read();
    if (result.ok) {
      networks = result.value;
      status = 'ready';
    } else {
      networks = [];
      problem = result.error.message;
      status = 'failed';
    }
  }

  $effect(() => { void load(); });
</script>

<Modal open solid title="Ports and networks" {onClose} returnTo={() => opener}>
  <div class="heading">
    <b>{container.name} on {machineName}</b>
    <span class="muted identity">Container ID <code>{container.id}</code></span>
  </div>
  <section aria-label="Image" class="facts">
    <h3>Image</h3>
    <code>{container.image}</code>
    {#if container.update === null}<span class="muted">Availability not checked</span>
    {:else if container.update.state === 'NOT_KNOWN'}<span>Availability unknown{#if container.update.words !== 'Not known'} <span class="muted">· {container.update.words}</span>{/if}</span>
    {:else}<span>{container.update.words}</span>{/if}
  </section>
  <section aria-label="Reported ports" class="facts">
    <h3>Published and exposed ports</h3>
    {#if container.reportedPorts.length > 0}
      <ul>{#each container.reportedPorts as port, position (position)}<li><code>{port}</code></li>{/each}</ul>
    {:else}<span class="muted">Docker reported no ports.</span>{/if}
  </section>
  <section aria-label="Networks" class="facts">
    <h3>Networks</h3>
    {#if status === 'reading'}<span role="status" class="muted">Reading networks on {machineName}…</span>
    {:else if status === 'failed'}<span role="alert">{problem}</span><FormButton size="sm" onclick={() => void load()}>Read again</FormButton>
    {:else}
      {#if memberships.length > 0}<p class="muted">Docker reports this container name on these networks.</p>{/if}
      <ul>
        {#each memberships as network (network.id)}
          <li class="network"><b>{network.name}</b><span class="muted">{network.driver} · {network.scope}{network.internal ? ' · Internal' : ''}</span></li>
        {:else}<li class="muted">Docker reported this name on no network.</li>{/each}
      </ul>
    {/if}
  </section>
  {#snippet footer()}<FormButton onclick={onClose}>Close</FormButton>{/snippet}
</Modal>

<style>
  .heading,
  .facts { display: grid; gap: var(--space-2); min-inline-size: 0; }
  .muted { color: var(--text-secondary); }
  .identity { display: grid; font-size: var(--text-sm); }
  h3, p, ul { margin: 0; }
  h3 { font-size: var(--text-sm); font-weight: var(--weight-medium); }
  ul { display: grid; gap: var(--space-2); padding: 0; list-style: none; }
  .facts { padding-block: var(--space-3); border-block-start: var(--border-thin) solid var(--border-subtle); font-size: var(--text-sm); }
  .network { display: flex; flex-wrap: wrap; justify-content: space-between; gap: var(--space-2); }
  code, .network { overflow-wrap: anywhere; }
</style>
