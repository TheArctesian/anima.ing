<script lang="ts">
  import { untrack } from 'svelte';
  import { dayLabel } from '$lib/events/panel/view';
  import { dataAge } from '$lib/hub/hub';
  import Icon from '$lib/icons/Icon.svelte';
  import BranchPick from '../forge/BranchPick.svelte';
  import ForgeSection from '../forge/ForgeSection.svelte';
  import type { ForgeApi } from '../forge/api';
  import { ForgeList } from '../forge/list.svelte';
  import type { Commit } from '../forge/types';
  import { checksMark, shortSha } from '../forge/words';

  import CommitBuilds from './CommitBuilds.svelte';
  import { historyLanes } from './lanes';

  interface Props {
    api: ForgeApi;
    builds?: import('../builds/api').SourceBuildApi | undefined;
    projectId: string;
    fullName: string;
    repository: string;
    defaultBranch: string;
    now: () => Date;
  }

  const { api, builds, projectId, fullName, repository, defaultBranch, now }: Props = $props();
  // svelte-ignore state_referenced_locally
  let branch = $state(defaultBranch);
  const list = new ForgeList<Commit>((ask) => api.commits(repository, branch, ask), (row) => row.sha);

  const lanes = $derived(historyLanes(list.rows));
  const width = $derived((lanes.at(-1)?.width ?? 1) * 14);
  let search = $state('');
  let chosen = $state('');
  const selected = $derived(list.rows.find(row => row.sha === chosen));
  const diff = $derived(selected ? api.diff(repository,selected.sha) : null);
  const detail = $derived(selected ? api.commitDetail(repository,selected.sha) : null);
  function matches(row: Commit) {
    return [row.sha,row.title,row.authorLogin,row.authorName].some(field => field?.toLowerCase().includes(search.trim().toLowerCase()));
  }
  $effect(() => {
    chosen = '';
    search = '';
    void branch;
    void repository;
    untrack(() => void list.load());
  });

  /** Each commit with the day heading it opens, if it is the first of its day. */
  const days = $derived(
    list.rows.map((commit, index) => {
      const day = dayLabel(commit.committedAt, now());
      const before = list.rows[index - 1];
      return before !== undefined && dayLabel(before.committedAt, now()) === day ? null : day;
    }),
  );
</script>

{#snippet tools()}
  <BranchPick {api} {repository} value={branch} onChange={(next) => (branch = next)} />
{/snippet}

<ForgeSection title="Commits" icon="carbon:recently-viewed" {list} {now} {tools} empty="No commits">
  <input type="search" aria-label="Search loaded commits" placeholder="Search loaded commits by author, message or SHA" bind:value={search} />
  {#if selected}
    <aside>
      <button tabindex="0" type="button" onclick={() => chosen = ''}>Close</button>
      <strong>{selected.title}</strong>
      <p>{selected.authorName} · {new Date(selected.committedAt).toLocaleString()}</p>
      <code>{selected.sha}</code>
      {#await detail}
        <p>Reading checks…</p>
      {:then reply}
        {@const node = reply?.ok ? reply.value.edges[0]?.node : undefined}
        {#if node?.sha === selected.sha}
          {@const mark = checksMark(node.checks)}
          <p class={mark.tone}><Icon name={mark.icon} size="sm" /> {mark.words}</p>
          {#if node.message}<p>{node.message}</p>{/if}
        {:else}<p>Commit details unavailable</p>{/if}
      {/await}
      {#await diff}
        <p>Reading changes…</p>
      {:then reply}
        {@const node = reply?.ok ? reply.value.edges[0]?.node : undefined}
          {#if node?.sha === selected.sha && node.diff}
            <div class="changes">
              <strong>{node.diff.files.length} files shown</strong>
              {#if selected.parents.length > 1} · Compared with first parent {shortSha(selected.parents[0] ?? '')}{/if}
              {#if node.diff.read.stale}<p>Cached diff · {new Date(node.diff.read.at).toLocaleString()}</p>{/if}
              {#each node.diff.files as file, index (index)}
                <details>
                  <summary tabindex="0">{file.path} · {file.status} · +{file.additions} −{file.deletions}</summary>
                  {#if file.patch}<pre>{file.patch}</pre>{:else}<p>Patch unavailable</p>{/if}
                  {#if file.truncated}<p>Excerpt only. Open the full diff on GitHub.</p>{/if}
                </details>
              {/each}
              {#if node.diff.truncated}<p>More files on GitHub</p>{/if}
            </div>
          {:else}<p>Diff unavailable</p>{/if}
      {/await}
      {#if builds}
        {#key selected.sha}<CommitBuilds api={builds} {projectId} {fullName} sha={selected.sha} />{/key}
      {/if}
      <p>Parents · {selected.parents.join(', ') || 'Root commit'}</p>
      <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- external forge address -->
      <a tabindex="0" href={selected.url} target="_blank" rel="noreferrer">View files and diff on GitHub ↗</a>
    </aside>
  {/if}
  {#if !list.rows.some(matches)}<p>No match in loaded commits</p>{/if}
  <ol class="rows" aria-label="Commits">
    {#each list.rows as commit, index (commit.sha)}
      {@const graph = lanes[index]}
      {#if matches(commit)}
      {@const day = days[index]}
      {#if !search.trim() && day !== null && day !== undefined && day !== ''}<li class="day" aria-hidden="true">{day}</li>{/if}
      <li class="row" class:chosen={chosen === commit.sha}>
        {#if graph && !search.trim()}
          <svg aria-hidden="true" width={width} viewBox="0 0 {width} 50" preserveAspectRatio="none">
            {#each graph.through as lane (lane)}
              <path d="M{lane*14+7} 0v50" />
            {/each}
            {#if graph.incoming}<path d="M{graph.lane*14+7} 0v25" />{/if}
            {#each graph.parents as lane (lane)}
              <path d="M{graph.lane*14+7} 25 Q{lane*14+7} 25 {lane*14+7} 50" />
            {/each}
            <circle cx={graph.lane*14+7} cy="25" r="4" />
          </svg>
        {:else}<span></span>{/if}
        <span class="main">
          <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- an address on GitHub -->
          <a tabindex="0" href={commit.url} target="_blank" rel="noreferrer">{commit.title}</a>
          <span class="sub">{commit.authorLogin ?? commit.authorName} · {dataAge(new Date(commit.committedAt), now())}</span>
        </span>
        <button tabindex="0" class="sha" type="button" aria-pressed={chosen === commit.sha} onclick={() => chosen = commit.sha}>{shortSha(commit.sha)}</button>
      </li>
      {/if}
    {/each}
  </ol>
</ForgeSection>

<style>
  .changes { min-inline-size: 0; max-inline-size: 100%; overflow-wrap: anywhere; }
  summary { cursor: pointer; color: var(--accent); padding-block: var(--space-2); }
  pre { white-space: pre-wrap; overflow: auto; max-block-size: 35vh; font-size: var(--text-sm); }
  button { background: transparent; border: none; font: inherit; cursor: pointer; }
  input { font: inherit; background: var(--surface-sunken); color: var(--text); border: var(--border-thin) solid var(--border-subtle); border-radius: var(--radius-sm); inline-size: 100%; padding: var(--space-2); }
  aside { padding: var(--space-3); background: var(--surface-raised); overflow-wrap: anywhere; }
  aside button { float: right; }
  .chosen { background: var(--surface-selected); }
  button,svg { color: var(--accent); }
  svg { align-self: stretch; height: calc(100% + var(--space-4)); margin-block: calc(-1 * var(--space-2)); max-inline-size: var(--space-16); fill: currentColor; }
  path { stroke: currentColor; fill: none; }
  .rows {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .day {
    padding: var(--space-3) 0 var(--space-2);
    border-block-end: var(--border-thin) solid var(--border-subtle);
    color: var(--text-secondary);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
    letter-spacing: var(--tracking-small);
  }

  .row {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) 0;
    border-block-end: var(--border-thin) solid var(--border-subtle);
  }

  .main {
    display: flex;
    flex-direction: column;
    min-inline-size: 0;
  }

  .main a {
    overflow: hidden;
    color: var(--text);
    text-decoration: none;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .main a:hover {
    text-decoration: underline;
  }

  .sub {
    color: var(--text-tertiary);
    font-size: var(--text-xs);
  }

  .sha {
    color: var(--text-secondary);
    font-family: var(--font-mono);
    font-size: var(--text-xs);
  }

  .up {
    color: var(--status-up);
  }

  .down {
    color: var(--status-down);
  }

  .running {
    color: var(--accent);
  }

  .quiet {
    color: var(--text-quiet);
  }
</style>
