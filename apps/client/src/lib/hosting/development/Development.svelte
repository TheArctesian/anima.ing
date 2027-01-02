<script lang="ts">
  import { onMount } from 'svelte';
  import { resolve } from '$app/paths';
  import type { Hub } from '$lib/hub/hub';
  import { projectsApi } from '$lib/projects/api';
  import { ProjectsStore } from '$lib/projects/store.svelte';
  import { sourceBuildApi } from '$lib/projects/builds/api';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Projects from './Projects.svelte';
  import Builds from './Builds.svelte';
  import './development.css';

  const { hub, mode }: { hub: Hub; mode: 'projects' | 'builds' } = $props();
  const store = $derived(new ProjectsStore(projectsApi(hub)));
  const api = $derived(sourceBuildApi(hub));
  let choice = $state('');
  const active = $derived(store.main.find((item) => item.id === choice) ?? (!choice ? store.main[0] : undefined));
  onMount(() => { void store.load(); });
</script>

<div class="development">
  <div class="tools">
    {#if mode === 'builds' && store.status === 'ready' && store.main.length}
      <label>Project
        <select value={active?.id ?? ''} onchange={(event) => { choice = event.currentTarget.value; }}>
          {#if !active}<option value="" disabled>Select a project</option>{/if}
          {#each store.main as item (item.id)}
            <option value={item.id}>{item.name}</option>
          {/each}
        </select>
      </label>
    {:else if store.status === 'ready'}
      <strong>{store.main.length} {store.main.length === 1 ? 'project' : 'projects'} loaded</strong>
    {/if}
    {#if store.hasMore('main') && store.status === 'ready'}
      <FormButton tone="ghost" size="sm" onclick={() => void store.more('main')}>More projects</FormButton>
    {/if}
    <a class="push" href={resolve('/projects')}>Manage projects →</a>
    <FormButton tone="ghost" size="sm" label="Refresh projects" icon="carbon:renew"
      busy={store.status === 'loading'} onclick={() => void store.load()} />
  </div>
  {#if store.status === 'loading'}
    <p role="status">Loading projects…</p>
  {:else if store.status === 'failed'}
    <p role="alert">{store.loadProblem || 'Projects are unavailable.'}</p>
  {:else}
    {#if store.refusal}<p role="alert">{store.refusal.message}</p>{/if}
    {#if !store.main.length}
      <p>No projects to show. Check repository connections and excluded projects in Manage projects.</p>
    {:else if mode === 'projects'}
      <Projects projects={store.main} {api} />
    {:else if active}
      {#key active.id}<Builds project={active} {api} />{/key}
    {/if}
  {/if}
</div>
