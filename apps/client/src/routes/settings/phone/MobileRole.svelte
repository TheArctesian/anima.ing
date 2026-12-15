<script lang="ts">
  import { onMount } from 'svelte';
  import { useHub } from '$lib/hub/context';
  import { androidWorkload, iosJobs } from '$lib/desktop/runner/workload';
  import SettingRow from '$lib/settings/SettingRow.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import ForegroundActivity from './activity/ForegroundActivity.svelte';
  import { availabilityHint } from './activity/availability';
  import { readRunnerReport } from '$lib/desktop/runner/report';
  import AndroidWorkloads from './AndroidWorkloads.svelte';
  import { mobileDevice, changeRole } from './mobile-role';

  const { origin, android }: { origin: string; android: boolean } = $props();
  const hub = useHub();
  let device = $state<Awaited<ReturnType<typeof mobileDevice>>>();
  let enabled = $state(false);
  let busy = $state(false);
  let message = $state('');
  const server = $derived(device?.kind === 'local-server' || (android && ['phone', 'tablet'].includes(device?.kind ?? '')));
  async function stopWork() {
    if (android) await androidWorkload(origin, 'stop');
    else enabled = await iosJobs(origin, 'stop');
  }

  async function startWork() {
    if (!android && server && device) enabled = await iosJobs(origin, 'start', device.id);
  }

  async function saveRole(local: boolean) {
    if (!device || !await changeRole(hub, android, device.id, local)) throw new Error();
  }

  async function readRole() {
    if (!android) enabled = await iosJobs(origin, 'status');
    device = await mobileDevice(hub, android);
  }

  async function handle(action: 'read' | 'server' | 'workstation' | 'start' | 'stop') {
    if (busy) return;
    busy = true;
    message = '';
    try {
      if (action === 'workstation' || action === 'stop') {
        await stopWork();
      }
      if (action === 'server' || action === 'workstation') {
        await saveRole(action === 'server');
      }
      await readRole();
      if (action === 'start') await startWork();
      if (!device) message = 'Enroll this device in Devices and reconnect to the paired hub.';
      else if (action === 'start' && !enabled) message = availabilityHint(await readRunnerReport().catch(() => undefined));
    } catch {
      message = 'Could not confirm the change. Reconnect to the enrolled hub and refresh.';
    } finally {
      busy = false;
    }
  }
  onMount(() => {
    void handle('read');
    const refresh = () => { if (!document.hidden) void handle('read'); };
    document.addEventListener('visibilitychange', refresh);
    return () => document.removeEventListener('visibilitychange', refresh);
  });
</script>

<div class="role">
  <SettingRow label="Device role" stacked>
    {#if device}
      <p>{server ? 'Local server' : 'Workstation'} · {device.name}</p>
      <FormButton disabled={busy} onclick={() => handle(server ? 'workstation' : 'server')}>
        {server ? 'Use as workstation' : 'Use as local server'}
      </FormButton>
    {/if}
    <FormButton disabled={busy} onclick={() => handle('read')}>Refresh role</FormButton>
    {#if message}<p role="status">{message}</p>{/if}
  </SettingRow>
  {#if android && server}
    <AndroidWorkloads {origin} />
  {:else if !android && (server || enabled)}
    <SettingRow label="Foreground jobs" stacked>
      {#if enabled}
        <strong>Foreground jobs enabled</strong>
        <ForegroundActivity {origin} onstop={() => { enabled = false; }} />
        <p>Keep Anima open for the paired hub. Stopping jobs or leaving Anima clears job history. Jobs never restart automatically or move to another device.</p>
      {:else}
        <p role="status">Off · The paired hub cannot run jobs.</p>
        <p>Allow the paired hub to submit text and checksum jobs and read results while Anima is open. Leaving stops jobs and clears history. No automatic restart or failover.</p>
      {/if}
      <FormButton tone={enabled ? 'secondary' : 'primary'} disabled={busy} onclick={() => handle(enabled ? 'stop' : 'start')}>
        {enabled ? 'Stop foreground jobs' : 'Enable foreground jobs'}
      </FormButton>
    </SettingRow>
  {/if}
</div>

<style>
  .role :global(button) { min-block-size: var(--target-min-touch); }
</style>
