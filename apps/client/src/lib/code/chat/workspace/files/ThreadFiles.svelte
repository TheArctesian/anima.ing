<script lang="ts">
  import type { FoundFile } from '$lib/agent-threads/live/files';
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import type { RunRow } from '$lib/agent-threads/live/run';
  import type { AddDraftContext } from '../../../composer/context/context';
  import Button from '../../../kit/IconButton.svelte';
  import FileContextRange from './FileContextRange.svelte';
  import { parentPath } from '../../../panel/files/crumbs';
  import FileSurface from '../../../panel/files/FileSurface.svelte';
  import FilesSurface from '../../../panel/files/FilesSurface.svelte';
  import { baseName, type FileRead } from '../../../panel/files/kinds';

  const { live, row, onContext }: { live: LiveThreads; row: RunRow; onContext?: AddDraftContext } = $props();
  const worktree = $derived(row.workspace?.top ?? row.folder);
  const project = $derived(baseName(row.folder) || 'Workspace');
  let folder = $state('');
  let query = $state('');
  let selected = $state<string>();
  let file = $state<FileRead>({ state: 'loading' });
  let fileRoot = $state<string>();
  let list = $state<{ paths: readonly FoundFile[]; more: boolean }>();
  let error = $state<string>();
  let refresh = $state(0);
  let reread = $state(0);

  function navigate(path: string): void {
    folder = path;
    selected = undefined;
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
      void live.files(row.id, term || (directory === '' ? '' : directory + '/'), 200).then((answer) => {
        if (!current || folder !== directory || query.trim() !== term || revision !== refresh) return;
        if (answer.ok) list = { paths: term === '' ? answer.paths.filter((path) => parentPath(path.path) === directory) : answer.paths, more: answer.more };
        else error = answer.words;
      });
    }, term === '' ? 0 : 120);
    return () => { current = false; clearTimeout(timer); };
  });

  $effect(() => {
    const path = selected;
    const revision = reread;
    const root = worktree;
    if (path === undefined) return;
    let current = true;
    file = { state: 'loading' };
    void live.call({ call: 'workspace_file', thread: row.id, path }).then((answer) => {
      if (!current || selected !== path || revision !== reread || root !== worktree) return;
      const result = answer.ok && answer.outcome.outcome === 'workspace_file' ? answer.outcome.result : undefined;
      fileRoot = root;
      if (result?.result === 'text') file = { state: 'ready', text: result.text, truncated: result.truncated };
      else file = { state: 'failed', failure: result?.result === 'not_text' ? 'binary_file' : 'operation_failed' };
    });
    return () => { current = false; };
  });
</script>

<section class="workspace-files" aria-label="Workspace files">
  {#if selected !== undefined}
    <div class="back"><Button label="Back to files" icon="arrow-left" onclick={() => { selected = undefined; }} /></div>
    {#key selected}
      {#if onContext !== undefined && fileRoot === worktree && file.state === 'ready' && file.truncated !== true && file.text !== undefined}
        <FileContextRange text={file.text} path={selected} thread={row.id} {worktree} {onContext} />
      {/if}
      <FileSurface {project} path={selected} {file} sourceOnly listing={() => ({ state: 'gone' })} onopen={(path) => { selected = path; }} onnavigate={navigate} onretry={() => { reread += 1; }} />
    {/key}
  {:else}
    <FilesSurface {project} {query} onquery={(value) => { query = value; }} onrefresh={() => { refresh += 1; }}
      loading={list === undefined && error === undefined} listed={list !== undefined} {error} onretry={() => { refresh += 1; }}
      more={list?.more ?? false} noMatch={list !== undefined && list.paths.length === 0 && query.trim() !== ''}>
      {#snippet tree()}
        {#if folder !== ''}<button type="button" class="entry" onclick={() => navigate(parentPath(folder))}>Parent folder</button>{/if}
        {#each list?.paths ?? [] as path (path.path)}
          <button type="button" class="entry" onclick={() => { if (path.folder) navigate(path.path); else selected = path.path; }}>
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

  .back,
  .empty {
    padding-inline: var(--space-3);
  }

  .empty {
    color: var(--code-quiet-text);
  }
</style>
