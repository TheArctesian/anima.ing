<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import type { RunRow } from '$lib/agent-threads/live/run';
  import type { DetailsShown } from '../../aside/shown.svelte';
  import type { AddDraftContext } from '../../composer/context/context';
  import ThreadAside from '../../aside/ThreadAside.svelte';
  import type { Related } from '../../details/model';
  import ThreadChanges from '../../git/changes/ThreadChanges.svelte';
  import { TerminalCalls } from '../../panel/terminal/local/calls';
  import LocalTerminalDrawer from '../../panel/terminal/local/LocalTerminalDrawer.svelte';
  import PanelToggles from '../../panel/PanelToggles.svelte';
  import ChatColumn from '../ChatColumn.svelte';
  import IconButton from '../../kit/IconButton.svelte';
  import ThreadFiles from './files/ThreadFiles.svelte';
  import Tooltip from '../../kit/Tooltip.svelte';
  import ThreadFind from '../find/ThreadFind.svelte';
  import type { ThreadSearch } from '../find/shown.svelte';

  interface Props {
    live: LiveThreads | null;
    thread: string | null;
    detailed: RunRow | undefined;
    details: DetailsShown;
    related?: readonly Related[];
    onRelated?: ((row: Related, other: boolean) => void) | undefined;
    mac: boolean;
    changes: boolean;
    files: boolean;
    fileRow: RunRow | undefined;
    onDetails: () => void;
    find: ThreadSearch;
    onContext?: AddDraftContext | undefined;
    header: Snippet<[Snippet | undefined]>;
    notice: Snippet;
    composer: Snippet;
    children: Snippet;
  }

  let { live, thread, detailed, details, related = [], onRelated, mac, changes = $bindable(), files = $bindable(), fileRow, onDetails, find, onContext, header: band, notice, composer, children }: Props = $props();
  const finding = $derived(find.shown(thread));
  const available = $derived(live !== null && thread !== null);
  const canReadFiles = $derived(available && fileRow?.id === thread && fileRow.previewFiles === true && fileRow.lineage == null);
  const showFiles = $derived(canReadFiles && files);
  const showChanges = $derived(available && changes);
  const open = $derived(showChanges || showFiles);
  const row = $derived(thread === null ? undefined : live?.threads.get(thread)?.row);
  const terminalThread = $derived(row?.localTerminalCapable === true && row.lineage == null && row.workspace?.kind === 'worktree' ? row.id : null);
  let drawerFor = $state<string | null>(null);
  const terminalOn = $derived(terminalThread !== null && drawerFor === terminalThread);
  const terminalCalls = new TerminalCalls((terminal) => live?.call({ call: 'local_terminal', terminal }) ?? Promise.resolve({ ok: false, words: 'The thread runner did not answer.' }));

  $effect(() => {
    if (drawerFor !== terminalThread) drawerFor = null;
  });
  const parts = $derived([
    ...(detailed === undefined ? [] : ['details'] as const),
    ...(terminalThread === null ? [] : ['terminal'] as const),
    ...(available ? ['panel'] as const : []),
  ]);
</script>

{#snippet toggles()}
  <span data-details-toggle class="panels">
    {#if thread !== null}
      <Tooltip text={mac ? 'Find in thread (⌘F)' : 'Find in thread (Ctrl+F)'} side="below">
        <IconButton label="Find in thread" icon="text-search" pressed={finding} onclick={() => { if (thread !== null) void find.open(thread, document.activeElement); }} />
      </Tooltip>
    {/if}
    {#if canReadFiles}<IconButton label="Toggle files" icon="folder" pressed={showFiles} onclick={() => { files = !files; changes = false; }} />{/if}
    <PanelToggles {parts} panelLabel="Toggle changes" open={{ details: !finding && !open && detailed !== undefined && details.open(detailed.id), terminal: terminalOn, panel: showChanges }}
    keys={{ details: mac ? '⇧⌘B' : 'Ctrl+Shift+B' }} ontoggle={(part) => { if (part === 'panel') { changes = !changes; files = false; } else if (part === 'terminal') drawerFor = terminalOn ? null : terminalThread; else onDetails(); }} /></span>
{/snippet}

{#snippet diff()}
  {#if live !== null && thread !== null}
    {#key thread}
      {#if showFiles && fileRow !== undefined}<ThreadFiles {live} row={fileRow} {...(onContext === undefined ? {} : { onContext })} />
      {:else}<ThreadChanges {live} {thread} worktree={row?.workspace?.top} {onContext} />{/if}
    {/key}
  {/if}
{/snippet}

{#snippet drawer()}
  {#if terminalThread !== null}
    {#key terminalThread}<LocalTerminalDrawer thread={terminalThread} calls={terminalCalls} worktree={row?.workspace?.top} {onContext} />{/key}
  {/if}
{/snippet}

<ChatColumn {notice} {composer} {children} terminal={terminalOn ? drawer : undefined} room={finding || open || detailed === undefined ? 0 : details.room} changes={open ? diff : undefined}>
  {#snippet header()}{@render band(parts.length > 0 || thread !== null ? toggles : undefined)}{/snippet}
  {#snippet aside()}{#if finding}<ThreadFind root={find.root} onClose={() => find.close()} bind:this={find.field} />{:else if !open && detailed !== undefined}<ThreadAside {live} row={detailed} shown={details} {related} onOpen={onRelated} />{/if}{/snippet}
</ChatColumn>

<style>
  .panels { display: flex; align-items: center; }
</style>
