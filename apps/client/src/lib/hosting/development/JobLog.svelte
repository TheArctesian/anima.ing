<script lang="ts">
  import { onMount } from 'svelte';
  import type { ProjectBuild } from '$lib/projects/builds/api';
  import type { ProjectBuildList } from '$lib/projects/builds/list.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';

  const { list, job }: { list: ProjectBuildList; job: ProjectBuild } = $props();
  function read(): void {
    if (list.open === job.id) void list.readLog();
    else void list.toggle(job.id);
  }
  onMount(() => {
    read();
    const id = job.id;
    return () => { if (list.open === id) void list.toggle(id); };
  });
</script>

<div class="development">
  <FormButton tone="ghost" size="sm" label="Refresh job log" icon="carbon:renew" onclick={read} />
  {#if job.attempt > 1}<p>Job log may include earlier attempts.</p>{/if}
  {#if list.open !== job.id}<p>Log unavailable.</p>
  {:else if list.logError}<p role="alert">{list.logError}</p>
  {:else if list.log === null}<p role="status">Reading log…</p>
  {:else if list.log}<pre>{list.log}</pre>
  {:else}<p>No log yet.</p>{/if}
</div>
