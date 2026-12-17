<script lang="ts">
  import { resolve } from '$app/paths';
  import type { Project } from '$lib/projects/api';
  import type { SourceBuildApi } from '$lib/projects/builds/api';
  import { resourceKindWords, resourceStateWords } from '$lib/projects/words';
  import Icon from '$lib/icons/Icon.svelte';
  import Workspace from '../workspace/Workspace.svelte';
  import Recent from './Recent.svelte';

  const { projects, api }: { projects: readonly Project[]; api: SourceBuildApi } = $props();
  let search = $state('');
  let filter = $state('All');
  let selected = $state<string>();
  const matches = $derived(projects.filter((project) =>
    [project.name, ...project.repositories.map((repo) => repo.fullName)].some((name) =>
      name.toLowerCase().includes(search.trim().toLowerCase()))));
  function category(project: Project): string {
    return project.repositories.some((repo) => !repo.gone && !repo.leftOut && !repo.archived) ? 'Listed source' : 'Needs review';
  }
  const rows = $derived(matches.filter((project) => filter === 'All' || category(project) === filter));
  const index = $derived(rows.findIndex((project) => project.id === selected));
  const current = $derived(rows[index]);
  function choose(position: number): void { selected = rows[position]?.id; }
</script>

<Workspace open={!!current} title={current?.name ?? ''} identity={current?.id}
  subtitle={current?.slug} onclose={() => { selected = undefined; }}
  previous={index > 0 ? () => choose(index - 1) : undefined}
  next={index + 1 < rows.length ? () => choose(index + 1) : undefined}>
  <div class="development">
    <div class="tools">
      <div class="segments">
        {#each ['All', 'Listed source', 'Needs review'] as name (name)}
          <button type="button" aria-pressed={filter === name} onclick={() => { filter = name; }}>
            {name} {name === 'All' ? matches.length : matches.filter((item) => category(item) === name).length}
          </button>
        {/each}
      </div>
      <input class="push" type="search" placeholder="Find a project" aria-label="Find a project" bind:value={search} />
    </div>
    <div class="columns" aria-hidden="true"><span>Project</span><span>Branch</span><span>Language</span><span>Resources</span></div>
    {#each rows as project, i (project.id)}
      {@const repos = project.repositories.filter((item) => !item.leftOut && !item.gone)}
      <button class="columns" type="button" aria-pressed={current?.id === project.id} onclick={() => choose(i)}>
        <strong><Icon name="carbon:folder-shared" size="sm" /> {project.name}</strong>
        <span>{repos.length > 1 ? repos.length + ' repositories' : repos[0]?.defaultBranch ?? 'Unavailable'}</span>
        <span>{repos.length === 1 ? repos[0].primaryLanguage ?? '—' : '—'}</span>
        <span>{project.resources.length}</span>
      </button>
    {:else}
      <p>No matching projects in the loaded list.</p>
    {/each}
  </div>
  {#snippet inspector(full)}
    {#if current}
      <div class="development facts" class:full>
        <div>
          <h3>Repositories</h3>
          {#each current.repositories as repo (repo.id)}
            <h4>{repo.fullName}</h4>
            <dl>
              <dt>Connection</dt><dd>{repo.gone ? 'Missing' : repo.leftOut ? 'Excluded' : repo.archived ? 'Archived' : 'Listed'}</dd>
              <dt>Default branch</dt><dd>{repo.defaultBranch ?? 'Unavailable'}</dd>
              <dt>Language</dt><dd>{repo.primaryLanguage ?? 'Unavailable'}</dd>
              {#if full && repo.lastCommitAt}<dt>Last commit</dt><dd>{new Date(repo.lastCommitAt).toLocaleDateString()}</dd>{/if}
            </dl>
          {:else}<p>No repositories reported.</p>{/each}
          <a href={resolve('/projects/[slug]', { slug: current.slug })}>Open project →</a>
        </div>
        <div>
          {#key current.id}<Recent project={current} {api} />{/key}
          <h3>Resources</h3>
          <dl>
            {#each current.resources as item (item.id)}
              <dt>{resourceKindWords(item.kind)}</dt><dd>{resourceStateWords(item)}</dd>
            {:else}<dt>None reported</dt><dd>—</dd>{/each}
          </dl>
        </div>
      </div>
    {/if}
  {/snippet}
</Workspace>
