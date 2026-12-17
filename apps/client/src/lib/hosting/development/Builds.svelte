<script lang="ts">
  import { onMount } from 'svelte';
  import { resolve } from '$app/paths';
  import type { Project } from '$lib/projects/api';
  import type { SourceBuildApi } from '$lib/projects/builds/api';
  import { ProjectBuildList } from '$lib/projects/builds/list.svelte';
  import { jobStateWords, jobTone, recipeOf, targetOf } from '$lib/projects/builds/records';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Workspace from '../workspace/Workspace.svelte';
  import JobLog from './JobLog.svelte';

  const { project, api }: { project: Project; api: SourceBuildApi } = $props();
  const list = $derived(new ProjectBuildList(api, project.id));
  let search = $state('');
  let filter = $state('All');
  let selected = $state('');
  let refreshing = $state(false);
  const matches = $derived(list.builds.filter((job) =>
    [job.id, job.deviceId, job.build?.commit, recipeOf(job.build?.recipe), targetOf(job.build?.target)]
      .some((field) => field?.toLowerCase().includes(search.trim().toLowerCase()))));
  function includes(filterName: string, state: string): boolean {
    if (filterName === 'All') return true;
    if (filterName === 'In progress') return ['CLAIMED', 'PREPARING', 'RUNNING', 'FINISHING'].includes(state);
    return jobStateWords(state) === filterName;
  }
  const rows = $derived(matches.filter((item) => includes(filter, item.state)));
  const index = $derived(rows.findIndex((job) => job.id === selected));
  const current = $derived(rows[index]);
  const identity = $derived(current ? current.id + '/' + current.attempt : '');
  function choose(position: number): void { selected = rows[position]?.id ?? ''; }
  async function refresh(): Promise<void> {
    if (refreshing) return;
    refreshing = true;
    try { await list.refresh(); } finally { refreshing = false; }
  }
  onMount(() => { void refresh(); });
</script>

{#snippet stages()}
  {#if current}
    <h3>Build stages</h3>
    <dl>
      <dt>Queued</dt><dd>{new Date(current.createdAt).toLocaleString()}</dd>
      {#if current.claimedAt}<dt>Assigned</dt><dd>{new Date(current.claimedAt).toLocaleString()}</dd>{/if}
      {#if current.endedAt}<dt>Ended</dt><dd>{new Date(current.endedAt).toLocaleString()}</dd>{/if}
      <dt>Last state</dt><dd data-tone={jobTone(current.state)}>{jobStateWords(current.state)}</dd>
      {#if current.reason}<dt>Reason</dt><dd>{current.reason.replaceAll('_', ' ')}</dd>{/if}
    </dl>
  {/if}
{/snippet}

<Workspace open={!!current} title={project.name} {identity} subtitle={current ? recipeOf(current.build?.recipe) + ' · ' + jobStateWords(current.state) : ''}
  onclose={() => { selected = ''; }} previous={index > 0 ? () => choose(index - 1) : undefined}
  next={index + 1 < rows.length ? () => choose(index + 1) : undefined}>
  <div class="development">
    <div class="tools">
      <div class="segments">
        {#each ['All', 'In progress', 'Queued', 'Failed', 'Done'] as name (name)}
          <button type="button" aria-pressed={filter === name} onclick={() => { filter = name; }}>
            {name} {matches.filter((item) => includes(name, item.state)).length}
          </button>
        {/each}
      </div>
      <input class="push" type="search" placeholder="Find a build" aria-label="Find a build" bind:value={search} />
      <FormButton size="sm" tone="ghost" icon="carbon:renew" label="Refresh builds" busy={refreshing} onclick={() => void refresh()} />
    </div>
    {#if list.available}
      <div class="columns" aria-hidden="true"><span>Build</span><span>State</span><span>Revision</span><span>Target</span></div>
      {#each rows as job, i (job.id)}
        <button type="button" class="columns" aria-pressed={current?.id === job.id} onclick={() => choose(i)}>
          <span><strong>{recipeOf(job.build?.recipe)}</strong><small>{job.id.slice(0, 8)} · {new Date(job.createdAt).toLocaleDateString()}</small></span>
          <span data-tone={jobTone(job.state)}>{jobStateWords(job.state)}</span>
          <code>{job.build?.commit.slice(0, 8) ?? '—'}</code>
          <span>{targetOf(job.build?.target)}</span>
        </button>
      {:else}<p>No matching builds among the last 20 project jobs.</p>{/each}
      {#if rows.length}<p>Builds from the last 20 project jobs</p>{/if}
    {:else}<p role="status">{list.available === null ? 'Loading builds…' : 'Build history unavailable.'}</p>{/if}
    <a href={resolve('/projects/[slug]', { slug: project.slug })}>Open project and build options →</a>
  </div>
  {#snippet inspector(full)}
    {#if current}
      <div class="development facts" class:full>
        <div>
          {@render stages()}
          <h3>Build request</h3>
          <dl>
            <dt>Target</dt><dd>{targetOf(current.build?.target)}</dd>
            <dt>Last node</dt><dd>{current.deviceId ?? 'Not reported'}</dd>
            <dt>Attempts</dt><dd>{current.attempt}</dd>
            <dt>Build ID</dt><dd><code>{current.id}</code></dd>
          </dl>
        </div>
        <div>
          <h3>Source</h3>
          <p>Requested commit</p>
          <code>{current.build?.commit ?? 'Unavailable'}</code>
          <h3>Artifact evidence</h3>
          <p>This record does not verify the source checkout, retained bytes or deployment.</p>
          <a href={resolve('/projects/[slug]', { slug: project.slug })}>Open project →</a>
        </div>
      </div>
    {/if}
  {/snippet}
  {#snippet activity()}<div class="development">{@render stages()}</div>{/snippet}
  {#snippet logs()}
    {#if current}
      {#key identity}<JobLog {list} job={current} />{/key}
    {/if}
  {/snippet}
</Workspace>
