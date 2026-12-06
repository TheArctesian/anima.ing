<script lang="ts">
  import Select from '$lib/forms/input/Select.svelte';
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import type { RunRow } from '$lib/agent-threads/live/run';
  import type { WorkspaceRepository } from '$lib/agent-threads/workspace/repositories';
  import type { AddDraftContext } from '../../composer/context/context';
  import ThreadChanges from '../../git/changes/ThreadChanges.svelte';
  import ThreadFiles from './files/ThreadFiles.svelte';

  interface Props {
    live: LiveThreads;
    thread: string;
    row: RunRow | undefined;
    file: boolean;
    fileRow: RunRow | undefined;
    onContext: AddDraftContext;
  }

  const { live, thread, row, file, fileRow, onContext }: Props = $props();
  const picker = $props.id();
  let repositories = $state.raw<readonly WorkspaceRepository[]>([]);
  let remembered = $state<string>();
  const registeredFolder = $derived(row?.workspace?.kind === 'worktree' && row.lineage == null ? row.folder : undefined);
  const primary = $derived(repositories.find((entry) => entry.folder === registeredFolder));
  const current = $derived(repositories.find((entry) => entry.name === remembered) ?? primary);
  const selected = $derived(primary !== undefined && current !== primary ? current : undefined);

  $effect(() => {
    const folder = registeredFolder;
    if (folder === undefined) {
      repositories = [];
      return;
    }
    if (live.linked !== true) return;
    let fresh = true;
    void live.call({ call: 'workspace_repository', thread, read: 'list' }).then((answer) => {
      if (!fresh) return;
      repositories = answer.ok && answer.outcome.outcome === 'workspace_repositories' &&
        answer.outcome.repositories.some((entry) => entry.folder === folder) ? answer.outcome.repositories : [];
    });
    return () => { fresh = false; };
  });
</script>

<div class="repository-workspace">
  {#if primary !== undefined && repositories.length > 1}
    <div class="repository-picker">
      <label for={picker}>Repository</label>
      <Select id={picker} value={current?.name} onchange={(event) => { remembered = event.currentTarget.value; }}>
        {#each repositories as entry (entry.name)}
          <option value={entry.name}>{entry.name}</option>
        {/each}
      </Select>
    </div>
  {/if}
  <div class="repository-panel">
    {#key selected?.folder}
      {#if file && fileRow !== undefined}
        <ThreadFiles {live} row={fileRow} repository={selected} {primary} {onContext} />
      {:else}
        <ThreadChanges {live} {thread} worktree={selected?.folder ?? row?.workspace?.top} repository={selected?.name} {onContext} />
      {/if}
    {/key}
  </div>
</div>

<style>
  .repository-workspace { display: flex; flex-direction: column; flex: 1; min-block-size: 0; min-inline-size: 0; }
  .repository-panel { flex: 1; min-block-size: 0; min-inline-size: 0; }
  .repository-picker { display: flex; align-items: center; gap: var(--space-2); padding: var(--space-2) var(--space-3); font-size: var(--code-text-meta); }
</style>
