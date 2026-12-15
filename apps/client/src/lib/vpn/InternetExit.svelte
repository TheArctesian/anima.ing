<script lang="ts">
  import { onMount } from 'svelte';
  import { changeExit, supportsExit, type ExitStatus } from '$lib/desktop/link/exit';
  import { joinLink, readLink } from '$lib/desktop/link/shell';
  import { useHub } from '$lib/hub/context';
  import { linkApi, requestExit, type LinkDevice } from '$lib/link/api';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import CloudExit from './CloudExit.svelte';

  const hub = useHub();
  const api = linkApi(hub);
  let available = $state(false);
  let status = $state<ExitStatus>({ action: 'stop', value: '' });
  let nodes = $state<readonly LinkDevice[]>([]);
  let target = $state('');
  let pending = $state('');
  let deadline = 0;
  let error = $state('');
  let busy = $state(false);
  let refreshing = false;
  let disposed = false;

  async function enroll(name: string): Promise<string> {
    const result = await api.invite(name);
    if (!result.ok) throw 'Only the hub operator can add a node.';
    return result.value.invite;
  }

  async function caller(): Promise<string> {
    let local = await readLink();
    if (local.ok && !local.value.joined) {
      const result = await joinLink(await enroll('VPN desktop'));
      if (!result.ok) throw new Error('Cannot join');
      for (let attempt = 0; attempt < 20; attempt++) {
        local = await readLink();
        if (!local.ok || local.value.publicKey) break;
        await new Promise((resolve) => setTimeout(resolve, 500));
      }
    }
    if (!local.ok || !local.value.publicKey) throw new Error('Link unavailable');
    return local.value.publicKey;
  }

  async function connect(key: string): Promise<void> {
    const node = nodes.find((item) => item.key === key);
    if (busy || !node) return;
    busy = true;
    pending = '';
    error = '';
    try {
      const source = await caller();
      const secret = await requestExit(hub, key, source);
      if (!disposed) status = await changeExit('connect', secret, node.name);
    } catch {
      error = 'Could not connect. Check that both devices use the latest Link on this hub and approve system routing when prompted.';
    } finally {
      busy = false;
    }
  }

  async function disconnect(): Promise<void> {
    busy = true;
    error = '';
    try {
      status = await changeExit('stop');
    } catch {
      error = 'Check your network settings. Could not confirm that routing stopped.';
    } finally {
      busy = false;
    }
  }

  async function refreshNodes(): Promise<void> {
    const [local, all] = await Promise.all([readLink(), api.devices()]);
    if (busy || disposed) return;
    if (!local.ok || !all.ok) throw new Error('Unavailable');
    nodes = all.value.filter((item) => item.key !== local.value.publicKey && item.lastPresent && Date.parse(item.lastPresent) > Date.now() - 45000);
    if (!nodes.some((item) => item.key === target)) target = nodes[0]?.key ?? '';
    const added = pending && nodes.find((item) => item.name === pending);
    if (added) {
      target = added.key;
      await connect(target);
    } else if (pending && Date.now() > deadline) {
      pending = '';
      error = 'Node has not joined yet. Check the order in Vultr. Charges continue until deleted.';
    }
  }

  async function refresh(): Promise<void> {
    if (busy || refreshing) return;
    refreshing = true;
    try {
      const current = await changeExit('status');
      if (busy || disposed) return;
      if (status.action === 'connect' && current.action === 'stop') error = 'Connection lost. Normal system routing has resumed.';
      status = current;
      if (current.action === 'connect') return;
      await refreshNodes();
    } catch {
      nodes = [];
      error = 'Could not load running nodes. Check this hub’s Link connection.';
    } finally {
      refreshing = false;
    }
  }

  onMount(() => {
    if (!supportsExit()) return;
    available = true;
    void refresh();
    const timer = setInterval(() => void refresh(), 5000);
    return () => { disposed = true; clearInterval(timer); };
  });
</script>

{#if available}
  <details>
    <summary>System VPN · {status.action === 'connect' ? status.value : pending ? 'Starting node' : 'Off'}</summary>
    <div class="body">
      {#if status.action === 'connect'}
        <p>This computer routes internet traffic through {status.value}.</p>
        <div><FormButton tabindex={0} {busy} pendingLabel="Disconnecting" onclick={() => void disconnect()}>Disconnect</FormButton></div>
      {:else}
        <p>Route this computer’s internet traffic through a Link node. Allow system changes when prompted. If the connection drops, normal routing resumes.</p>
        {#if pending}
          <p role="status">Waiting for {pending} to join. Keep this panel open to connect automatically.</p>
          <div><FormButton tabindex={0} onclick={() => { pending = ''; }}>Cancel automatic connection</FormButton></div>
        {:else if nodes.length}
          <Select aria-label="Running node" bind:value={target} disabled={busy}>
            {#each nodes as item (item.key)}<option value={item.key}>{item.name} · {item.address}</option>{/each}
          </Select>
          <div><FormButton tabindex={0} tone="primary" {busy} pendingLabel="Connecting" aria-disabled={!target} onclick={() => void connect(target)}>Connect</FormButton></div>
        {:else}
          <p>No other Link nodes online.</p>
        {/if}
      {/if}
      {#if error}<p role="alert">{error}</p>{/if}
      <CloudExit canRent={!busy && !pending && status.action === 'stop'} enroll={async (name) => {
        const source = await caller();
        const all = await api.devices();
        if (!all.ok || !all.value.some((item) => item.key === source)) throw 'This computer must belong to this hub.';
        return enroll(name);
      }} created={(name) => { pending = name; deadline = Date.now() + 300000; error = ''; }} />
    </div>
  </details>
{/if}

<style>
  details { margin-block-start: var(--space-4); border-block-start: var(--border-thin) solid var(--border-subtle); }
  summary { padding-block: var(--space-3); cursor: pointer; font-weight: var(--weight-medium); }
  .body { display: grid; gap: var(--space-3); grid-template-columns: minmax(0, 1fr); }
  p { margin: 0; color: var(--text-secondary); font-size: var(--text-sm); }
  [role='alert'] { color: var(--status-down); }
</style>
