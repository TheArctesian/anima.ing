<script lang="ts">
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import type { RunRow } from '$lib/agent-threads/live/run';
  import type { AddDraftContext } from '../../composer/context/context';
  import ThreadChanges from '../../git/changes/ThreadChanges.svelte';
  import ThreadFiles from './files/ThreadFiles.svelte';
  import RepositoryPicker from './RepositoryPicker.svelte';

  interface Props {
    live: LiveThreads;
    thread: string;
    row: RunRow | undefined;
    file: boolean;
    fileRow: RunRow | undefined;
    onContext: AddDraftContext;
  }

  const { live, thread, row, file, fileRow, onContext }: Props = $props();
  const registeredFolder = $derived(row?.workspace?.kind === 'worktree' && row.lineage == null ? row.folder : undefined);
</script>

<RepositoryPicker {live} {thread} {registeredFolder}>
  {#snippet children(selected, primary)}
    {#if file && fileRow !== undefined}
      <ThreadFiles {live} row={fileRow} repository={selected} {primary} {onContext} />
    {:else}
      <ThreadChanges {live} {thread} worktree={selected?.folder ?? row?.workspace?.top} repository={selected?.name} {onContext} />
    {/if}
  {/snippet}
</RepositoryPicker>
