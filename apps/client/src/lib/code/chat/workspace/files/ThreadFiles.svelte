<script lang="ts">
  import { onDestroy, tick } from 'svelte';
  import type { WorkspaceRepository } from '$lib/agent-threads/workspace/repositories';
  import type { FoundFile } from '$lib/agent-threads/live/files';
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import { programName } from '$lib/agent-threads/thread';
  import type { RunRow } from '$lib/agent-threads/live/run';
  import Button from '../../../kit/IconButton.svelte';
  import type { AddDraftContext } from '../../../composer/context/context';
  import FileContextRange from './FileContextRange.svelte';
  import { parentPath } from '../../../panel/files/crumbs';
  import FileSurface from '../../../panel/files/FileSurface.svelte';
  import FilesSurface from '../../../panel/files/FilesSurface.svelte';
  import { baseName, type FileRead } from '../../../panel/files/kinds';
  import { followRoot, latestFile } from './follow';
  import ProjectSearch from './ProjectSearch.svelte';

  const { live, row, repository, primary, onContext }: { live: LiveThreads; row: RunRow; repository?: WorkspaceRepository | undefined; primary?: WorkspaceRepository | undefined; onContext?: AddDraftContext } = $props();
  const worktree = $derived(repository?.folder ?? row.workspace?.top ?? row.folder);
  const project = $derived(repository?.name ?? (baseName(row.folder) || 'Workspace'));
  let surface = $state<FilesSurface>();
  let folder = $state('');
  let query = $state('');
  let contentQuery = $state('');
  let searching = $state(false);
  let line = $state<number>();
  let selected = $state<string>();
  let file = $state<FileRead>({ state: 'loading' });
  let fileWorktree = $state<string>();
  let list = $state<{ paths: readonly FoundFile[]; more: boolean }>();
  let error = $state<string>();
  let refresh = $state(0);
  const run = $derived(live.threads.get(row.id));
  const root = $derived(followRoot(run?.row));
  const canSearch = $derived(row.workspace?.kind === 'worktree' && live.linked === true);
  const canFollow = $derived(repository === undefined && root !== undefined && root === row.folder);
  let following = $state<string>();
  let session = $state<{ thread: string; root: string; after: number }>();
  const canJump = $derived(canFollow && session !== undefined && session.thread === row.id && session.root === root);
  let followButton = $state<HTMLButtonElement>();
  let followed = 0;
  let followRequest = 0;
  let fileRequest = 0;

  onDestroy(() => {
    followRequest += 1;
    fileRequest += 1;
  });

  function pauseFollow(): void {
    following = undefined;
    followRequest += 1;
  }

  function toggleFollow(): void {
    if (following !== undefined) {
      pauseFollow();
    } else {
      beginFollow(false);
    }
  }

  function beginFollow(jump: boolean): void {
    if (!canFollow || root === undefined || live.linked !== true || run === undefined) return;
    const after = jump && canJump && session !== undefined ? session.after : run.seq;
    session = { thread: row.id, root, after };
    followed = after;
    following = root;
    if (jump) followButton?.focus();
  }

  async function read(path: string): Promise<FileRead> {
    const answer = await live.call(repository === undefined ? { call: 'workspace_file', thread: row.id, path } : { call: 'workspace_repository', thread: row.id, read: 'file', repository: repository.name, path });
    const result = answer.ok && answer.outcome.outcome === 'workspace_file' ? answer.outcome.result : undefined;
    if (result?.result === 'text') return { state: 'ready', text: result.text, truncated: result.truncated };
    return { state: 'failed', failure: result?.result === 'not_text' ? 'binary_file' : 'operation_failed' };
  }

  async function open(path: string, at?: number): Promise<void> {
    line = at;
    pauseFollow();
    const request = ++fileRequest;
    selected = path;
    file = { state: 'loading' };
    const requestedWorktree = worktree;
    const result = await read(path);
    if (request !== fileRequest || requestedWorktree !== worktree) return;
    fileWorktree = requestedWorktree;
    file = result;
  }

  function closeFile(): void {
    pauseFollow();
    fileRequest += 1;
    selected = undefined;
  }

  export async function focusSearch(): Promise<void> {
    const scope = worktree;
    closeFile();
    searching = false;
    await tick();
    if (scope === worktree) surface?.focusSearch();
  }

  function navigate(path: string): void {
    closeFile();
    folder = path;
    query = '';
  }

  $effect(() => {
    const term = query.trim();
    const directory = folder;
    const revision = refresh;
    let current = true;
    list = undefined;
    error = undefined;
    const timer = setTimeout(() => {
      void live.files(row.id, term || (directory === '' ? '' : directory + '/'), 200, repository?.name).then((answer) => {
        if (!current || folder !== directory || query.trim() !== term || revision !== refresh) return;
        if (answer.ok) list = { paths: term === '' ? answer.paths.filter((path) => parentPath(path.path) === directory) : answer.paths, more: answer.more };
        else error = answer.words;
      });
    }, term === '' ? 0 : 120);
    return () => { current = false; clearTimeout(timer); };
  });

  $effect(() => {
    const active = following;
    if (active === undefined) return;
    if (!canFollow || root !== active || live.linked !== true || run === undefined) return pauseFollow();
    const latest = latestFile(run.entries, active, followed, run.row.program);
    if (latest === undefined) return;
    followed = latest.seq;
    const request = ++followRequest;
    const requestedWorktree = worktree;
    void read(latest.path).then((result) => {
      if (request !== followRequest || following !== active || !canFollow || root !== active || live.linked !== true || requestedWorktree !== worktree || result.state !== 'ready') return;
      fileRequest += 1;
      line = undefined;
      selected = latest.path;
      fileWorktree = requestedWorktree;
      file = result;
    });
  });
</script>

<section class="workspace-files" aria-label="Workspace files">
  {#if selected !== undefined || canFollow || canSearch}
    <div class="file-actions">
      {#if selected !== undefined}<Button label="Back to files" icon="arrow-left" onclick={closeFile} />{/if}
      {#if canSearch && selected === undefined}
        <Button label={searching ? 'Return to file names' : 'Search workspace text'} icon="text-search" pressed={searching}
          onclick={() => { pauseFollow(); searching = !searching; }} />
      {/if}
      {#if canFollow}
        <button class="follow" type="button" bind:this={followButton} aria-pressed={following !== undefined} disabled={live.linked !== true} onclick={toggleFollow}>Follow {programName(row.program)}</button>
        {#if canJump && following === undefined}
          <button class="follow" type="button" disabled={live.linked !== true} onclick={() => beginFollow(true)}>Jump to live</button>
        {/if}
      {/if}
    </div>
  {/if}
  {#if selected !== undefined}
    {#key selected}
      {@const path = selected}
      {#if onContext !== undefined && fileWorktree === worktree && file.state === 'ready' && file.truncated !== true && file.text !== undefined}
        <FileContextRange text={file.text} {path} thread={row.id} {worktree} {onContext} />
      {/if}
      <FileSurface {project} {path} {line} {file} sourceOnly listing={() => ({ state: 'gone' })} onopen={(next) => { void open(next); }} onnavigate={navigate} onretry={() => { void open(path, line); }} />
    {/key}
  {:else if searching}
    {#key worktree}<ProjectSearch {live} thread={row.id} folder={worktree} repository={repository ?? primary} bind:query={contentQuery}
      onOpen={(hit) => { void open(hit.path, hit.line); }} />{/key}
  {:else}
    <FilesSurface bind:this={surface} {project} {query} onquery={(value) => { pauseFollow(); query = value; }} onrefresh={() => { refresh += 1; }}
      loading={list === undefined && error === undefined} listed={list !== undefined} {error} onretry={() => { refresh += 1; }}
      more={list?.more ?? false} noMatch={list !== undefined && list.paths.length === 0 && query.trim() !== ''}>
      {#snippet tree()}
        {#if folder !== ''}<button type="button" class="entry" onclick={() => navigate(parentPath(folder))}>Parent folder</button>{/if}
        {#each list?.paths ?? [] as path (path.path)}
          <button type="button" class="entry" onclick={() => { if (path.folder) navigate(path.path); else void open(path.path); }}>
            {query.trim() === '' ? baseName(path.path) : path.path}{path.folder ? '/' : ''}
          </button>
        {/each}
        {#if list !== undefined && list.paths.length === 0 && query.trim() === ''}<p class="empty">No files in this folder.</p>{/if}
      {/snippet}
    </FilesSurface>
  {/if}
</section>

<style>
  .workspace-files {
    display: flex;
    flex-direction: column;
    block-size: 100%;
    min-inline-size: 0;
    min-block-size: 0;
  }

  .entry {
    display: block;
    flex: none;
    inline-size: 100%;
    padding: var(--space-2) var(--space-3);
    border: 0;
    background: none;
    color: var(--text);
    font: inherit;
    overflow-wrap: anywhere;
    text-align: start;
  }

  .entry:hover {
    background: var(--surface-hover);
  }

  .entry:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: calc(var(--border-focus) * -1);
  }

  .file-actions,
  .empty {
    padding-inline: var(--space-3);
  }

  .empty {
    color: var(--code-quiet-text);
  }

  .file-actions {
    display: flex;
    flex: none;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .follow {
    min-block-size: var(--code-control-dense);
    padding-inline: var(--space-2);
    border: 0;
    border-radius: var(--radius-md);
    background: none;
    color: var(--code-quiet-text);
    font: inherit;
  }

  .follow:hover:not(:disabled),
  .follow[aria-pressed='true'] {
    background: var(--surface-hover);
    color: var(--text);
  }

  .follow:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: calc(var(--border-focus) * -1);
  }

  .follow:disabled {
    opacity: var(--opacity-disabled);
  }
</style>
