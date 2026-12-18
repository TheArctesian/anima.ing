<script lang="ts">
  import { resolve } from '$app/paths';
  import type { Project } from '../api';
  import { projectStatusWords, resourceKindWords } from '../words';
  import Activity from './Activity.svelte';
  import type { ReadActivity } from './api';

  const { project, read }: {project: Project; read: ReadActivity} = $props();
  const repositories = $derived(project.repositories.filter(repo => !repo.leftOut && !repo.gone));
</script>

<aside aria-label="Project details">
  <h2>{project.name}</h2>
  <p>{projectStatusWords(project)}</p>
  <Activity {project} {read} />
  {#each repositories as repo (repo.id)}
    <section>
      <strong>{repo.fullName}</strong>
      <p>{repo.description ?? ''}</p>
      <p>Default branch · {repo.defaultBranch ?? 'Unknown'}</p>
      {#if repo.lastCommitAt}<p>Latest commit · {new Date(repo.lastCommitAt).toLocaleString()}</p>{/if}
    </section>
  {/each}
  <h3>Deployment resources</h3>
  {#each project.resources as resource (resource.id)}
    <p>{resourceKindWords(resource.kind)} · {resource.state === 'CONFIRMED' ? 'Confirmed' : 'Needs review'}</p>
  {:else}
    <p>No resources reported</p>
  {/each}
  <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- append the tab to the resolved project -->
  <a tabindex="0" href={`${resolve('/projects/[slug]',{slug:project.slug})}?tab=history`}>Open Git log →</a>
</aside>

<style>
  aside { border-inline-start: var(--border-thin) solid var(--border-subtle); padding-inline-start: var(--space-5); position: sticky; inset-block-start: var(--space-5); max-block-size: 80vh; overflow: auto; overflow-wrap: anywhere; }
  h2,h3,strong { font-weight: var(--weight-medium); font-size: var(--text-md); }
  h2 { margin: 0; font-size: var(--text-lg); }
  p { color: var(--text-secondary); font-size: var(--text-sm); }
  section,h3 { border-block-start: var(--border-thin) solid var(--border-subtle); margin-block-start: var(--space-4); padding-block-start: var(--space-4); }
  a { color: var(--accent); }
</style>
