<script lang="ts">
  import { onMount } from 'svelte';
  import { changeExit, supportsExit, type ExitStatus } from '$lib/desktop/link/exit';
  import { joinLink, readLink } from '$lib/desktop/link/shell';
  import { useHub } from '$lib/hub/context';
  import { linkApi, requestExit, type LinkDevice } from '$lib/link/api';
  import FormButton from '$lib/forms/FormButton.svelte';
  import ExitBrowser from './exits/ExitBrowser.svelte';
  import { preferred, displayNode } from './exits/locations';

  const hub = useHub();
  const api = linkApi(hub);
  let available = $state(false);
  let status = $state<ExitStatus>({ action: 'stop', value: '' });
  let nodes = $state<readonly LinkDevice[]>([]);
  const storageKey = 'anima.vpn.last.' + (hub.address?.origin ?? '');
  let saved = $state('');
  let profiles = $state<Record<string, string>>({});

  function save(next: Record<string, string>): void {
    profiles = next;
    try { localStorage.setItem(storageKey + '.profiles', JSON.stringify(next)); } catch { /* Session only. */ }
  }

  let ordering = $state(false);
  let working = $state('');
  const quick = $derived(preferred(nodes, profiles.quick || saved));
  const active = $derived(status.action === 'connect');
  let pending = $state('');
  let deadline = 0;
  let error = $state('');
  let busy = $state(false);
  const title = $derived(busy ? (working ? 'Connecting' : 'Disconnecting') : active ? 'Connected' : pending ? 'Starting node' : 'Disconnected');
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
    if (busy || ordering || !node || (active && status.value === node.name)) return;
    working = node.name;
    busy = true;
    pending = '';
    error = '';
    try {
      const source = await caller();
      const secret = await requestExit(hub, key, source);
      if (disposed) return;
      if (active) status = await changeExit('stop');
      status = await changeExit('connect', secret, node.name);
      saved = node.fingerprint;
      if (saved) {
        try { localStorage.setItem(storageKey, saved); } catch { /* Session only. */ }
      }
    } catch {
      error = 'Could not connect. Check that both devices use the latest Link on this hub and approve system routing when prompted.';
    } finally {
      working = '';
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
    const added = pending && nodes.find((item) => item.name === pending);
    if (added) {
      await connect(added.key);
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
    try {
      saved = localStorage.getItem(storageKey) ?? '';
      const stored: unknown = JSON.parse(localStorage.getItem(storageKey + '.profiles') ?? '{}');
      if (stored && typeof stored === 'object' && Object.values(stored).every((value) => typeof value === 'string')) {
        profiles = stored as Record<string, string>;
      }
    } catch { /* Session only. */ }
    void refresh();
    const timer = setInterval(() => void refresh(), 5000);
    return () => { disposed = true; clearInterval(timer); };
  });
</script>

{#if available}
  <ExitBrowser {profiles} {save} {nodes} status={title} active={status.value} {connect} bind:ordering locked={busy || ordering || !!pending}
    enroll={async (name) => {
      const source = await caller();
      const all = await api.devices();
      if (!all.ok || !all.value.some((item) => item.key === source)) throw 'This computer must belong to this hub.';
      return enroll(name);
    }} created={(name) => { pending = name; deadline = Date.now() + 300000; error = ''; }}>
    {#snippet header()}
      <strong class:active role="status">{title}</strong>
      <span>{displayNode(working || status.value || pending || quick?.name || 'Choose a location to rent a node')}</span>
      {#if active}
        <FormButton fill {busy} pendingLabel={title} onclick={() => void disconnect()}>Disconnect</FormButton>
      {:else if pending}
        <span>Keep this view open to connect automatically.</span>
        <FormButton fill onclick={() => { pending = ''; }}>Cancel automatic connection</FormButton>
      {:else}
        <FormButton fill size="lg" tone="primary" {busy} pendingLabel="Connecting" aria-disabled={!quick || ordering} onclick={() => quick && void connect(quick.key)}>Quick Connect</FormButton>
      {/if}
      <small>System-wide · Normal routing resumes during switches or if the VPN drops.</small>
      {#if error}<span role="alert">{error}</span>{/if}
    {/snippet}
  </ExitBrowser>
{/if}

<style>
  strong { font-size: var(--text-lg); }
  .active { color: var(--status-up); }
  small, span { color: var(--text-secondary); font-size: var(--text-sm); overflow-wrap: anywhere; }
  [role='alert'] { color: var(--status-down); }
</style>
