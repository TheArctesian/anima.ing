<script lang="ts">
  import { onMount } from 'svelte';
  import { androidWorkload, type Action, type Run } from '$lib/desktop/runner/workload';
  import FormButton from '$lib/forms/FormButton.svelte';
  import SettingRow from '$lib/settings/SettingRow.svelte';

  let { origin }: { origin: string } = $props();
  const apps = {
    store: { title: 'SQLite store', detail: 'Use GET, PUT or DELETE at /v1/store/{key} for up to 256 keys. Each value can hold 64 KiB. Stopping keeps the data on this device.' },
    sha256: { title: 'SHA-256 checksums', detail: 'POST up to 64 KiB to /v1/sha256. The service keeps no input data.' },
    remote: { title: 'Remote deployments', detail: 'Allow this paired hub to install and manage bundled applications and to run Alpine pipelines and read their results. Stop ends remote access, running apps and Alpine jobs. Saved data stays on this device.' },
    linux: { title: 'Alpine Linux jobs', detail: 'POST data to /v1/linux/gzip, /v1/linux/lines or /v1/linux/sort. Each PRoot job accepts and returns up to 64 KiB.' },
  } as const;
  let run = $state<Run>();
  let pending = $state<Action>();
  let error = $state('');
  let revision = 0;
  const active = $derived(run?.name && run.state !== 'failed' && run.state !== 'stopped' ? run.name : undefined);

  const mixed = $derived(run?.linuxEnabled && active && active !== 'linux');
  function canStart(name: string) {
    if (!run || pending) return false;
    if (!active) return true;
    if (run.state !== 'running' || run.linuxEnabled === undefined) return false;
    return name === 'linux' ? ['valkey', 'caddy', 'remote'].includes(active)
      : name === 'remote' && active === 'linux';
  }

  async function command(action: Action) {
    if (pending || (action === 'status' && document.hidden)) return;
    const request = ++revision;
    if (action !== 'status') {
      pending = action;
      error = '';
    }
    try {
      const update = await androidWorkload(origin, action);
      if (request !== revision) return;
      run = update;
      if (error === 'Could not read the workload status.') error = '';
      if (update.state === 'failed') error = 'The workload stopped unexpectedly. Check available storage and try again.';
    } catch {
      if (request === revision) {
        error = action === 'status' ? 'Could not read the workload status.' : (action === 'stop' || action === 'stop-linux')
          ? 'Could not stop the workload. Try Stop in the Android notification.'
          : 'Could not start. Check that this device is enrolled and connected to its hub.';
      }
    } finally {
      if (request === revision) pending = undefined;
    }
  }

  onMount(() => {
    const refresh = () => { void command('status'); };
    refresh();
    const timer = window.setInterval(refresh, 3000);
    document.addEventListener('visibilitychange', refresh);
    return () => {
      revision += 1;
      window.clearInterval(timer);
      document.removeEventListener('visibilitychange', refresh);
    };
  });
</script>

<SettingRow label="Server workloads" stacked>
  {#snippet hint()}
    <p class="hint">Alpine jobs can run alongside Valkey and Caddy. Only the paired hub can reach them on port 47102. Stop in the Android notification ends all workloads.</p>
  {/snippet}
  <span role="status">
    {#if active && run}
      {active === 'valkey' || active === 'caddy' ? 'Local applications' : apps[active].title}{run.running?.length ? ' · ' + run.running.join(', ') : ''}{mixed ? ' · Alpine jobs' : ''} · {run.state} · {run.completed} completed
    {:else if run}
      Stopped
    {:else}
      Checking availability…
    {/if}
  </span>
  {#if active === 'valkey' || active === 'caddy'}
    <FormButton disabled={!!pending} onclick={() => command('stop')}>Stop all workloads</FormButton>
  {/if}
  {#snippet message()}
    {#if run?.state === 'paused'}<p class="hint">Paused for power, memory or temperature. Work resumes when conditions improve.</p>{/if}
    {#if run?.changeFailed}<p role="alert">The last change failed. Check device resources and try again.</p>{/if}
    {#if error}<p role="alert">{error}</p>{/if}
  {/snippet}
</SettingRow>
{#each Object.entries(apps).filter(([key]) => (key !== 'linux' || run?.linuxAvailable) && (key !== 'remote' || run?.remoteAvailable)) as [name, app] (name)}
  <SettingRow label={app.title} stacked>
    {#snippet hint()}<p class="hint">{app.detail}</p>{/snippet}
    {#if name === 'linux' && mixed}
      <FormButton busy={pending === 'stop-linux'} disabled={!!pending || run?.state === 'stopping'} onclick={() => command('stop-linux')}>Stop Alpine jobs</FormButton>
    {:else if name === active}
      <FormButton busy={pending === 'stop'} onclick={() => command('stop')}>{name === 'remote' ? 'Stop all workloads and remote deployments' : 'Stop'}</FormButton>
    {:else}
      <FormButton busy={pending === name} disabled={!canStart(name)} onclick={() => command(name as keyof typeof apps)}>Start {app.title}</FormButton>
    {/if}
  </SettingRow>
{/each}
