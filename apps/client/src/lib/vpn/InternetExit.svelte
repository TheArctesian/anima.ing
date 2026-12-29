<script lang="ts">
  import { onMount } from 'svelte';
  import { changeExit, supportsExit, type ExitStatus } from '$lib/desktop/link/exit';
  import { joinLink, readLink } from '$lib/desktop/link/shell';
  import { useHub } from '$lib/hub/context';
  import { linkApi, requestExit, type LinkDevice } from '$lib/link/api';
  import Icon from '$lib/icons/Icon.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import { invalidate, pendingAttempt, showPanel, fastest, online, read, remember, write } from './runtime/preferences';
  import Traffic from './exits/Traffic.svelte';
  import { interrupted, retry, settings } from './exits/reconnect';
  import ExitBrowser from './exits/ExitBrowser.svelte';
  import { preferred, displayNode } from './exits/locations';

  let { onback }: { onback?: () => void } = $props();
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
  const origin = hub.address?.origin ?? '';
  const quick = $derived(profiles.quick === 'fastest' ? fastest(origin, nodes) : preferred(nodes, profiles.quick || saved));
  let pause = $state('');
  const active = $derived(status.action === 'connect');
  const paused = $derived(interrupted(status));
  const held = $derived(active || paused);
  const options = $derived(status.options ?? settings(profiles));
  let pending = $state('');
  let deadline = 0;
  let error = $state('');
  let statusFailed = $state(false);
  const unavailable = 'Could not read the node list from the hub. Check Devices on the link in Settings.';
  let discoveryError = $state('');
  let checkedNodes = $state(false);
  let busy = $state(false);
  const title = $derived.by(() => {
    if (busy) return working ? 'Connecting' : 'Disconnecting';
    if (paused) return status.action === 'blocked' ? 'Traffic blocked' : 'Connection lost';
    if (active) return 'Connected';
    if (pause) return 'Paused';
    return pending ? 'Starting cloud server' : 'Disconnected';
  });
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

  async function connect(key: string, byOperator = true): Promise<void> {
    const node = nodes.find((item) => item.key === key);
    if (busy || ordering || !node || (active && status.options?.target === key)) return;
    const cancelled = pendingAttempt();
    working = node.name;
    busy = true;
    pending = '';
    write(origin, '.pending', '');
    error = '';
    try {
      const source = await caller();
      const secret = await requestExit(hub, key, source);
      if (disposed || cancelled()) return;
      status = await changeExit('connect', secret, {
        session: '', ...options, node: node.name, target: key, caller: source, hub: hub.address.origin, ...(byOperator ? { startedBy: 'operator' as const } : {}),
      });
      remember(origin, status);
      write(origin, '.pause', '');
      saved = node.fingerprint;
      if (saved) {
        try { localStorage.setItem(storageKey, saved); } catch { /* Session only. */ }
      }
    } catch {
      error = 'Could not connect. Check the node, routing settings and system authorization.';
    } finally {
      working = '';
      busy = false;
    }
  }

  async function resume(): Promise<void> {
    if (!status.options || busy) return;
    busy = true;
    error = '';
    working = status.value;
    try {
      await retry(hub, status.options, () => disposed);
      status = await changeExit('status');
    } catch {
      error = 'The node could not reconnect. Check its Link connection.';
    } finally {
      busy = false;
      working = '';
    }
  }

  async function disconnect(): Promise<void> {
    invalidate();
    busy = true;
    error = '';
    try {
      status = await changeExit('stop');
      write(origin, '.pause', '');
      write(origin, '.pending', '');
    } catch {
      error = 'Check your network settings. Could not confirm that routing stopped.';
    } finally {
      busy = false;
    }
  }

  async function refreshNodes(): Promise<void> {
    const [local, all] = await Promise.all([readLink(), api.devices()]);
    if (busy || disposed) return;
    checkedNodes = true;
    if (!local.ok || !all.ok) {
      nodes = [];
      if (!local.ok) discoveryError = local.message;
      else if (!all.ok && all.error.code === 'UNAUTHENTICATED') discoveryError = 'Sign in to this hub again to load running nodes.';
      else discoveryError = unavailable;
      return;
    }
    nodes = online(all.value, local.value.publicKey ?? '');
    discoveryError = all.value.length && all.value.every((node) => node.lastPresent === undefined)
      ? 'This hub cannot report which nodes are online. Check for a hub update.'
      : '';
    const added = pending && nodes.find((item) => item.name === pending);
    if (added) {
      await connect(added.key, false);
    } else if (pending && Date.now() > deadline) {
      pending = '';
      error = 'Node has not joined yet. Check the order with your provider. Charges continue until deleted.';
    }
  }

  let loadingNodes = $state(false);
  let nextNodes = 0;
  async function discover(): Promise<void> {
    if (busy || disposed || loadingNodes) return;
    nextNodes = Date.now() + 5000;
    loadingNodes = true;
    try {
      await refreshNodes();
    } catch {
      if (busy || disposed) return;
      checkedNodes = true;
      nodes = [];
      discoveryError = unavailable;
    } finally {
      loadingNodes = false;
    }
  }

  async function refresh(): Promise<void> {
    if (busy || refreshing) return;
    refreshing = true;
    try {
      const current = await changeExit('status');
      if (busy || disposed) return;
      statusFailed = false;
      if (status.action === 'connect' && current.action === 'stop') error = 'Connection lost. Normal system routing has resumed.';
      status = current;
      const until = Number(read(origin, '.pause'));
      pause = until ? new Date(until).toLocaleTimeString() : '';
      if (active || !read(origin, '.pending')) pending = '';

      if (Date.now() >= nextNodes) void discover();
    } catch {
      statusFailed = true;
    } finally {
      refreshing = false;
    }
  }

  onMount(() => {
    if (!supportsExit()) return;
    available = true;
    const hidePanel = showPanel(origin);
    try {
      saved = localStorage.getItem(storageKey) ?? '';
      deadline = Number(read(origin, '.deadline'));
      if (deadline > Date.now()) pending = read(origin, '.pending');
      const stored: unknown = JSON.parse(localStorage.getItem(storageKey + '.profiles') ?? '{}');
      if (stored && typeof stored === 'object' && Object.values(stored).every((value) => typeof value === 'string')) {
        profiles = stored as Record<string, string>;
      }
    } catch { /* Session only. */ }
    void refresh();
    const timer = setInterval(() => void refresh(), 1000);
    return () => { disposed = true; hidePanel(); clearInterval(timer); };
  });
</script>

{#if available}
  <ExitBrowser {onback} nodesReady={checkedNodes && !discoveryError} {profiles} {save} {nodes} active={active ? status.options?.target ?? '' : ''} activeName={active ? status.value : ''} {held} {connect} bind:ordering locked={busy || ordering || !!pending}
    enroll={async (name) => {
      const source = await caller();
      const all = await api.devices();
      if (!all.ok || !all.value.some((item) => item.key === source)) throw 'This computer must belong to this hub.';
      return enroll(name);
    }} created={(name) => { pending = name; deadline = Date.now() + 300000; error = '';
      write(origin, '.pending', name);
      write(origin, '.deadline', String(deadline)); }}>
    {#snippet header()}
      <div class="destination">
        <strong class:active role="status">{title}</strong>
        <b>{displayNode(working || status.value || pending || quick?.name || 'Choose a location')}</b>
      </div>
      <div class="exit-actions">
        {#if paused}
          <small>{status.action === 'blocked' ? 'The kill switch is holding the VPN routes.' : 'The VPN routes are unavailable. Normal traffic may pass.'} {options.autoReconnect && status.options ? 'Retrying this node.' : ''}</small>
          {#if status.options}
            <FormButton fill aria-disabled={busy} onclick={() => void resume()}>Retry now</FormButton>
          {:else}
            <FormButton fill aria-disabled={!quick || busy} onclick={() => quick && void connect(quick.key)}>Reconnect</FormButton>
          {/if}
        {/if}
        {#if held}
          <FormButton fill icon="carbon:power" size="lg" {busy} pendingLabel={title} onclick={() => void disconnect()}>Disconnect</FormButton>
        {:else if pending}
          <span>Anima will connect in the background.</span>
          <FormButton fill onclick={() => { pending = ''; write(origin, '.pending', ''); }}>Cancel automatic connection</FormButton>
        {:else}
          {#if pause}
            <small>Paused until {pause}. Traffic uses your regular connection.</small>
            <FormButton onclick={() => { pause = ''; write(origin, '.pause', ''); }}>Cancel resume</FormButton>
          {/if}
          <FormButton fill icon="carbon:power" size="lg" tone="primary" {busy} pendingLabel="Connecting" aria-disabled={!quick || ordering} onclick={() => quick && void connect(quick.key)}>Quick Connect</FormButton>
        {/if}
      </div>
      <div class="policies">
        <small><Icon name="carbon:security" size="sm" />Kill switch {options.killSwitch ? 'on' : 'off'}</small>
        <small><Icon name="carbon:renew" size="sm" />Auto-reconnect {options.autoReconnect ? 'on' : 'off'}</small>
        {#if options.bypass.length}<small>{options.bypass.length} bypass rules</small>{/if}
      </div>
      {#if statusFailed}<span role="alert">Could not confirm VPN status. Check your system routes.</span>{/if}
      {#if error}<span role="alert">{error}</span>{/if}
      {#if discoveryError}
        <span role="alert">{discoveryError}</span>
        <FormButton size="sm" busy={loadingNodes} pendingLabel="Reading nodes" aria-disabled={busy} onclick={discover}>Retry nodes</FormButton>
      {:else if !checkedNodes && !statusFailed && !error}
        <span role="status">Reading nodes…</span>
      {/if}
    {/snippet}
    {#snippet traffic()}
      {#if active && status.traffic}
        {#key status.options?.session}
          <Traffic sample={status.traffic} lookup={options.publicIp} />
        {/key}
      {/if}
    {/snippet}
  </ExitBrowser>
{/if}

<style>
  .destination { display: grid; justify-items: center; gap: var(--space-1); text-align: center; overflow-wrap: anywhere; min-inline-size: 0; }
  .destination b { font-size: var(--text-2xl); line-height: var(--leading-tight); font-weight: var(--weight-medium); }
  strong { display: flex; align-items: center; gap: var(--space-2); font-size: var(--text-sm); font-weight: var(--weight-regular); color: var(--text-secondary); }
  strong::before { content: ''; background: currentColor; inline-size: 0.5rem; block-size: 0.5rem; border-radius: 50%; }
  .policies { grid-column: 1 / -1; display: flex; align-items: center; justify-content: center; flex-wrap: wrap; gap: var(--space-1) var(--space-4); }
  .policies small { display: inline-flex; align-items: center; gap: var(--space-1); font-size: var(--text-xs); }
  @container vpn (width >= 52rem) {
    :global(.exit-content.single) .destination { justify-items: start; text-align: start; }
    :global(.exit-content.single) .policies { grid-area: 1 / 3; }
  }
  .active { color: var(--status-up); }
  small, span { color: var(--text-secondary); font-size: var(--text-sm); overflow-wrap: anywhere; }
  [role='alert'] { grid-column: 1 / -1; color: var(--status-down); }
</style>
