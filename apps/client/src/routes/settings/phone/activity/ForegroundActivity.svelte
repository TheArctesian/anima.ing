<script lang="ts">
  import { useHub } from '$lib/hub/context';
  import { readLink } from '$lib/desktop/link/shell';
  import { iosJobs } from '$lib/desktop/runner/workload';
  import { activeLinkKey } from '$lib/link/devices';
  import { remoteApps } from '$lib/hosting/remote/api';

  const { origin, onstop }: { origin: string; onstop: () => void } = $props();
  const hub = useHub();
  const api = remoteApps(hub);
  let summary = $state('Checking activity…');

  async function activity() {
    const link = await readLink();
    const key = link.ok && activeLinkKey(origin, link.value);
    if (!key || hub.address.origin !== origin) return;
    const jobs = await api.jobs(key, 'jobs');
    if (!jobs) return;
    const running = jobs.filter((job) => job.state === 'running').length;
    const latest = jobs.find((job) => job.state !== 'running');
    const result = latest ? 'Last job ' + latest.state + ' · ' + latest.steps.join(' → ') : 'No finished jobs yet';
    return (running ? running + ' running' : 'Ready for jobs') + ' · ' + result;
  }

  $effect(() => {
    let closed = false;
    let timer: number;
    async function refresh() {
      if (!document.hidden) {
        const enabled = await iosJobs(origin, 'status').catch(() => undefined);
        if (closed) return;
        if (enabled === false) return onstop();
        const next = enabled ? await activity().catch(() => undefined) : undefined;
        if (closed) return;
        summary = next ?? 'Activity unavailable. Check the paired hub connection.';
      }
      timer = window.setTimeout(() => void refresh(), 3000);
    }
    void refresh();
    return () => { closed = true; window.clearTimeout(timer); };
  });
</script>

<p role="status">{summary}</p>

<style>
  p { overflow-wrap: anywhere; }
</style>
