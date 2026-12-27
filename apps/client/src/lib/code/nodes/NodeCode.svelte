<script lang="ts">
  import { usePage } from '$lib/page/workspace/context';
  const panelPage = usePage();
  import Files from './files/Files.svelte';
  import { Conversations } from './files/conversations';
  import { transfer } from './files/transfer';
  import ThreadConversation from '../mobile/ThreadConversation.svelte';
  import { mobileCodeApi } from '../mobile/api';
  import Approval from './Approval.svelte';
  import { reveal } from './mobile/reveal';
  import MobileInventory from './mobile/MobileInventory.svelte';
  import Previews from './preview/Previews.svelte';
  import ProviderLogin from './ProviderLogin.svelte';
  import Workspaces from './workspace/Workspaces.svelte';
  import NativePreview from './preview/NativePreview.svelte';
  import type { Handoff } from './preview/browser';
  import type { PreviewSelection } from './preview/grants';
  import { isMove, readIntent, workspaceRequestKey, type CompletedMove } from './workspace/records';
  import { onMount, untrack } from 'svelte';
  import { useHub } from '$lib/hub/context';
  import MachineOptions from './workspace/host/MachineOptions.svelte';
  import { firstMachine, readMachines, type Machine } from './workspace/host/machines';
  import TopBand from '../shell/TopBand.svelte';
  import IconButton from '../kit/IconButton.svelte';
  import Tooltip from '../kit/Tooltip.svelte';
  import CodeIcon from '../icons/CodeIcon.svelte';
  import ProgramMark from '../icons/ProgramMark.svelte';
  import { nodeCodeApi } from './api';
  import { commandStorage, NodeSession } from './session.svelte';
  import { continuationIntent, words, workspaces, type Workspace } from './receipts';
  import '../kit/code.css';
  import './nodes.css';

  import type { OpenNode } from './workspace/phone';
  const { oncreatehere, onlocal, projectNode, phone = false, returnLabel = 'Code on this computer', startOn = '' }: { projectNode?: OpenNode | undefined; phone?: boolean; oncreatehere?: (() => void) | undefined; onlocal?: () => void; returnLabel?: string; /** The device to show first, from the node chooser of a new thread (TH182). */ startOn?: string } = $props();
  let showSettings = $state(untrack(() => !phone || !projectNode));
  const hub = useHub();
  const api = nodeCodeApi(hub);
  const transcriptApi = mobileCodeApi(hub);
  const storage = commandStorage();
  const session = new NodeSession(api, storage, `anima-code-node:${hub.address.origin}`);
  let preview = $state<{ id: string; device: string; workspace: string; generation: number; endpoint: string; handoff: Handoff } | null>(null);
  let machines = $state.raw<readonly Machine[]>([]);
  let device = $state('');
  let choices = $state<Workspace[]>([]);
  let chosen = $state('');
  let requestedWorkspace = $state(untrack(() => projectNode?.workspace ?? ''));
  let moved = $state<(CompletedMove & { source: string }) | null>(null);
  let selectedPreview = $state<PreviewSelection | null>(null);
  let problem = $state('');
  let loading = $state(false);
  let loaded = $state(false);
  let provider = $state<'codex' | 'claude_code'>(untrack(() => projectNode?.program ?? 'codex'));
  let mode = $state<'full_access' | 'accept_edits' | 'ask'>(untrack(() => projectNode || phone ? 'ask' : 'full_access'));
  const workspace = $derived(choices.find((row) => row.workspace === chosen
    && (!projectNode || device !== projectNode.device || chosen !== projectNode.workspace || row.generation === projectNode.generation)));
  const thread = $derived(workspace ? session.thread(device, workspace) : null);
  const conversations = untrack(() => projectNode?.conversations ?? new Conversations());
  let previous = $state.raw<ReturnType<Conversations['forThread']>>();
  const draft = $derived(!workspace && previous ? previous : conversations.forThread(device, chosen, workspace?.generation ?? 0, thread));
  $effect(() => { if (workspace) previous = draft; });
  const files = $derived(draft.files);
  $effect(() => { conversations.settle(session.receipts); });
  const stop = new AbortController();
  let progress = $state('');
  const sending = $derived(session.busy || !!progress);
  const fixed = $derived(sending || (!!workspace && (!!files.files.length || !!draft.text)));
  const movedHere = $derived(moved?.destination === device && moved.workspace === (requestedWorkspace || chosen) ? moved : null);
  const reconnectPort = $derived(workspace && movedHere && workspace.generation > movedHere.generation ? movedHere.previewPort : undefined);
  const formerThread = $derived(movedHere ? session.thread(movedHere.source, {
    workspace: movedHere.workspace, generation: movedHere.generation, ready: false, enabled: false,
  }) : null);
  const continuation = $derived(workspace?.continuation);
  const observed = $derived(continuationIntent(device, workspace));
  const continuing = $derived(continuation && (!continuation.delivery || thread === continuation.request));
  const loginProvider = $derived(continuing ? continuation?.provider ?? provider : provider);
  const activeProgram = $derived(workspace?.session?.program ?? (thread && continuing ? loginProvider : provider));
  const hubThread = $derived(thread ? session.hubThread(thread) : continuation?.sourceThread ?? session.hubThread(formerThread));
  const machineNames = $derived(new Map(machines.map((item) => [item.id, item.name])));
  const manualHistory = $derived(session.intents.filter((item) => item.device === device && item.workspace === chosen && item.generation === workspace?.generation));
  const history = $derived(observed && !manualHistory.some((item) => item.request === observed.request) ? [observed, ...manualHistory] : manualHistory);
  const pending = $derived(workspace?.session?.pending || history.some((item) => !['completed','revoked','expired'].includes(session.receipts[item.request]?.state ?? '')));

  $effect(() => {
    if (preview && (!workspace?.enabled || !workspace.ready || preview.device !== device || preview.workspace !== chosen || preview.generation !== workspace.generation)) preview = null;
  });

  function forgetPreview(selection: PreviewSelection): void {
    if (selectedPreview?.device === selection.device && selectedPreview.workspace === selection.workspace && selectedPreview.generation === selection.generation && selectedPreview.port === selection.port) selectedPreview = null;
    if (movedHere?.destination === selection.device && movedHere.workspace === selection.workspace && reconnectPort === selection.port) movedHere.previewPort = undefined;
  }

  async function refresh(): Promise<void> {
    if (loading || device === '') return;
    const selected = device;
    loading = true;
    const result = await api.workspaces(selected);
    loading = false;
    if (selected !== device) { void refresh(); return; }
    const first = !loaded;
    loaded = true;
    if (!result.ok) { problem = result.error.message; choices = []; return; }
    const rows = workspaces(result.value.managedCodeWorkspaces);
    if (rows === null) { problem = 'The node workspace response could not be read.'; choices = []; return; }
    choices = rows;
    problem = '';
    if (!sending) chooseWorkspace(rows);
    if (first && phone && rows.length === 1 && rows[0]?.ready && rows[0].enabled) showSettings = false;
    void session.refresh(continuationIntent(selected, rows.find((row) => row.workspace === chosen)));
  }
  function chooseWorkspace(rows: Workspace[]): void {
    if (requestedWorkspace) {
      const requested = rows.find((row) => row.workspace === requestedWorkspace);
      if (requested && (!movedHere || requested.generation > movedHere.generation)) {
        chosen = requestedWorkspace;
        requestedWorkspace = '';
      }
    } else if (projectNode && chosen && !rows.some((row) => row.workspace === chosen)) {
      requestedWorkspace = chosen;
      chosen = '';
    } else if (!rows.some((row) => row.workspace === chosen)) chosen = rows[0]?.workspace ?? '';
  }
  function followMove(move: CompletedMove): void {
    moved = { ...move, source: device };
    preview = null;
    device = move.destination;
    requestedWorkspace = move.workspace;
    chosen = '';
    choices = [];
    loaded = false;
    void refresh();
  }
  async function enable(): Promise<void> {
    if (!workspace || loading) return;
    loading = true;
    const result = await api.enable(device, workspace.workspace, !workspace.enabled);
    loading = false;
    if (!result.ok) problem = result.error.message;
    else await refresh();
  }
  function changed(dest: string, current: string | null, row: Workspace): boolean {
    return dest !== device || current !== thread || !workspace?.enabled || !workspace.ready
      || row.workspace !== chosen || row.generation !== workspace.generation;
  }

  const model = $derived(projectNode?.device === device && projectNode.workspace === chosen
    && projectNode.generation === workspace?.generation ? projectNode.model : undefined);
  const local = $derived(model?.startsWith('@') === true);
  const selectedModel = $derived(provider === projectNode?.program ? model || null : null);
  const mismatch = $derived(!thread && local && (mode !== 'ask' || provider !== projectNode?.program));
  const access = $derived(workspace?.sharing?.[activeProgram]);
  const canSend = $derived(access?.available !== false && workspace?.ready && workspace.enabled && !pending && !sending && !!draft.text.trim());

  async function send(): Promise<void> {
    if (!canSend || !workspace) return;
    const row = workspace;
    const original = draft;
    const prompt = original.text;
    const current = thread;
    const dest = device;
    problem = '';
    try {
      if (mismatch) {
        throw new Error('Use the selected agent and Ask first permissions with this local model.');
      }
      if (files.files.length) progress = 'Preparing files…';
      const upload = files.files.length ? await transfer({
        api, device, workspace, thread, signal: stop.signal, progress: (text) => { progress = text; },
      }, files.files) : {};
      if (stop.signal.aborted) return;
      if (changed(dest, current, row)) {
        throw new Error('The project changed. Check the destination and try again.');
      }
      const action = thread ? { call:'send', thread, text:prompt, attachments:[], skills:[] }
        : { call:'start', program:provider, folder:'/home/agent/workspace', mode, model:selectedModel, effort:null, prompt, worktree:false };
      if (await session.send(device, workspace, { ...action, ...upload })) {
        const intent = session.intents.at(-1);
        if (intent) original.queued(intent.request, prompt, original.files.files);
        original.text = '';
        original.files.clear();
      }
    } catch (cause) {
      problem = cause instanceof Error ? cause.message : 'Could not send your message. Try again.';
    } finally { progress = ''; }
  }
  async function answer(request: string, value: Record<string, unknown>): Promise<void> {
    if (workspace?.enabled && workspace.ready && thread && !pending) await session.send(device, workspace, { call: 'answer', thread, request, answer: value });
  }
  async function control(call: 'interrupt' | 'stop'): Promise<void> {
    if (workspace && thread) await session.send(device, workspace, { call, thread });
  }
  function selectDevice() {
    const recovering = machines.find(({ id }) => {
      const pending = readIntent(storage, workspaceRequestKey(hub.address.origin, id), id);
      return pending !== null && isMove(pending.action);
    });
    device = projectNode?.device ?? recovering?.id ?? machines.find(({ id }) => id === startOn)?.id ?? firstMachine(machines)?.id ?? '';
  }
  async function reconnect() {
    if (!panelPage.active || document.hidden || stop.signal.aborted || loading) return;
    if (!device) {
      loading = true;
      const result = await readMachines(hub);
      loading = false;
      if (stop.signal.aborted) return;
      if (!result.ok) { problem = result.error.message; return; }
      machines = result.value;
      selectDevice();
      if (!device) { problem = 'No enrolled computers found. Check Devices and refresh.'; return; }
    }
    await refresh();
  }
  let panel: HTMLElement;
  onMount(() => {
    // The launch draft can be scrolled down when the workspace replaces it.
    if (phone && panelPage.active && panel.getBoundingClientRect().top < 0) {
      panel.scrollIntoView({ block: 'start', behavior: 'instant' });
    }
    const retry = () => { void reconnect(); };
    window.addEventListener('online', retry);
    document.addEventListener('visibilitychange', retry);
    const timer = setInterval(retry, 3000);
    retry();
    void session.refresh();
    return () => {
      stop.abort();
      clearInterval(timer);
      window.removeEventListener('online', retry);
      document.removeEventListener('visibilitychange', retry);
    };
  });
</script>

<section bind:this={panel} class="node-code" class:phone aria-label="Code on a node">
  <TopBand clearsWindowControls clearsWindowButtons>
    {#snippet start()}
      {#if onlocal}<Tooltip text={returnLabel} side="below"><IconButton label={returnLabel} icon={phone ? 'chevron-left' : 'laptop'} onclick={onlocal} /></Tooltip>{/if}
      {#if !phone}<CodeIcon name="server" />{/if}
    {/snippet}
    {#if phone}
      <button type="button" class="node-secondary node-settings" aria-expanded={showSettings} onclick={() => { showSettings = !showSettings; }}>
        <CodeIcon name="settings-2" />
        <span>{showSettings ? 'Close settings' : machineNames.get(device) ?? 'Node settings'}</span>
        <CodeIcon name={showSettings ? 'chevron-up' : 'chevron-down'} />
      </button>
    {:else}<span>Code · Nodes</span>{/if}
    {#snippet end()}<Tooltip text="Refresh nodes" side="below"><IconButton label="Refresh nodes" icon="refresh-cw" disabled={loading} onclick={() => void reconnect()} /></Tooltip>{/snippet}
  </TopBand>
  <div class="node-layout" class:phone>
    {#if showSettings}
    <aside class="node-picker" aria-label="Execution location">
      <label>Node<select disabled={fixed} bind:value={device} onchange={() => { chosen=''; requestedWorkspace=''; choices=[]; loaded=false; void refresh(); }}><option value="" disabled>Choose a node</option><MachineOptions {machines} /></select></label>
      <label>Workspace<select bind:value={chosen} onchange={() => (requestedWorkspace = '')} disabled={fixed || choices.length === 0}><option value="" disabled>{!phone ? 'Choose a workspace' : choices.length ? 'Choose' : loaded && !problem ? 'None' : '—'}</option>{#each choices as row (row.workspace)}<option value={row.workspace}>Workspace {row.workspace.slice(0,8)}</option>{/each}</select></label>
      {#if device}{#key device}
        <MobileInventory {hub} {device} {phone} />
        <Workspaces {oncreatehere} {api} {device} origin={hub.address.origin} {storage} devices={machines} preferred={requestedWorkspace} {selectedPreview}
          onuse={(id) => { if (id !== chosen) { chosen = ''; requestedWorkspace = id; void refresh(); } }}
          onmoved={followMove} />
      {/key}{/if}
      {#if workspace}
        <div class="node-readiness"><span class:ready={workspace.ready} class="node-dot"></span>{workspace.ready ? 'Ready' : 'Not ready'}</div>
        <button type="button" class="node-secondary" disabled={loading} onclick={() => void enable()}>{workspace.enabled ? 'Disable new commands' : 'Enable Code here'}</button>
      {:else if movedHere}<p class="node-muted" role="status">Workspace moved. Start it in Manage workspaces if needed.{#if movedHere.previewPort} Preview :{movedHere.previewPort} is waiting for the workspace.{/if}</p>
      {:else if loaded && !problem}<p class="node-muted">This node has no coding workspace yet.</p>{/if}
      {#if workspace}{#key `${device}:${workspace.workspace}:${workspace.generation}`}<Previews {api} {device} {workspace} {reconnectPort} appOrigin={hub.address.origin}
        onselect={(selection) => (selectedPreview = selection)} onforget={forgetPreview} onnative={(endpoint, handoff) => { if (workspace) preview = { id: crypto.randomUUID(), device, workspace: workspace.workspace, generation: workspace.generation, endpoint, handoff }; }} onclosed={(endpoint) => { if (preview?.endpoint === endpoint) preview = null; }} />{/key}{/if}
      {#if continuation && !continuation.delivery}
        <p class="node-muted" role="status">{#if !workspace?.enabled}Enable Code here to continue the previous session.{:else if continuation.signedIn}Waiting for the node to start the session.{:else}Sign in to continue the previous session.{/if}</p>
      {/if}
      {#if workspace && !access && !local}{#key `${device}:${workspace.workspace}:${workspace.generation}:${activeProgram}`}<ProviderLogin {api} {device} {workspace} provider={activeProgram} />{/key}
      {:else if access?.available}<p class="node-muted">Shared sign-in · Reconnect by {new Date(access.expiresAt).toLocaleString([], { dateStyle: 'medium', timeStyle: 'short' })}</p>{/if}
      {#if thread}<div class="node-controls"><button type="button" class="node-secondary" disabled={sending} onclick={() => void control('interrupt')}>Interrupt turn</button><button type="button" class="node-secondary" disabled={sending} onclick={() => void control('stop')}>End session</button></div>{/if}
    </aside>
    {/if}
    <div class="node-conversation">
      {#if preview && preview.device === device && preview.workspace === chosen && preview.generation === workspace?.generation}
        {#key preview.id}<NativePreview device={preview.device} endpoint={preview.endpoint} handoff={preview.handoff} onclose={() => (preview = null)} />{/key}
      {:else}
      <div class="node-deliveries" aria-label="Conversation and delivery">
        {#if hubThread}
          {#if !thread && (formerThread || continuation?.sourceThread)}<p class="node-muted" role="status">Previous session on {machineNames.get(movedHere?.source ?? '') ?? 'the source node'}</p>{/if}
          {#key hubThread}<ThreadConversation api={transcriptApi} id={hubThread} machines={machineNames} connection={hub.status.current.connection} embedded>
            {#snippet respond(request)}<Approval {request} disabled={access?.available === false || !thread || session.busy || pending || !workspace?.ready || !workspace?.enabled} answer={(value) => answer(request.id, value)} />{/snippet}
          </ThreadConversation>{/key}
        {:else if thread}<p class="node-muted" role="status">Waiting for the node to share this session’s transcript…</p>{/if}
        {#if projectNode && loaded && !workspace && !problem}
          <p role="status">This workspace is unavailable or restarted. Return to Code and reopen the project.</p>
        {:else if projectNode && !hubThread && !showSettings}
          <p role="status">{history.length ? words(session.receipts[history[history.length - 1]?.request ?? '']) : 'Connecting to the project…'}</p>
        {/if}
        {#if !phone || showSettings}
        <details open={!hubThread}><summary class:node-disclosure={phone}>Command delivery{#if phone}<CodeIcon name="chevron-down" />{/if}</summary>
        {#if history.length === 0}<div class="node-empty"><CodeIcon name="server" /><h2>Work on your node</h2><p>Choose a workspace and start a coding session. Hosted applications keep priority.</p></div>{/if}
        {#each history as item (item.request)}<div class="node-receipt"><span>{item.kind === 'continue' ? 'Continue session' : item.kind === 'start' ? 'New session' : item.kind === 'send' ? 'Prompt' : item.kind === 'stop' ? 'End session' : item.kind === 'answer' ? 'Response' : 'Interrupt'}</span><p>{words(session.receipts[item.request])}</p></div>{/each}
        </details>
        {/if}
      </div>
      {#if workspace && access && !access.available}
        {#key `${device}:${workspace.workspace}:${workspace.generation}:${activeProgram}:${access.source}`}
          <ProviderLogin {api} {device} {workspace} provider={activeProgram} source={access.source} reconnect={machineNames.get(access.source) ?? 'your source computer'} onready={() => void refresh()} />
        {/key}
      {/if}
      {#if problem || session.error}<p role="alert" class="node-problem">{problem || session.error}</p>{/if}
      <form class="node-composer" {@attach phone ? reveal : undefined} onsubmit={(event) => { event.preventDefault(); void send(); }}>
        {#if draft.failed(session.receipts)}
          <button class="node-secondary" type="button" disabled={!!draft.text || !!files.files.length} onclick={() => draft.restore(session.receipts)}>Restore unsent message</button>
        {/if}
        {#if progress}<p role="status">{progress}</p>{/if}
        <textarea onpaste={(event) => files.paste(event)} aria-label={thread ? 'Message the agent' : 'Describe the coding task'} placeholder={thread ? 'Message the agent…' : phone ? 'Describe your task' : 'What would you like to build?'} bind:value={draft.text} maxlength={32000} disabled={!workspace?.enabled || sending}></textarea>
        <div class="node-composer-foot"><Files draft={files} locked={sending || !workspace?.enabled} /><ProgramMark program={activeProgram} />{#if projectNode && !showSettings}<span>{activeProgram === 'codex' ? 'Codex' : 'Claude'}</span>{:else}{#if thread && continuing}<span>{activeProgram === 'codex' ? 'Codex' : 'Claude'}</span>{:else}<select aria-label="Agent program" bind:value={provider} disabled={thread !== null || sending}><option value="codex">Codex</option><option value="claude_code">Claude</option></select>{/if}<select aria-label="Agent permissions" bind:value={mode} disabled={thread !== null || sending}><option value="full_access">Full access</option><option value="accept_edits">Accept edits</option><option value="ask">Ask first</option></select>{/if}<button type="submit" class="node-primary" disabled={!canSend}>{session.busy ? 'Sending…' : thread ? 'Send' : phone ? 'Start' : 'Start session'}</button></div>
      </form>
      {/if}
    </div>
  </div>
</section>
