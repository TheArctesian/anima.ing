<script lang="ts">
  import { tick, type Snippet } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import type { RunRow } from '$lib/agent-threads/live/run';
  import type { DetailsShown } from '../../aside/shown.svelte';
  import type { AddDraftContext } from '../../composer/context/context';
  import type { ContextSource, ContextSources } from '../../composer/context/sources';
  import ThreadAside from '../../aside/ThreadAside.svelte';
  import type { Related, Server } from '../../details/model';
  import { TerminalCalls } from '../../panel/terminal/local/calls';
  import WorkspaceTerminal, { type TerminalLayout } from '../../panel/terminal/local/WorkspaceTerminal.svelte';
  import PanelToggles from '../../panel/PanelToggles.svelte';
  import ChatColumn from '../ChatColumn.svelte';
  import IconButton from '../../kit/IconButton.svelte';
  import { offeredTabs, shownTab, type PanelTab } from './panel-tabs';
  import type { WorkspaceKey } from './shortcuts';
  import WorkspacePanel from './WorkspacePanel.svelte';
  import type { RestoreStatus } from '../../git/dialogs/FileRestore.svelte';
  import RepositoryWorkspace from './RepositoryWorkspace.svelte';
  import RepositoryPicker from './RepositoryPicker.svelte';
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
    /** The tab of the right panel that is asked for; none when the panel is closed. */
    panel: PanelTab | null;
    fileRow: RunRow | undefined;
    onDetails: () => void;
    sidePane?: Snippet<[ContextSources]> | undefined;
    sideThread?: string | undefined;
    reviewingTurn?: { thread: string; completion: number } | undefined;
    previewPane?: Snippet | undefined;
    onPreview?: ((thread: string, port?: string) => void) | undefined;
    servers?: readonly Server[];
    onOpenServer?: ((server: Server) => void) | undefined;
    onSwitchWorkspace?: (() => void) | undefined;
    onContext: AddDraftContext;
    onSideContext?: ((child: string, ...args: Parameters<AddDraftContext>) => boolean) | undefined;
    find: ThreadSearch;
    header: Snippet<[Snippet | undefined]>;
    notice: Snippet;
    composer: Snippet<[ContextSources]>;
    children: Snippet;
  }

  let { live, thread, detailed, details, related = [], onRelated, mac, panel = $bindable(), fileRow, onDetails, sidePane, sideThread, reviewingTurn, previewPane, onPreview, servers = [], onOpenServer, onSwitchWorkspace, onContext, onSideContext, find, header: band, notice, composer: compose, children }: Props = $props();
  const finding = $derived(find.shown(thread));
  const available = $derived(live !== null && thread !== null);
  const canReadFiles = $derived(available && fileRow?.id === thread && fileRow.previewFiles === true && fileRow.lineage == null);
  const row = $derived(thread === null ? undefined : live?.threads.get(thread)?.row);
  const terminalThread = $derived(row?.localTerminalCapable === true && row.lineage == null && row.workspace?.kind === 'worktree' ? row.id : null);
  const tabs = $derived(offeredTabs({ changes: available, files: canReadFiles, terminal: terminalThread !== null, browser: terminalThread !== null && onPreview !== undefined }));
  const shown = $derived(shownTab(panel, tabs));
  const open = $derived(sidePane !== undefined || shown !== null);
  let panelWidth = $state<number>();
  let terminalFor = $state<string | null>(null);
  let drawerFor = $state<string | null>(null);
  let terminalTarget = $state<string>();
  const restoreStatuses = $state<Partial<Record<string, RestoreStatus>>>({});
  const terminalChoices: Partial<Record<string, TerminalLayout>> = {};
  const terminalRepositories: Partial<Record<string, { repository?: string | undefined }>> = {};
  let sideChoice = $state<{ child: string; source: 'files' | 'changes' }>();
  let sidePicker = $state<HTMLElement>();
  let sideContent = $state<HTMLDivElement>();
  /** The drawer under the composer: only while a Side Chat takes the panel (its context needs the terminal beside it). */
  const drawerOn = $derived(sidePane !== undefined && terminalThread !== null && drawerFor === terminalThread);
  const terminalOn = $derived(drawerOn || shown === 'terminal');
  let column = $state<ChatColumn>();
  let workspaceFiles = $state<RepositoryWorkspace>();
  const destinations = $derived<readonly ContextSource[]>([
    ...(canReadFiles ? ['files'] as const : []),
    ...(row?.workspace?.kind === 'worktree' && row.lineage == null ? ['changes'] as const : []),
    ...(terminalThread === null ? [] : ['terminal'] as const),
  ]);

  const picking = $derived(sideChoice !== undefined && sideChoice.child === sideThread && destinations.includes(sideChoice.source) ? sideChoice : undefined);

  /** Puts the source where it shows: the panel's tab, the Side Chat's picker, or the drawer beside a Side Chat. */
  function place(source: ContextSource, recipient: string | undefined): void {
    if (source === 'terminal' && sidePane !== undefined) {
      terminalTarget = recipient;
      drawerFor = terminalThread;
    } else if (recipient !== undefined && source !== 'terminal') {
      sideChoice = { child: recipient, source };
    } else {
      choose(source);
    }
  }

  async function showContext(source: ContextSource, recipient?: string): Promise<void> {
    if (!destinations.includes(source)) return;
    if (recipient !== undefined && recipient !== sideThread) return;
    const owner = thread;
    if (finding) find.close(false);
    place(source, recipient);
    await tick();
    if (thread !== owner) return;
    if (source !== 'terminal' && recipient !== undefined) sidePicker?.focus();
    else column?.focusContext(source === 'terminal' && drawerOn ? 'terminal' : 'workspace');
  }

  async function focusFiles(target: EventTarget | null): Promise<void> {
    const owner = thread;
    const beside = target instanceof Node && sideContent?.contains(target) === true ? sideThread : undefined;
    await showContext('files', beside);
    if (thread === owner && (beside === undefined || sideThread === beside)) workspaceFiles?.focusSearch();
  }

  /** Shows `tab`; the Browser tab asks the page to start its preview first. */
  function choose(tab: PanelTab): void {
    if (tab === 'browser' && (previewPane === undefined || sidePane !== undefined)) {
      if (terminalThread !== null) onPreview?.(terminalThread);
      return;
    }
    onSwitchWorkspace?.();
    if (tab === 'terminal') terminalFor = terminalThread;
    panel = tab;
  }

  /** The header's toggle of a tab: it shows the tab, or closes the panel when that tab shows. */
  function flip(tab: PanelTab): void {
    if (shown === tab) panel = null;
    else choose(tab);
  }

  function toggle(part: 'panel' | 'terminal' | 'details'): void {
    if (part === 'panel') {
      flip('changes');
    } else if (part === 'terminal' && sidePane === undefined) {
      flip('terminal');
    } else if (part === 'terminal') {
      terminalTarget = undefined;
      drawerFor = drawerOn ? null : terminalThread;
    } else {
      onDetails();
    }
  }

  export function key(command: WorkspaceKey, target: EventTarget | null): boolean {
    switch (command) {
      case 'filePicker.toggle':
        if (!canReadFiles) return false;
        void focusFiles(target);
        return true;
      case 'diff.toggle':
        if (!available) return false;
        toggle('panel');
        return true;
      case 'terminal.toggle':
        if (terminalThread === null) return false;
        toggle('terminal');
        return true;
      case 'preview.toggle':
        if (terminalThread === null || onPreview === undefined) return false;
        if (shown === 'browser') panel = null;
        else choose('browser');
        return true;
    }
  }

  function closeSidePicker(): void {
    sideChoice = undefined;
    sideContent?.querySelector<HTMLButtonElement>('button[aria-label="Add to message"]')?.focus();
  }

  function addTerminalContext(...args: Parameters<AddDraftContext>): boolean {
    if (terminalTarget === undefined) return onContext(...args);
    return terminalTarget === sideThread && onSideContext?.(terminalTarget, ...args) === true;
  }

  function previewTerminalPort(owner: string, port: string): void {
    if (owner !== terminalThread || !terminalOn) return;
    terminalTarget = undefined;
    onPreview?.(owner, port);
  }

  $effect(() => {
    const selected = reviewingTurn;
    if (selected === undefined || selected.thread !== thread || shown !== 'changes') return;
    void tick().then(() => {
      if (selected === reviewingTurn && selected.thread === thread && shown === 'changes') column?.focusContext('workspace');
    });
  });

  const terminalCalls = new TerminalCalls((terminal) => live?.call({ call: 'local_terminal', terminal }) ?? Promise.resolve({ ok: false, words: 'The thread runner did not answer.' }));

  function terminalChoice(owner: string, root: string | undefined) {
    const key = JSON.stringify([owner, root]);
    return terminalChoices[key] ??= {};
  }

  $effect(() => {
    if (drawerFor !== terminalThread || (sidePane === undefined && drawerFor !== null)) {
      drawerFor = null;
      terminalTarget = undefined;
    }
  });

  $effect(() => {
    if (panel === 'terminal' && terminalFor !== terminalThread) panel = null;
  });

  // Focus goes back to what opened the panel when it closes and focus has nowhere to stand (a key closed it).
  let opener: HTMLElement | null = null;
  let wasOpen = false;
  $effect(() => {
    const now = shown !== null;
    if (now && !wasOpen) opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    if (!now && wasOpen) {
      const target = opener;
      opener = null;
      void tick().then(() => { if (document.activeElement === document.body && target?.isConnected === true) target.focus(); });
    }
    wasOpen = now;
  });

  $effect(() => {
    if (sideChoice !== undefined && sideChoice.child !== sideThread) sideChoice = undefined;
    if (terminalTarget !== undefined && terminalTarget !== sideThread) drawerFor = null;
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
    {#if canReadFiles}<IconButton label="Toggle files" icon="folder" pressed={shown === 'files'} onclick={() => flip('files')} />{/if}
    {#if terminalThread !== null && onPreview !== undefined}
      <IconButton label="Toggle local preview" icon="globe" pressed={shown === 'browser' || (sidePane !== undefined && previewPane !== undefined)} onclick={() => flip('browser')} />
    {/if}
    <PanelToggles {parts} panelLabel="Toggle changes" open={{ details: !finding && !open && detailed !== undefined && details.open(detailed.id), terminal: terminalOn, panel: shown === 'changes' }}
    keys={{ details: mac ? '⇧⌘B' : 'Ctrl+Shift+B' }} ontoggle={toggle} /></span>
{/snippet}

{#snippet fileOrChange(file: boolean, add: AddDraftContext, completion?: number)}
  {#if live !== null && thread !== null}
    {#key thread}
      {@const owner = thread}
      <RepositoryWorkspace bind:this={workspaceFiles} {live} {thread} {row} {file} {fileRow} reviewEnd={completion} onContext={add}
        restoreFor={(worktree) => restoreStatuses[JSON.stringify([owner, worktree])]}
        onRestore={(worktree, status) => { restoreStatuses[JSON.stringify([owner, worktree])] = status; }} />
    {/key}
  {/if}
{/snippet}

{#snippet diff()}
  {#if sidePane !== undefined}
    <div class="side-stack" class:picking={picking !== undefined} class:with-preview={previewPane !== undefined && picking === undefined}>
      {#if picking !== undefined}
        {@const choice = picking}
        <section class="side-picker" aria-label="Workspace context for Side Chat" tabindex="-1" bind:this={sidePicker}>
          <div class="side-actions">
            <span>{choice.source === 'files' ? 'File lines for Side Chat' : 'Changes for Side Chat'}</span>
            <FormButton size="sm" tone="ghost" onclick={closeSidePicker}>Done</FormButton>
          </div>
          {@render fileOrChange(choice.source === 'files', (...args) => picking === choice && onSideContext?.(choice.child, ...args) === true)}
        </section>
      {/if}
      {#if previewPane !== undefined && picking === undefined}
        <div class="side-content">{#key terminalThread}{@render previewPane()}{/key}</div>
      {/if}
      <div class="side-content" bind:this={sideContent}>
        {@render sidePane({ offered: destinations, open: (source) => {
          if (sideThread !== undefined) void showContext(source, sideThread);
        } })}
      </div>
    </div>
  {:else if shown !== null}
    {#key thread}<WorkspacePanel {tabs} active={shown} onselect={choose} onresize={(width) => (panelWidth = width)} {surface} />{/key}
  {/if}
{/snippet}

{#snippet surface(tab: PanelTab)}
  {#if tab === 'terminal'}
    <div class="terminal-tab">{@render drawer()}</div>
  {:else if tab === 'browser'}
    {@render previewPane?.()}
  {:else}
    {#key reviewingTurn}{@render fileOrChange(tab === 'files', onContext, reviewingTurn?.thread === thread ? reviewingTurn?.completion : undefined)}{/key}
  {/if}
{/snippet}

{#snippet drawer()}
  {#if terminalThread !== null && live !== null}
    {@const owner = terminalThread}
    {#key owner}
      <RepositoryPicker {live} thread={owner} registeredFolder={row?.folder} label="Terminal repository" remembered={terminalRepositories[owner] ??= {}}>
        {#snippet children(repository)}
          {@const root = repository?.folder ?? row?.workspace?.top}
          <WorkspaceTerminal thread={owner} calls={repository === undefined ? terminalCalls : terminalCalls.forRepository(repository.name)} worktree={root}
            onContext={addTerminalContext} sideDraft={terminalTarget === sideThread && terminalTarget !== undefined}
            onPreview={repository !== undefined || onPreview === undefined ? undefined : previewTerminalPort}
            remembered={terminalChoice(owner, root)} namedOnly={repository !== undefined} />
        {/snippet}
      </RepositoryPicker>
    {/key}
  {/if}
{/snippet}

<ChatColumn bind:this={column} {notice} {children} {panelWidth} terminal={drawerOn ? drawer : undefined} room={finding || open || detailed === undefined ? 0 : details.room} changes={open ? diff : undefined}>
  {#snippet composer()}{@render compose({ offered: destinations, open: (source) => void showContext(source) })}{/snippet}
  {#snippet header()}{@render band(parts.length > 0 || thread !== null ? toggles : undefined)}{/snippet}
  {#snippet aside()}{#if finding}<ThreadFind root={find.root} onClose={() => find.close()} bind:this={find.field} />{:else if !open && detailed !== undefined}<ThreadAside {live} row={detailed} shown={details} {related} onOpen={onRelated} {servers} {onOpenServer} />{/if}{/snippet}
</ChatColumn>

<style>
  .terminal-tab { display: flex; flex: 1; flex-direction: column; min-block-size: 0; }
  .panels { display: flex; align-items: center; }
  .side-stack { display: grid; min-block-size: 0; block-size: 100%; grid-template-rows: minmax(0, 1fr); }
  .side-stack.with-preview { grid-template-rows: minmax(12rem, 1fr) minmax(14rem, 1fr); overflow: auto; }
  .side-stack.picking { grid-template-rows: minmax(9rem, 2fr) minmax(14rem, 3fr); overflow: auto; }
  .side-content { display: flex; min-block-size: 0; min-inline-size: 0; }
  .side-picker { display: flex; flex-direction: column; min-block-size: 0; overflow: auto; border-block-end: var(--border-thin) solid var(--code-composer-line); }
  .side-actions { display: flex; justify-content: space-between; align-items: center; gap: var(--space-2); padding: var(--space-1) var(--space-3); font-size: var(--code-text-meta); }
</style>
