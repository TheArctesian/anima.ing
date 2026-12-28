<script lang="ts">
  import type { ContainerNetwork } from '$lib/containers/api';
  import type { ContainerRow } from '$lib/containers/rows';
  import Icon from '$lib/icons/Icon.svelte';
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
  let problem = $state<string | null>(null);
  let heading: HTMLHeadingElement;
  let networks = $state.raw<readonly ContainerNetwork[]>([]);
  const memberships = $derived(networks.filter((network) => network.containers.includes(container.name)));

  async function load(trigger?: HTMLButtonElement): Promise<void> {
    status = 'reading';
    const result = await read();
    if (result.ok) {
      networks = result.value;
      status = 'ready';
      problem = null;
      if (trigger?.matches(':focus')) heading.focus();
    } else {
      networks = [];
      problem = result.error.message;
      status = 'failed';
    }
  }

  $effect(() => { void load(); });
</script>

<Modal open reflow solid centered icon="carbon:network-3" title="Ports and networks" {onClose} returnTo={() => opener}>
  <div class="heading">
    <b>{container.name} on {machineName}</b>
    <span class="state {container.tone}">{container.state}</span>
  </div>
  <section aria-label="Image" class="facts">
    <h3><Icon name="carbon:document" />Image</h3>
    <code>{container.image}</code>
    {#if container.update === null}<span class="muted">Availability not checked</span>
    {:else if container.update.state === 'NOT_KNOWN'}<span>Availability unknown{#if container.update.words !== 'Not known'} <span class="muted">· {container.update.words}</span>{/if}</span>
    {:else}<span>{container.update.words}</span>{/if}
  </section>
  <section aria-label="Reported ports" class="facts">
    <h3><Icon name="carbon:link" />Published and exposed ports</h3>
    {#if container.reportedPorts.length > 0}
      <ul class="ports">
        {#each container.reportedPorts as port, position (position)}
          {@const arrow = port.indexOf('->')}
          <li>
            {#if arrow < 0}
              <code>{port}</code>
            {:else}
              {@const source = port.lastIndexOf(':', arrow) + 1}
              <code>{port.slice(0, source)}<wbr /><span>{port.slice(source, arrow)}</span><wbr /><span>{port.slice(arrow)}</span></code>
            {/if}
          </li>
        {/each}
      </ul>
    {:else}<span class="muted">Docker reported no ports.</span>{/if}
  </section>
  <section aria-label="Networks" class="facts networks">
    <h3 bind:this={heading} tabindex="-1"><Icon name="carbon:network-enterprise" />Networks</h3>
    {#if status === 'reading'}<span role="status" class="muted">Reading networks on {machineName}…</span>
    {:else if status === 'failed'}<span role="alert">{problem}</span>
    {:else}
      {#if memberships.length > 0}<p class="muted">Docker reports this container name on these networks.</p>{/if}
      <ul>
        {#each memberships as network (network.id)}
          <li class="network"><b>{network.name}</b><span class="muted">{network.driver} · {network.scope}{network.internal ? ' · Internal' : ''}</span></li>
        {:else}<li class="muted">Docker reported this name on no network.</li>{/each}
      </ul>
    {/if}
    {#if problem !== null}
      <FormButton reflow size="sm" busy={status === 'reading'} onclick={(event) => void load(event.currentTarget)}>Read again</FormButton>
    {/if}
  </section>
  <div class="identity"><span class="muted">Container ID</span> <code>{container.id}</code></div>
  {#snippet footer()}<FormButton reflow onclick={onClose}>Close</FormButton>{/snippet}
</Modal>

<style>
  .heading, .network, .ports, h3, .state {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
  .heading, .network { justify-content: space-between; overflow-wrap: anywhere; }
  .heading { padding-block-end: var(--space-3); }
  .state { font-size: var(--text-sm); }
  .state::before {
    content: '';
    inline-size: var(--space-2);
    block-size: var(--space-2);
    border-radius: var(--radius-pill);
    background: var(--status-unknown);
  }
  .up::before { background: var(--status-up); }
  .down::before { background: var(--status-down); }
  .warning::before { background: var(--status-warning); }
  .muted { color: var(--text-secondary); }
  .identity, .facts {
    overflow-wrap: anywhere;
    display: grid;
    gap: var(--space-2);
    padding-block: var(--space-3);
    border-block-start: var(--border-thin) solid var(--border-subtle);
    font-size: var(--text-sm);
  }
  .identity { padding-block-end: 0; gap: var(--space-1); }
  .identity code { font-size: var(--text-xs); user-select: all; }
  h3, p, ul { margin: 0; }
  h3 { font-size: var(--text-md); font-weight: var(--weight-medium); }
  h3:focus-visible { outline: var(--border-focus) solid var(--focus-ring); }
  h3 :global(.icon) { color: var(--accent); }
  ul { padding: 0; list-style: none; }
  .ports li, .network {
    padding: var(--space-2) var(--space-3);
    background: var(--surface-sunken);
    border-radius: var(--radius-md);
    min-inline-size: 0;
  }
  .ports code span { display: inline-block; max-inline-size: 100%; }
  .network + .network { margin-block-start: var(--space-1); }
  code { font-family: var(--font-mono); overflow-wrap: anywhere; }

  @media (pointer: coarse) {
    section.networks > :global(button) {
      min-block-size: max(var(--control-md), var(--target-min-touch));
    }
  }
</style>
