<script lang="ts">
  import { onMount } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import type { WorkspaceRepository, WorkspaceSearchHit, WorkspaceSearchOutcome } from '$lib/agent-threads/workspace/repositories';

  interface Props {
    live: LiveThreads;
    thread: string;
    folder: string;
    repository?: WorkspaceRepository | undefined;
    query?: string;
    onOpen: (hit: WorkspaceSearchHit) => void;
  }

  let { live, thread, folder, repository, query = $bindable(''), onOpen }: Props = $props();
  let field: HTMLInputElement;
  let busy = $state(false);
  let result = $state<WorkspaceSearchOutcome>();
  let problem = $state('');
  let generation = 0;

  onMount(() => {
    field.focus();
    return () => { generation += 1; };
  });

  async function search(): Promise<void> {
    const input = query.trim();
    if (input === '' || busy || live.linked !== true) return;
    if (new TextEncoder().encode(input).length > 160) {
      result = undefined;
      problem = 'The search text is too long.';
      return;
    }
    const ticket = ++generation;
    const owner = thread;
    const root = folder;
    const selected = repository;
    const stillCurrent = () => ticket === generation && owner === thread && root === folder
      && selected === repository && live.linked === true && query.trim() === input;
    busy = true;
    problem = '';
    result = undefined;
    try {
      const name = selected?.name ?? await primary();
      if (!stillCurrent()) return;
      if (name === undefined) {
        problem = 'Search needs an available registered worktree and a runner that supports it.';
        return;
      }
      const answer = await live.call({ call: 'workspace_repository', thread: owner, read: 'search', repository: name, query: input });
      if (!stillCurrent()) return;
      if (answer.ok && answer.outcome.outcome === 'workspace_search') result = answer.outcome;
      else problem = answer.ok ? 'The runner did not return search results.' : answer.words;
    } finally {
      if (ticket === generation) busy = false;
    }
  }

  async function primary(): Promise<string | undefined> {
    const answer = await live.call({ call: 'workspace_repository', read: 'list', thread });
    if (!answer.ok || answer.outcome.outcome !== 'workspace_repositories') return undefined;
    return answer.outcome.repositories.find((item) => item.folder === folder)?.name;
  }
</script>

<form aria-label="Search workspace text" onsubmit={(event) => { event.preventDefault(); void search(); }}>
  <label>
    Workspace text
    <input type="search" bind:this={field} bind:value={query} maxlength="160" placeholder="Exact text, case-sensitive" autocomplete="off" oninput={() => { result = undefined; problem = ''; }} />
  </label>
  <FormButton size="sm" type="submit" disabled={busy || query.trim() === '' || live.linked !== true}>Search</FormButton>
</form>
{#if busy}<p role="status">Searching the registered worktree…</p>{/if}
{#if problem !== ''}<p role="alert">{problem}</p>{/if}
{#if result !== undefined}
  <p role="status">{result.hits.length === 0 ? 'No matches.' : `${String(result.hits.length)} matches.`}
    {#if result.limited} Search reached its scan limit.{/if}
  </p>
  <ul aria-label="Workspace text matches">
    {#each result.hits as hit (`${hit.path}:${String(hit.line)}`)}
      <li><button type="button" onclick={() => onOpen(hit)}>
        <strong>{hit.path}:{hit.line}</strong>
        <code>{hit.excerpt}</code>
      </button></li>
    {/each}
  </ul>
{/if}

<style>
  form {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3);
  }

  label {
    display: grid;
    flex: 1 1 var(--space-24);
    gap: var(--space-1);
    min-inline-size: 0;
    font-size: var(--code-text-meta);
  }

  input, button, code {
    font: inherit;
  }

  input {
    min-inline-size: 0;
    color: var(--text);
  }

  p, ul {
    margin: 0;
    padding: var(--space-2) var(--space-3);
    font-size: var(--code-text-meta);
  }

  ul {
    display: grid;
    gap: var(--space-1);
    overflow: auto;
    list-style: none;
  }

  li button {
    display: grid;
    gap: var(--space-1);
    inline-size: 100%;
    padding: var(--space-2);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    background: var(--surface-base);
    color: var(--text);
    text-align: start;
    overflow-wrap: anywhere;
  }

  li button:hover {
    background: var(--surface-hover);
  }
</style>
