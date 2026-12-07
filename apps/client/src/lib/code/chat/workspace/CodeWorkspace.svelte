<script lang="ts">
  import { setContext, tick, type Snippet } from 'svelte';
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
  import type { RestoreStatus } from '../../git/dialogs/FileRestore.svelte';
  import RepositoryWorkspace from './RepositoryWorkspace.svelte';
  import RepositoryPicker from './RepositoryPicker.svelte';
  import { workspaceSupportsFiles, type WorkspaceKey } from './shortcuts';
  import Tooltip from '../../kit/Tooltip.svelte';
  import ThreadFind from '../find/ThreadFind.svelte';
  import type { ThreadSearch } from '../find/shown.svelte';
  import { TERMINAL_SCRIPT_CONTEXT, type TerminalScriptContext } from '../../panel/terminal/local/script-context';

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
    sidePane?: Snippet<[ContextSources]> | undefined;
    sideThread?: string | undefined;
    reviewingTurn?: { thread: string; completion: number } | undefined;
    previewPane?: Snippet | undefined;
    devicePane?: Snippet | undefined;
    onDevices?: (() => void) | undefined;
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

  let { live, thread, detailed, details, related = [], onRelated, mac, changes = $bindable(), files = $bindable(), fileRow, onDetails, sidePane, sideThread, reviewingTurn, previewPane, devicePane, onDevices, onPreview, servers = [], onOpenServer, onSwitchWorkspace, onContext, onSideContext, find, header: band, notice, composer: compose, children }: Props = $props();
  const finding = $derived(find.shown(thread));
  const available = $derived(live !== null && thread !== null);
  const canReadFiles = $derived(available && workspaceSupportsFiles(fileRow, thread));
  const showFiles = $derived(canReadFiles && files);
  const showChanges = $derived(available && changes);
  const row = $derived(thread === null ? undefined : live?.threads.get(thread)?.row);
  const terminalThread = $derived(row?.localTerminalCapable === true && row.lineage == null && row.workspace?.kind === 'worktree' ? row.id : null);
  const showPreview = $derived(terminalThread !== null && previewPane !== undefined);
  const open = $derived(sidePane !== undefined || devicePane !== undefined || showPreview || showChanges || showFiles);
  let drawerFor = $state<string | null>(null);
  let scriptOpening = $state.raw<{ thread: string; root: string; session: string }>();
  const scriptSession = $derived(scriptOpening !== undefined && scriptOpening.thread === terminalThread && scriptOpening.root === row?.workspace?.top ? scriptOpening.session : undefined);
  let terminalTarget = $state<string>();
  const restoreStatuses = $state<Partial<Record<string, RestoreStatus>>>({});
  const terminalChoices: Partial<Record<string, TerminalLayout>> = {};
  const terminalRepositories: Partial<Record<string, { repository?: string | undefined }>> = {};
  let terminalRepositoryPicker = $state<RepositoryPicker>();
  let sideChoice = $state<{ child: string; source: 'files' | 'changes' }>();
  let sidePicker = $state<HTMLElement>();
  let sideContent = $state<HTMLDivElement>();
  const terminalOn = $derived(terminalThread !== null && drawerFor === terminalThread);
  let column = $state<ChatColumn>();
  let repositoryWorkspace = $state<RepositoryWorkspace>();
  const destinations = $derived<readonly ContextSource[]>([
    ...(canReadFiles ? ['files'] as const : []),
    ...(row?.workspace?.kind === 'worktree' && row.lineage == null ? ['changes'] as const : []),
    ...(terminalThread === null ? [] : ['terminal'] as const),
  ]);

  const picking = $derived(sideChoice !== undefined && sideChoice.child === sideThread && destinations.includes(sideChoice.source) ? sideChoice : undefined);

  async function showContext(source: ContextSource, recipient?: string): Promise<void> {
    if (!destinations.includes(source)) return;
    if (recipient !== undefined && recipient !== sideThread) return;
    const owner = thread;
    if (finding) find.close(false);
    if (source === 'terminal') {
      terminalTarget = recipient;
      drawerFor = terminalThread;
    } else if (recipient !== undefined) {
      sideChoice = { child: recipient, source };
    } else {
      onSwitchWorkspace?.();
      files = source === 'files';
      changes = source === 'changes';
    }
    await tick();
    if (thread !== owner) return;
    if (source !== 'terminal' && recipient !== undefined) sidePicker?.focus();
    else column?.focusContext(source === 'terminal' ? 'terminal' : 'workspace');
  }

  function childAt(target: EventTarget | null): string | undefined {
    return target instanceof Node && (sideContent?.contains(target) === true || sidePicker?.contains(target) === true)
      ? sideThread : undefined;
  }

  async function focusFiles(child: string | undefined): Promise<void> {
    const owner = thread;
    await showContext('files', child);
    if (owner === thread && (child === undefined || child === sideThread)) await repositoryWorkspace?.focusFileSearch();
  }

  function toggle(part: 'panel' | 'terminal'): void {
    if (part === 'panel') {
      const next = !changes;
      onSwitchWorkspace?.();
      changes = next;
      files = false;
    } else {
      terminalTarget = undefined;
      scriptOpening = undefined;
      drawerFor = terminalOn ? null : terminalThread;
    }
  }

  export function key(command: WorkspaceKey, target: EventTarget | null): boolean {
    const child = childAt(target);
    switch (command) {
      case 'filePicker.toggle':
        if (!canReadFiles) return false;
        void focusFiles(child);
        return true;
      case 'diff.toggle':
        if (!available) return false;
        if (child === undefined) toggle('panel');
        else if (!destinations.includes('changes')) return false;
        else if (picking?.source === 'changes') closeSidePicker();
        else void showContext('changes', child);
        return true;
      case 'terminal.toggle':
        if (terminalThread === null) return false;
        if (terminalOn) toggle('terminal');
        else void showContext('terminal', child);
        return true;
      case 'preview.toggle':
        if (terminalThread === null || onPreview === undefined) return false;
        onPreview(terminalThread);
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
    onPreview?.(owner, port);
  }

  $effect(() => {
    const selected = reviewingTurn;
    if (selected === undefined || selected.thread !== thread || !showChanges) return;
    void tick().then(() => {
      if (selected === reviewingTurn && selected.thread === thread && showChanges) column?.focusContext('workspace');
    });
  });

  function openScriptTerminal(owner: string, root: string, session: string): void {
    if (owner !== terminalThread || root !== row?.folder || root !== row.workspace?.top) return;
    const remembered = terminalRepositories[owner];
    if (remembered !== undefined) remembered.repository = undefined;
    terminalRepositoryPicker?.usePrimary();
    terminalChoice(owner, root).history = true;
    terminalTarget = undefined;
    scriptOpening = { thread: owner, root, session };
    drawerFor = owner;
  }

  const terminalCalls = new TerminalCalls((terminal) => live?.call({ call: 'local_terminal', terminal }) ?? Promise.resolve({ ok: false, words: 'The thread runner did not answer.' }));
  setContext<TerminalScriptContext>(TERMINAL_SCRIPT_CONTEXT, { calls: terminalCalls, attach: openScriptTerminal });

  function terminalChoice(owner: string, root: string | undefined) {
    const key = JSON.stringify([owner, root]);
    return terminalChoices[key] ??= {};
  }

  $effect(() => {
    if (drawerFor !== terminalThread) {
      drawerFor = null;
      terminalTarget = undefined;
      scriptOpening = undefined;
    }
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
    {#if canReadFiles}<IconButton label="Toggle files" icon="folder" pressed={showFiles} onclick={() => { onSwitchWorkspace?.(); files = !files; changes = false; }} />{/if}
    {#if terminalThread !== null && onPreview !== undefined}
      <IconButton label="Toggle local preview" icon="globe" pressed={showPreview} onclick={() => { if (terminalThread !== null) onPreview?.(terminalThread); }} />
    {/if}
    {#if onDevices !== undefined}
      <IconButton label="Toggle test devices" icon="monitor" pressed={devicePane !== undefined} onclick={onDevices} />
    {/if}
    <PanelToggles {parts} panelLabel="Toggle changes" open={{ details: !finding && !open && detailed !== undefined && details.open(detailed.id), terminal: terminalOn, panel: showChanges }}
    keys={{ details: mac ? '⇧⌘B' : 'Ctrl+Shift+B' }} ontoggle={(part) => { if (part === 'details') onDetails(); else toggle(part); }} /></span>
{/snippet}

{#snippet fileOrChange(file: boolean, add: AddDraftContext, completion?: number)}
  {#if live !== null && thread !== null}
    {#key thread}
      {@const owner = thread}
      <RepositoryWorkspace bind:this={repositoryWorkspace} {live} {thread} {row} {file} {fileRow} reviewEnd={completion} onContext={add}
        restoreFor={(worktree) => restoreStatuses[JSON.stringify([owner, worktree])]}
        onRestore={(worktree, status) => { restoreStatuses[JSON.stringify([owner, worktree])] = status; }} />
    {/key}
  {/if}
{/snippet}

{#snippet diff()}
  {#if sidePane !== undefined || devicePane !== undefined || (showPreview && previewPane !== undefined)}
    <div class="side-stack" class:picking={sidePane !== undefined && picking !== undefined}
      class:with-device={sidePane !== undefined && devicePane !== undefined}
      class:with-preview={sidePane !== undefined && showPreview && picking === undefined}>
      {#if devicePane !== undefined}
        <div class="device-content">
          {#key thread}{@render devicePane()}{/key}
        </div>
      {/if}
      {#if sidePane !== undefined && picking !== undefined}
        {@const choice = picking}
        <section class="side-picker" aria-label="Workspace context for Side Chat" tabindex="-1" bind:this={sidePicker}>
          <div class="side-actions">
            <span>{choice.source === 'files' ? 'File lines for Side Chat' : 'Changes for Side Chat'}</span>
            <FormButton size="sm" tone="ghost" onclick={closeSidePicker}>Done</FormButton>
          </div>
          {@render fileOrChange(choice.source === 'files', (...args) => picking === choice && onSideContext?.(choice.child, ...args) === true)}
        </section>
      {/if}
      {#if showPreview && previewPane !== undefined && picking === undefined}
        <div class="side-content preview-content">{#key terminalThread}{@render previewPane()}{/key}</div>
      {/if}
      {#if sidePane !== undefined}
        <div class="side-content" bind:this={sideContent}>
          {@render sidePane({ offered: destinations, open: (source) => {
            if (sideThread !== undefined) void showContext(source, sideThread);
          } })}
        </div>
      {/if}
    </div>
  {:else}
    {#key reviewingTurn}{@render fileOrChange(showFiles, onContext, reviewingTurn?.thread === thread ? reviewingTurn?.completion : undefined)}{/key}
  {/if}
{/snippet}

{#snippet drawer()}
  {#if terminalThread !== null && live !== null}
    {@const owner = terminalThread}
    {#key owner}
      <RepositoryPicker {live} thread={owner} registeredFolder={row?.folder} label="Terminal repository" bind:this={terminalRepositoryPicker} remembered={terminalRepositories[owner] ??= {}}>
        {#snippet children(repository)}
          {@const root = repository?.folder ?? row?.workspace?.top}
          <WorkspaceTerminal thread={owner} calls={repository === undefined ? terminalCalls : terminalCalls.forRepository(repository.name)} worktree={root}
            onContext={addTerminalContext} sideDraft={terminalTarget === sideThread && terminalTarget !== undefined}
            onPreview={repository !== undefined || onPreview === undefined ? undefined : previewTerminalPort}
            requestedSession={repository === undefined ? scriptSession : undefined}
            remembered={terminalChoice(owner, root)} namedOnly={repository !== undefined} />
        {/snippet}
      </RepositoryPicker>
    {/key}
  {/if}
{/snippet}

<ChatColumn bind:this={column} {notice} {children} terminal={terminalOn ? drawer : undefined} room={finding || open || detailed === undefined ? 0 : details.room} changes={open ? diff : undefined}>
  {#snippet composer()}{@render compose({ offered: destinations, open: (source) => void showContext(source) })}{/snippet}
  {#snippet header()}{@render band(parts.length > 0 || thread !== null ? toggles : undefined)}{/snippet}
  {#snippet aside()}{#if finding}<ThreadFind root={find.root} onClose={() => find.close()} bind:this={find.field} />{:else if !open && detailed !== undefined}<ThreadAside {live} row={detailed} shown={details} {related} onOpen={onRelated} {servers} {onOpenServer} />{/if}{/snippet}
</ChatColumn>

<style>
  .panels { display: flex; align-items: center; }
  .side-stack { display: grid; min-block-size: 0; block-size: 100%; grid-template-rows: minmax(0, 1fr); }
  .side-stack.with-preview { grid-template-rows: minmax(21rem, 1fr) minmax(14rem, 1fr); overflow: auto; }
  .side-stack.picking { grid-template-rows: minmax(9rem, 2fr) minmax(14rem, 3fr); overflow: auto; }
  .side-stack.with-device { grid-template-rows: minmax(10rem, 2fr) minmax(14rem, 3fr); overflow: auto; }
  .side-stack.picking.with-device { grid-template-rows: minmax(10rem, 2fr) minmax(9rem, 2fr) minmax(14rem, 3fr); }
  .device-content { display: flex; min-block-size: 0; min-inline-size: 0; }
  .with-device .device-content { border-block-end: var(--border-thin) solid var(--code-composer-line); }
  .side-content { display: flex; min-block-size: 0; min-inline-size: 0; }
  .preview-content { overflow: auto; }
  .side-picker { display: flex; flex-direction: column; min-block-size: 0; overflow: auto; border-block-end: var(--border-thin) solid var(--code-composer-line); }
  .side-actions { display: flex; justify-content: space-between; align-items: center; gap: var(--space-2); padding: var(--space-1) var(--space-3); font-size: var(--code-text-meta); }
</style>
