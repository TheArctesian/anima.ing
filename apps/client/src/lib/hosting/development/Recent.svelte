<script lang="ts">
  import { onMount } from 'svelte';
  import type { Project } from '$lib/projects/api';
  import type { SourceBuildApi } from '$lib/projects/builds/api';
  import { ProjectBuildList } from '$lib/projects/builds/list.svelte';
  import { jobStateWords } from '$lib/projects/builds/records';

  const { project, api }: { project: Project; api: SourceBuildApi } = $props();
  const list = $derived(new ProjectBuildList(api, project.id));
  onMount(() => { void list.refresh(); });
</script>

<h3>Recent builds</h3>
{#if list.available}
  <dl>
    {#each list.builds.slice(0, 3) as job (job.id)}
      <dt><code>{job.build?.commit.slice(0, 10) ?? job.id.slice(0, 8)}</code></dt>
      <dd>{jobStateWords(job.state)}</dd>
    {:else}<dt>No builds in recent jobs</dt><dd>—</dd>{/each}
  </dl>
{:else}<p>{list.available === false ? 'History unavailable' : 'Checking history…'}</p>{/if}
