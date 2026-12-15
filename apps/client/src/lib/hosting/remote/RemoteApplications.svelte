<script lang="ts">
  import { onMount } from 'svelte';
  import { watchAndroidStatus } from './watch';
  import { runningApps, canStart } from './running';
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { LinkDevice } from '$lib/link/api';
  import type { remoteApps } from './api';

  type Api = Pick<ReturnType<typeof remoteApps>, 'devices' | 'command'>;
  let { api, catalogue = false }: { api: Api; catalogue?: boolean } = $props();
  let devices = $state<readonly LinkDevice[]>([]);
  let key = $state('');
  let status = $state<Awaited<ReturnType<Api['command']>>>();
  let busy = $state(false);
  let message = $state('');
  let review = $state('');
  const selected = $derived(devices.find((device) => device.key === key));
  const recipes = ['valkey', 'caddy'];
  const rows = $derived(recipes.filter((name) => (catalogue ? status?.bundled : status?.installed)?.includes(name)));

  let open = $state(false);
  let refreshing = false;
  let revision = 0;

  async function refreshStatus() {
    if (!open || !status || busy || review || refreshing || !selected) return;
    const request = revision;
    refreshing = true;
    try {
      const next = await api.command(key, 'status').catch(() => undefined);
      if (request !== revision || !open || review) return;
      status = next;
      if (!status) message = 'No confirmed result. Check remote permission and refresh the status before trying again.';
    } finally {
      refreshing = false;
    }
  }

  onMount(() => watchAndroidStatus(() => { void refreshStatus(); }));

  async function load() {
    if (busy) return;
    revision++;
    busy = true;
    key = review = message = '';
    status = undefined;
    devices = [];
    try {
      const result = await api.devices();
      if (result.ok) devices = result.value;
      if (!devices.length) message = result.ok ? 'No paired devices.' : 'Could not read the paired devices.';
    } finally {
      busy = false;
    }
  }

  async function run(action: string) {
    if (!selected || busy) return;
    revision++;
    busy = true;
    review = message = '';
    try {
      status = await api.command(key, action);
      if (!status) message = 'No confirmed result. Check remote permission and refresh the status before trying again.';
    } finally {
      busy = false;
    }
  }
</script>

<details ontoggle={(event) => { open = event.currentTarget.open; if (open) void load(); }}>
  <summary>Paired mobile devices</summary>
  <p>In Settings → Runner capabilities, choose Local server and enable foreground jobs on iOS or Remote deployments on Android. Select its matching link fingerprint below.</p>
  {#if devices.length}
    <label>Paired device
      <select disabled={busy} bind:value={key} onchange={() => { revision++; status = undefined; review = message = ''; }}>
        <option value="">Choose a device</option>
        {#each devices as device (device.key)}
          <option value={device.key}>{device.name} · {device.fingerprint}</option>
        {/each}
      </select>
    </label>
    <FormButton disabled={busy || !key} onclick={() => run('status')}>Refresh status</FormButton>
  {:else}
    <FormButton disabled={busy} onclick={load}>Refresh devices</FormButton>
  {/if}
  <div role="status">
    {#if busy}Waiting for the hub…{:else if message}{message}
    {:else if status?.active === 'ios'}Foreground jobs enabled. Submit jobs in Applications.
    {:else if status}
      {[...runningApps(status), ...(status.alpineEnabled ? ['Alpine jobs'] : [])].join(', ') || 'No service running'}{status.paused ? ' · Paused for device resources' : ''}
    {/if}
  </div>
  {#if status && selected && status.active !== 'ios'}
    {#if status.alpineEnabled != null}
      <div class="recipe">
        <strong>Alpine jobs</strong>
        <span>Submit pipelines in Applications · 4 KiB per step. Stopping cancels jobs and clears history.</span>
        <FormButton disabled={busy || (!status.alpineEnabled && status.paused)}
          onclick={() => run(status?.alpineEnabled ? 'stop-alpine' : 'start-alpine')}>
          {status.alpineEnabled ? 'Stop Alpine jobs' : 'Start Alpine jobs'}
        </FormButton>
      </div>
    {/if}
    {#each rows as name (name)}
      {@const active = runningApps(status).includes(name)}
      {@const installed = status.installed.includes(name)}
      {@const title = name === 'valkey' ? 'Valkey' : 'Caddy'}
      {@const action = active ? 'stop' : installed ? 'start' : 'deploy'}
      <div class="recipe">
        <strong>{title}</strong>
        <span>{name === 'valkey' ? 'Private key-value store' : 'Private single-file server'}</span>
        {#if review === name}
          <span>Install and start {title} on {selected.name} ({selected.fingerprint})? Data stays on the device after stopping.</span>
          <FormButton onclick={() => review = ''}>Cancel</FormButton>
          <FormButton tone="primary" disabled={busy || !canStart(status)} onclick={() => run(`deploy-${name}`)}>Install and start</FormButton>
        {:else}
          <FormButton disabled={busy || (!active && !canStart(status))}
            onclick={() => { if (action === 'deploy') review = name; else void run(`${action}-${name}`); }}>
            {active ? 'Stop' : installed ? 'Start' : 'Review install'}
          </FormButton>
        {/if}
      </div>
    {:else}
      {#if status.alpineEnabled == null}
        <p>{catalogue ? 'No bundled recipes available.' : 'No installations. Open Catalogue to deploy a bundled service.'}</p>
      {/if}
    {/each}
  {/if}
</details>

<style>
  details { padding: var(--space-4); }
  summary { cursor: pointer; }
  select { max-inline-size: 100%; min-block-size: var(--target-min-touch); }
  .recipe { display: flex; align-items: center; flex-wrap: wrap; gap: var(--space-3); padding-block: var(--space-2); }
</style>
