<script lang="ts">
  import { tick, type Snippet } from 'svelte';
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import type { RunRow } from '$lib/agent-threads/live/run';
  import type { DetailsShown } from '../../aside/shown.svelte';
  import type { AddDraftContext } from '../../composer/context/context';
  import type { ContextSource, ContextSources } from '../../composer/context/sources';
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
    sidePane?: Snippet | undefined;
    previewPane?: Snippet | undefined;
    onPreview?: ((thread: string) => void) | undefined;
    onSwitchWorkspace?: (() => void) | undefined;
    onContext: AddDraftContext;
    find: ThreadSearch;
    header: Snippet<[Snippet | undefined]>;
    notice: Snippet;
    composer: Snippet<[ContextSources]>;
    children: Snippet;
  }

  let { live, thread, detailed, details, related = [], onRelated, mac, changes = $bindable(), files = $bindable(), fileRow, onDetails, sidePane, previewPane, onPreview, onSwitchWorkspace, onContext, find, header: band, notice, composer: compose, children }: Props = $props();
  const finding = $derived(find.shown(thread));
  const available = $derived(live !== null && thread !== null);
  const canReadFiles = $derived(available && fileRow?.id === thread && fileRow.previewFiles === true && fileRow.lineage == null);
  const showFiles = $derived(canReadFiles && files);
  const showChanges = $derived(available && changes);
  const row = $derived(thread === null ? undefined : live?.threads.get(thread)?.row);
  const terminalThread = $derived(row?.localTerminalCapable === true && row.lineage == null && row.workspace?.kind === 'worktree' ? row.id : null);
  const showPreview = $derived(terminalThread !== null && previewPane !== undefined);
  const open = $derived(sidePane !== undefined || showPreview || showChanges || showFiles);
  let drawerFor = $state<string | null>(null);
  const terminalOn = $derived(terminalThread !== null && drawerFor === terminalThread);
  let column = $state<ChatColumn>();
  const destinations = $derived<readonly ContextSource[]>([
    ...(canReadFiles ? ['files'] as const : []),
    ...(row?.workspace?.kind === 'worktree' && row.lineage == null ? ['changes'] as const : []),
    ...(terminalThread === null ? [] : ['terminal'] as const),
  ]);

  async function showContext(source: ContextSource): Promise<void> {
    if (!destinations.includes(source)) return;
    const owner = thread;
    if (finding) find.close(false);
    if (source === 'terminal') drawerFor = terminalThread;
    else {
      onSwitchWorkspace?.();
      files = source === 'files';
      changes = source === 'changes';
    }
    await tick();
    if (thread === owner) column?.focusContext(source === 'terminal' ? 'terminal' : 'workspace');
  }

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
    {#if canReadFiles}<IconButton label="Toggle files" icon="folder" pressed={showFiles} onclick={() => { onSwitchWorkspace?.(); files = !files; changes = false; }} />{/if}
    {#if terminalThread !== null && onPreview !== undefined}
      <IconButton label="Toggle local preview" icon="globe" pressed={showPreview} onclick={() => { if (terminalThread !== null) onPreview?.(terminalThread); }} />
    {/if}
    <PanelToggles {parts} panelLabel="Toggle changes" open={{ details: !finding && !open && detailed !== undefined && details.open(detailed.id), terminal: terminalOn, panel: showChanges }}
    keys={{ details: mac ? '⇧⌘B' : 'Ctrl+Shift+B' }} ontoggle={(part) => { if (part === 'panel') { onSwitchWorkspace?.(); changes = !changes; files = false; } else if (part === 'terminal') drawerFor = terminalOn ? null : terminalThread; else onDetails(); }} /></span>
{/snippet}

{#snippet diff()}
  {#if sidePane !== undefined}
    {@render sidePane()}
  {:else if showPreview && previewPane !== undefined}
    {#key terminalThread}{@render previewPane()}{/key}
  {:else if live !== null && thread !== null}
    {#key thread}
      {#if showFiles && fileRow !== undefined}<ThreadFiles {live} row={fileRow} {onContext} />
      {:else}<ThreadChanges {live} {thread} worktree={row?.workspace?.top} {onContext} />{/if}
    {/key}
  {/if}
{/snippet}

{#snippet drawer()}
  {#if terminalThread !== null}
    {#key terminalThread}<LocalTerminalDrawer thread={terminalThread} calls={terminalCalls} worktree={row?.workspace?.top} {onContext} />{/key}
  {/if}
{/snippet}

<ChatColumn bind:this={column} {notice} {children} terminal={terminalOn ? drawer : undefined} room={finding || open || detailed === undefined ? 0 : details.room} changes={open ? diff : undefined}>
  {#snippet composer()}{@render compose({ offered: destinations, open: (source) => void showContext(source) })}{/snippet}
  {#snippet header()}{@render band(parts.length > 0 || thread !== null ? toggles : undefined)}{/snippet}
  {#snippet aside()}{#if finding}<ThreadFind root={find.root} onClose={() => find.close()} bind:this={find.field} />{:else if !open && detailed !== undefined}<ThreadAside {live} row={detailed} shown={details} {related} onOpen={onRelated} />{/if}{/snippet}
</ChatColumn>

<style>
  .panels { display: flex; align-items: center; }
</style>
