<script lang="ts">
  import type { ContainerRow } from '$lib/containers/rows';
  import FormButton from '$lib/forms/FormButton.svelte';
  import ContainerConnections from './networking/ContainerConnections.svelte';
  import type { HostingStore } from './store.svelte';

  const { store, machineId, machineName, container, showConnections, brief = false, onaction }: {
    store: HostingStore;
    machineId: string;
    container: ContainerRow;
    machineName: string;
    showConnections: boolean;
    /** Only the log and the actions; the name of the row opens the rest. */
    brief?: boolean;
    onaction: (opener: HTMLElement) => void;
  } = $props();

  const pressed = (shown: 'log' | 'detail') => store.pane?.machineId === machineId
    && store.pane.containerId === container.id && store.pane.store.selected === container.id
    && store.pane.store.shown === shown;

  let connectionsFrom = $state.raw<HTMLElement | null>(null);
</script>

{#if !brief}<FormButton size="sm" tone="ghost" aria-pressed={pressed('detail')} aria-label="Details of {container.name}" onclick={() => void store.openDetail(machineId, container.id, container.name)}>Details</FormButton>{/if}
<FormButton size="sm" tone="ghost" aria-pressed={pressed('log')} aria-label="Log of {container.name}" onclick={() => void store.openLog(machineId, container.id, container.name)}>Log</FormButton>
{#if showConnections && !brief}
  <FormButton size="sm" tone="ghost" icon="carbon:network-3" label="Ports and networks for {container.name}"
    onclick={(event) => { connectionsFrom = event.currentTarget; }} />
{/if}
{#if container.actionsAvailable && /^[a-f0-9]{64}$/.test(container.id)}
  <FormButton size="sm" tone="ghost" icon="carbon:overflow-menu-vertical" label="Actions for {container.name}"
    data-container-action="{machineId}:{container.id}"
    onclick={(event) => { onaction(event.currentTarget); }}
  />
{/if}

{#if connectionsFrom !== null}
  <ContainerConnections {container} {machineName} read={() => store.networks(machineId)}
    opener={connectionsFrom} onClose={() => { connectionsFrom = null; }} />
{/if}
