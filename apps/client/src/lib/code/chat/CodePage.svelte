<script lang="ts">
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { tick } from 'svelte';
  import '../kit/code.css';
  import './workspace/page-layout.css';
  import type { KeyAction } from '$lib/agent-threads/keys';
  import type { CallResult, LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import type { ThreadsStore } from '$lib/agent-threads/store.svelte';
  import { shownTitle, UNTITLED } from '$lib/agent-threads/thread';
  import EmptyState from '$lib/states/EmptyState.svelte';
  import LimitDialog from '$lib/agent-threads/view/LimitDialog.svelte';
  import { isMac } from '$lib/platform/mac';
  import { fillRoom } from '$lib/scroll/room';
  import { detailedRun } from '../aside/place';
  import { DetailsShown } from '../aside/shown.svelte';
  import { inboxEngine } from '../inbox/engine';
  import { ancestorsOf } from '../inbox/lineage/forest';
  import { relatedOf } from '../inbox/lineage/related';
  import { projectsOf } from '../inbox/inbox';
  import InboxColumn from '../inbox/InboxColumn.svelte';
  import InboxHeader from '../inbox/header/InboxHeader.svelte';
  import RemoteThread from '../inbox/nodes/RemoteThread.svelte';
  import { InboxView } from '../inbox/view.svelte';
  import CommandPalette from '../palette/CommandPalette.svelte';
  import DraftThread from '../draft/DraftThread.svelte';
  import { draftProjectFolder } from '../draft/project';
  import { ThreadDraft } from '../draft/thread-draft.svelte';
  import ChatHeader from '../shell/ChatHeader.svelte';
  import InboxRail from '../shell/InboxRail.svelte';
  import InboxToggle from '../shell/InboxToggle.svelte';
  import { applyReader, storedReader } from '../settings/reader';
  import LocalThreadPreview from './workspace/preview/LocalThreadPreview.svelte';
  import CodeWorkspace from './workspace/CodeWorkspace.svelte';
  import BotWorkspace from '../bots/page/BotWorkspace.svelte';
  import { botsState } from '../bots/context';
  import { sessionsState } from '../sessions/context';
  import SessionStart from '../sessions/start/SessionStart.svelte';
  import type { PanelTab } from './workspace/panel-tabs';
  import { workspaceKey } from './workspace/shortcuts';
  import { localPreviewOwner } from './workspace/preview/endpoints';
  import { bindLocalPreview } from './workspace/preview/routing.svelte';
  import ChatFoot from './ChatFoot.svelte';
  import type { ContextSources } from '../composer/context/sources';
  import SideChatPane from './side/SideChatPane.svelte';
  import { bindVisualDestination } from './side/visual-destination';
  import { contextDestinations } from './side/context-destination';
  import { SideChatShown } from './side/shown.svelte';
  import { ThreadSearch } from './find/shown.svelte';
  import RunnerNotice from './notice/RunnerNotice.svelte';
  import { INBOX_WIDTH, InboxWidth } from '../shell/inbox-width.svelte';
  import { focusOpener, focusThreadRow, listKey, pageKey } from './page-keys';
  import { paletteHost } from './palette-host';
  import { pullRequestList } from '../git/linked/open-list';
  import { threadAttention } from '../inbox/attention/routing';
  import type { ReadingPosition } from '../timeline/history/anchor';
  import ThreadBody from './ThreadBody.svelte';
  import { Visits } from './visits.svelte';

  interface Props {
    store: ThreadsStore;
    onnodes?: () => void;
    active?: boolean;
    onModeSwitch?: () => void;
    /** Open the project filter, a menu or a shelf from the start: the gallery's pictures. */
    view?: InboxView;
  }

  const { store, onnodes, active = true, onModeSwitch, view = new InboxView(store, inboxEngine(() => store.live), globalThis.localStorage ?? null) }: Props = $props();
  const live = $derived(store.live);
  // The chat width, contrast and font size of Settings, Code (TC6), read each time the page opens.
  applyReader(document.documentElement, storedReader(globalThis.localStorage));
  let inboxOpen = $state(true);
  /** Below 768 px the list is a sheet over the page, closed at first, as T3 Code's (08 inbox 4, band 22). */
  const sizes = new InboxWidth(globalThis.localStorage ?? null);
  const narrow = $derived(sizes.narrow);
  let sheetOpen = $state(false);
  const shown = $derived(narrow ? sheetOpen : inboxOpen);
  let renaming = $state(false);
  const visits = new Visits();
  let startedHere = $state<string | null>(null);
  const selected = $derived(store.chosen !== null && (view.engine.started.has(store.chosen) || store.chosen === startedHere));
  /** The new thread that is not started yet (T3's draft): the chat column shows it in place of a thread. */
  let draft = $state<ThreadDraft | null>(null);
  let field = $state<HTMLInputElement>();
  let page = $state<HTMLElement>();
  let foot = $state<ChatFoot>();
  let workspace = $state<CodeWorkspace>();
  const bots = botsState();
  /** The composer of a new session that the hub places shows in place of a thread (THR-293). */
  const sessions = sessionsState();
  $effect(() => {
    if (sessions?.composing === true && narrow) sheetOpen = false;
  });
  let sideFoot = $state<SideChatPane>();
  let inbox = $state<ReturnType<typeof InboxColumn>>();
  /** The thread the keys opened, said to a screen reader when focus stays where it was (09 finding 13). */
  let said = $state('');
  const say = (words: string): void => { said = words; };
  const openPulls = pullRequestList(() => active && draft === null && selected ? store.chosen : null, say);
  const attention = threadAttention(() => ({ view, id: store.chosen, ready: active && draft === null, revision: visits.revision }), follow, say);
  const linkWords = $derived(live === null ? null : (live.daemon ?? (live.linked === false ? (live.problem ?? 'The thread runner of this computer is not running. Start the Anima daemon to start threads.') : live.holder)));
  const newOff = $derived(live === null ? 'Threads start in the desktop application.' : live.linked === false ? 'The thread runner is not running.' : null);
  const open = $derived(!selected || store.chosen === null ? undefined : ((store.listedRows ?? []).find((row) => row.id === store.chosen) ?? (store.thread?.id === store.chosen ? store.thread : undefined)));
  /** The run of the open thread, when the card has something real of it to show: only then is there a details toggle. */
  const details = new DetailsShown();
  let panel = $state<PanelTab | null>(null);
  const lineageId = $derived(draft === null && selected ? store.chosen : null);
  const side = new SideChatShown();
  const sideOpen = $derived(side.of(lineageId));
  const preview = bindLocalPreview(
    () => localPreviewOwner(lineageId, store.liveThread?.row),
    () => { if (sideOpen === null) panel = 'browser'; },
    (thread, capture, note) => foot?.addPreviewCapture(thread, thread, capture, note) === true,
    (child, capture, note) => sideOpen?.child === child && sideFoot?.addPreviewCapture(child, capture, note) === true,
  );
  const onVisualReply = $derived(bindVisualDestination(() => ({
    lineage: lineageId, targetChild: side.visualTarget ? sideOpen?.child ?? null : null,
    receiveHere: foot, receiveBeside: sideFoot,
  })));
  const ancestors = $derived(ancestorsOf(view.forest, lineageId).map(({ row }) => ({ id: row.id, title: shownTitle(row) })));
  const related = $derived(relatedOf(view.forest, lineageId));
  const detailed = $derived(detailedRun(draft === null && selected ? store.liveThread?.row : undefined, store.chosen, details.choices, related));
  const find = new ThreadSearch();
  const palette = $derived(
    paletteHost({
      rows: store.listedRows === null ? null : view.shown,
      modeSwitch: onModeSwitch,
      codeActive: active,
      failed: store.listProblem !== null || live?.linked === false,
      chosen: selected ? store.chosen : null,
      ...attention.palette(draft !== null),
      newThread: newOff === null ? newThread : undefined,
      addProject: newOff === null ? () => (draft = (draft ?? new ThreadDraft(draftProjectFolder(open?.folder ?? null))).addProject()) : undefined,
      open: (id) => void choose(id),
      pullRequests: openPulls.available(store.chosen) && draft === null ? openPulls.open : undefined,
      settings: () => void goto(resolve('/settings')),
      findChat: lineageId === null ? undefined : () => { if (lineageId !== null) void find.open(lineageId, document.activeElement); },
      goToFile: store.liveThread?.row.previewFiles === true && lineageId === store.liveThread.row.id
        ? () => { workspace?.key('filePicker.toggle', document.activeElement); } : undefined,
    }),
  );
  const positions = new Map<string, ReadingPosition>();
  $effect(() => find.changed(lineageId));

  const contexts = contextDestinations(() => ({ lineage: lineageId, sideChild: sideOpen?.child ?? null, here: foot, beside: sideFoot }));

  /** Beside a Side Chat the preview stacks over it; elsewhere it is the Browser tab, and hiding that tab keeps it. */
  function toggleLocalPreview(thread: string, port?: string): void {
    if (thread !== lineageId) return;
    const hide = sideOpen === null && port === undefined && preview.visible && panel === 'browser';
    if (sideOpen !== null || port !== undefined || !preview.visible) preview.toggle(thread, port);
    if (sideOpen === null) panel = hide || !preview.visible ? null : 'browser';
  }

  let reviewingTurn = $state<{ thread: string; completion: number }>();

  function reviewTurn(thread: string, completion: number): void {
    if (lineageId !== thread) return;
    if (find.shown(thread)) find.close(false);
    closeWorkspace();
    reviewingTurn = { thread, completion };
    panel = 'changes';
  }

  function closeWorkspace(): void {
    reviewingTurn = undefined;
    closeBeside();
    preview.close();
  }

  function openBeside(child: string): void {
    if (lineageId === null || live === null || child === lineageId) return;
    side.open(lineageId, child, document.activeElement);
    panel = null;
    said = 'Side Chat opened in the workspace pane.';
    if (!live.threads.has(child)) void live.readRows().catch(() => undefined);
  }

  function closeBeside(returnFocus = false): void {
    if (sideOpen === null) return;
    side.close(returnFocus ? (opener) => focusOpener(opener, page) : undefined);
  }

  function openRelated(row: (typeof related)[number], other: boolean): void {
    if (row.kind === 'side_chat' && !other) openBeside(row.id);
    else if (!other || row.kind === 'side_chat') void choose(row.id);
  }

  /** Opens a new thread in the project of the open one, as T3's New thread does. */
  function newThread(): void {
    if (newOff !== null) return;
    bots?.close();
    if (sessions !== undefined) sessions.composing = false;
    if (narrow) sheetOpen = false;
    draft = new ThreadDraft(draftProjectFolder(open?.folder ?? null));
  }

  /** Opens `id`; `started`: the draft's send started it, from the runner's `Started` answer alone. */
  async function choose(id: string, started = false, sent: { text: string; at: Date } | null = null): Promise<void> {
    bots?.close();
    if (sessions !== undefined) sessions.composing = false;
    if (view.reach(id)) { if (narrow) sheetOpen = false; draft = null; return; }
    if (started) startedHere = id; else if (!view.engine.started.has(id)) return;
    if (narrow) sheetOpen = false;
    draft = null;
    visits.opened(id);
    await store.open(id, started, sent);
    await tick();
    page?.querySelector<HTMLElement>(`[data-thread="${CSS.escape(id)}"]`)?.scrollIntoView({ block: 'nearest' });
  }

  async function follow(id: string, from: EventTarget | null): Promise<void> {
    await choose(id);
    if (!focusThreadRow(page, id, from)) said = `Opened ${open === undefined ? UNTITLED : shownTitle(open)}`;
  }

  /** Shows or hides the list; focus moves to the toggle in its new place (09 finding 14). */
  async function toggleInbox(): Promise<void> {
    if (narrow) sheetOpen = !sheetOpen;
    else inboxOpen = !inboxOpen;
    await tick();
    page?.querySelector<HTMLElement>('.corner button')?.focus();
  }

  async function raise(threads: LiveThreads): Promise<CallResult> {
    const result = await threads.raiseLimit();
    if (result.ok && result.outcome.outcome === 'started') void choose(result.outcome.thread, true);
    return result;
  }

  const mac = isMac(navigator.userAgent);

  /** Does what `action` names over the order of the inbox; false when it is not the page's to do. */
  function run(action: KeyAction, target: EventTarget | null): boolean {
    const open = lineageId === null ? undefined : (from: EventTarget | null) => void find.open(lineageId, from);
    return listKey(action, target, { order: view.order.map((item) => item.row.id), chosen: store.chosen, follow: (id, from) => void follow(id, from), search: () => field?.focus(), find: open });
  }

  /** The keys of the page (THR-016); ⌘N starts a thread (02 section 5.3). A key that a menu, list or dialog took is not the page's. */
  function onkeydown(event: KeyboardEvent): void {
    if (!active) return;
    const panel = workspaceKey(event, document);
    if (panel !== undefined && workspace?.key(panel, event.target) === true) {
      event.preventDefault();
      return;
    }
    const action = pageKey(event, mac, document);
    if (action === null) return;
    if (attention.key(action.kind, event.target, draft !== null) || own(action.kind) || run(action as KeyAction, event.target)) event.preventDefault();
  }

  /** The page's own keys beyond THR-016 (T3 Code): ⌘B, ⌘[ and ⌘], ⇧⌘S, ⇧⌘P and ⇧⌘B; false for a thread key. */
  function own(kind: string): boolean {
    if (kind === 'new') newThread();
    else if (kind === 'inbox') void toggleInbox();
    else if (kind === 'back' || kind === 'forward') step(kind === 'back' ? -1 : 1);
    else if ((kind === 'settle' || kind === 'pin') && selected && store.chosen !== null) inbox?.toggleMark(store.chosen, kind);
    else if (kind === 'details' && detailed !== undefined) toggleDetails();
    else return kind === 'settle' || kind === 'pin' || kind === 'details';
    return true;
  }

  function toggleDetails(): void {
    if (detailed === undefined) return;
    const searching = find.shown(lineageId);
    if (searching) find.close(false);
    if ((!searching && panel === null && sideOpen === null) || !details.open(detailed.id)) details.toggle(detailed.id);
    closeWorkspace();
    panel = null;
  }

  function step(by: -1 | 1): void {
    const id = visits.step(by);
    if (id !== undefined && view.engine.started.has(id)) void store.open(id);
  }
</script>

<svelte:window {onkeydown} />

<!-- The page Code as T3 Code lays it out (02 section 4): the inbox column beside the chat column, each under its band. -->
<div class="code" class:folded={!inboxOpen} class:narrow class:sheet={narrow && sheetOpen} style:--inbox-width="{sizes.held}px" data-code-page bind:this={page} {@attach fillRoom()} {@attach sizes.measure}>
  <!-- T3's toggle stands in the corner, 13 px in, whether the list shows or not (08 band 18). -->
  <span class="corner"><InboxToggle open={shown} key={mac ? '⌘B' : 'Ctrl+B'} ontoggle={() => void toggleInbox()} /></span>
  <!-- Hidden, not unmounted: the band's title opens a thread's menu through it, and the list keeps its place. -->
  <aside class="inbox" inert={!shown} aria-label="Threads of this computer">
    <InboxHeader {narrow} {mac} {visits} {step} {onnodes} {view}>{#if onModeSwitch === undefined}<span class="name">Code</span>{/if}</InboxHeader>
    <InboxColumn bind:this={inbox} {view} {store} onOpen={(id) => void choose(id)} {newOff} onNew={newThread} onShow={() => (narrow ? (sheetOpen = true) : (inboxOpen = true))} bind:field />
    {#if !narrow && inboxOpen}
      <InboxRail
        width={sizes.held}
        min={INBOX_WIDTH.min}
        max={sizes.maximum}
        onwidth={sizes.resize}
        ondone={sizes.save}
        onreset={sizes.reset}
      />
    {/if}
  </aside>
  {#if narrow && sheetOpen}<button type="button" class="scrim" aria-label="Close the thread list" tabindex="-1" onclick={() => (sheetOpen = false)}></button>{/if}
  {#if bots?.bot !== undefined}<BotWorkspace {bots} inset={!shown || narrow} />{:else}
  <CodeWorkspace bind:this={workspace} {live} thread={lineageId} {detailed} {details} {mac} {related} onRelated={openRelated} bind:panel fileRow={draft === null && selected ? store.liveThread?.row : undefined} {find} onDetails={toggleDetails} sidePane={sideOpen !== null ? sidePane : undefined} previewPane={preview.visible ? previewPane : undefined}
    sideThread={sideOpen?.child} {reviewingTurn} onPreview={toggleLocalPreview} onSwitchWorkspace={closeWorkspace} servers={preview.servers} onOpenServer={preview.openServer}
    onContext={contexts.workspace} onSideContext={contexts.sideWorkspace}>
    {#snippet header(toggles)}
      <ChatHeader
        thread={draft === null && sessions?.composing !== true ? open : undefined}
        {ancestors}
        onancestor={(id) => void choose(id)}
        end={toggles}
        inset={!shown || narrow}
        onproject={newOff === null ? newThread : undefined}
        onactions={(anchor) => (open === undefined ? undefined : inbox?.openThreadMenu(open.id, anchor, () => (renaming = true)))}
        onrename={(title) => (open === undefined ? Promise.resolve(null) : (inbox?.renameThread(open.id, title) ?? Promise.resolve(null)))}
        {renaming}
        onrenaming={(on) => (renaming = on)}
      />
    {/snippet}
    {#snippet notice()}{#if live !== null && linkWords !== null}<RunnerNotice {live} words={linkWords} />{/if}{/snippet}
    {#if sessions?.composing === true}<SessionStart {sessions} onHere={newOff === null ? newThread : undefined} />{:else if draft !== null && live !== null}<DraftThread {draft} {live} projects={projectsOf(view.codeRows)} onStarted={(id) => void choose(id, true, draft?.sent ?? null)} />{:else if view.remoteOpen !== null}<RemoteThread id={view.remoteOpen} nodes={view.nodes} />{:else if selected}<ThreadBody {store} {positions} now={view.moment} bind:body={find.root} onReply={onVisualReply} onSideStarted={openBeside} onReviewTurn={reviewTurn} />{:else}<EmptyState title="No thread is open" line="Select a thread started by Anima on this computer, or start a new thread." />{/if}
    {#snippet composer(sources)}{#if draft === null && sessions?.composing !== true && selected && store.chosen !== null && (store.liveThread?.row.id === store.chosen || store.thread?.id === store.chosen)}<ChatFoot bind:this={foot} {sources} thread={store.liveThread?.row.id === store.chosen ? store.liveThread : null} {live} id={store.chosen} />{/if}{/snippet}
  </CodeWorkspace>
  {/if}
  {#snippet previewPane()}<LocalThreadPreview opening={preview.opening} current={preview.current} endpoints={preview.endpoints}
    onCapture={mac ? preview.capture : undefined} sideThread={sideOpen?.child} />{/snippet}
  {#snippet sidePane(sources: ContextSources)}
    {#if live !== null && sideOpen !== null}
      {#key sideOpen.child}<SideChatPane bind:this={sideFoot} bind:useForParentSelections={side.visualTarget} {live} parentId={sideOpen.parent} childId={sideOpen.child} {positions} {sources} onParentContext={contexts.sideReply} onClose={() => closeBeside(true)} />{/key}
    {/if}
  {/snippet}
</div>
<p class="said" data-code-page-status role="status">{said}</p>
<CommandPalette host={palette} />
{#if live !== null}
  <LimitDialog open={live.overLimit !== null} onRaise={() => raise(live)} onKeep={() => live.keepLimit()} />
{/if}
