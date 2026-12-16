<script lang="ts">
  import { untrack } from 'svelte';
  import type { SourceBuildApi } from '../builds/api';
  import { ProjectBuildList } from '../builds/list.svelte';
  import BuildList from '../builds/ProjectBuildList.svelte';

  const { api, projectId, fullName, sha }: {
    api: SourceBuildApi; projectId: string; fullName: string; sha: string;
  } = $props();

  const list = untrack(() => new ProjectBuildList(api, projectId, { fullName, sha }));
  $effect(() => { untrack(() => void list.refresh()); });
</script>

{#if list.available === false}
  <p>Build history unavailable</p>
{:else if list.available && list.builds.length}
  <BuildList {list} />
{:else if list.available}
  <p>No matching build in the latest 20 project jobs.</p>
{/if}
