<script lang="ts">
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import type { RunRow } from '$lib/agent-threads/live/run';
  import type { AddDraftContext } from '../../composer/context/context';
  import type { RestoreStatus } from '../../git/dialogs/FileRestore.svelte';
  import ThreadChanges from '../../git/changes/ThreadChanges.svelte';
  import ThreadFiles from './files/ThreadFiles.svelte';
  import RepositoryPicker from './RepositoryPicker.svelte';
  import RepositoryStatus from './RepositoryStatus.svelte';

  interface Props {
    live: LiveThreads;
    thread: string;
    row: RunRow | undefined;
    file: boolean;
    fileRow: RunRow | undefined;
    reviewEnd?: number | undefined;
    onContext: AddDraftContext;
    restoreFor: (worktree: string | undefined) => RestoreStatus | undefined;
    onRestore: (worktree: string, status: RestoreStatus) => void;
  }

  const { live, thread, row, file, fileRow, reviewEnd, onContext, restoreFor, onRestore }: Props = $props();
  let files = $state<ThreadFiles>();
  const registeredFolder = $derived(row?.workspace?.kind === 'worktree' && row.lineage == null ? row.folder : undefined);

  /** Moves focus to the file search of the shown repository (dev's go-to-file key). */
  export function focusSearch(): void {
    files?.focusSearch();
  }
</script>

<RepositoryPicker {live} {thread} {registeredFolder}>
  {#snippet header(selected, primary)}
    {@const current = selected ?? primary}
    {#if !file && current !== undefined}
      {#key current.folder}
        <RepositoryStatus {live} {thread} repository={current.name} />
      {/key}
    {/if}
  {/snippet}
  {#snippet children(selected, primary)}
    {#if file && fileRow !== undefined}
      <ThreadFiles bind:this={files} {live} row={fileRow} repository={selected} {primary} {onContext} />
    {:else}
      {@const worktree = selected?.folder ?? row?.workspace?.top}
      <ThreadChanges {live} {thread} {worktree} repository={selected?.name} {reviewEnd} {onContext} restoreStatus={restoreFor(worktree)} {onRestore} />
    {/if}
  {/snippet}
</RepositoryPicker>
