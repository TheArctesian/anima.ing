<script lang="ts">
  import SavedProjects from '../launch/SavedProjects.svelte';
  import Offline from '../launch/Offline.svelte';
  import type { InboxNode } from '../../nodes/api';
  import ProjectFields from '../launch/ProjectFields.svelte';
  import LaunchOptions from '../launch/LaunchOptions.svelte';
  import { useHub } from '$lib/hub/context';
  import type { PhoneLabel } from '../../nodes/workspace/records';
  import type { Destination, OpenNode } from '../../nodes/workspace/phone';
  import PhoneProject from '../../nodes/workspace/PhoneProject.svelte';
  import { resolve } from '$app/paths';
  import { onDestroy, untrack } from 'svelte';
  import { programName } from '$lib/agent-threads/thread';
  import type { Mode } from '$lib/agent-threads/live/run';
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { Connection } from '$lib/hub/hub';
  import type { RemoteCodeApi, StartTarget } from '../api';
  import type { RecoveryScope } from './recovery';
  import { followReceipt, watchRemote } from './receipt.svelte';
  import { confirmedThread, launchAcknowledgement, launchMessage, launchWaiting, remoteError } from './status';
  import ConnectProject from '../setup/ConnectProject.svelte';
  import PromptComposer from './PromptComposer.svelte';
  import CodeIcon from '$lib/code/icons/CodeIcon.svelte';
  import './controls.css';
  import LaunchProgress from '../launch/LaunchProgress.svelte';
  import FirstCommand from '../launch/FirstCommand.svelte';
  import { transferStatus, holdFirst } from '../files/transfers.svelte';
  import { childNames, dedicated, targetKey, discover, locations, preferredNode } from '../launch/targets';

  let offline = $state(typeof navigator !== 'undefined' && !navigator.onLine);

  interface Props {
    api: RemoteCodeApi;
    scope: RecoveryScope;
    machines: ReadonlyMap<string, string>;
    connection: Connection;
    onnodes?: (() => void) | undefined;
    startProject: boolean;
    openNode?: ((node: OpenNode) => void) | undefined;
    onhistory: (project?: boolean) => void;
  }

  const { api, scope, machines, connection, openNode, startProject, onhistory, onnodes }: Props = $props();
  const launch = untrack(() => followReceipt(
    (id) => api.launch(id),
    { waiting: launchWaiting, acknowledge: launchAcknowledgement },
    { scope, key: scope.key('launch') },
  ));
  const hub = useHub();
  const upload = transferStatus(untrack(() => scope));
  let sharedSource = $state<string | null>(null);
  let sharing = $state(false);
  let projects = $state.raw<Record<string, PhoneLabel[]>>({});
  let sleeping = $state.raw<readonly InboxNode[]>([]);
  let nodes = $state.raw<Destination[]>([]);
  let node = $state.raw<Destination | null>(null);
  let starting = $state.raw<{ target: Destination; task: string } | null>(null);

  function chooseNode(next: Destination): void {
    hubTarget = null;
    selected = null;
    access = 'ask';
    sharedSource = null;
    node = next;
    scope.rememberTarget(JSON.stringify(next), true);
    creating = true;
  }

  let targets = $state.raw<readonly StartTarget[]>([]);
  let creating = $state(false);
  let projectName = $state(untrack(() => scope.draft('new-project-name')));
  $effect(() => { scope.saveDraft('new-project-name', thread === null ? projectName : ''); });
  const roots = $derived(targets.filter(dedicated));
  const validName = $derived(/^[\p{L}\p{N}][\p{L}\p{N} ._-]{0,79}$/u.test(projectName.trim()));
  let selected = $state.raw<StartTarget | null>(null);
  const parents = $derived(locations(targets, selected));
  let hubTarget = $state<{ project: string; program: StartTarget['program']; persistWorkspace?: true } | null>(null);
  const suggestions = $derived(node
    ? (projects[node.device] ?? []).filter((item) => item.program === node?.program && (item.source ?? '') === sharedSource).map((item) => item.name)
    : childNames(targets, selected));
  const agent = $derived(node?.program ?? hubTarget?.program ?? selected?.program);
  let access = $state<Mode | ''>('');
  let prompt = $state(untrack(() => scope.draft('')));
  $effect(() => { scope.saveDraft('', thread === null ? prompt : ''); });
  const accessLabel = $derived(access === 'ask' ? 'Supervised' : access === 'accept_edits' ? 'Accept edits' : access === 'plan' ? 'Plan' : access === 'full_access' ? 'Full access' : 'Choose access');
  let fetching = $state(false);
  let failure = $state('');
  let loaded = $state(false);
  let choosing = $state(false);
  const thread = $derived(launch.receipt === null ? null : confirmedThread(launch.receipt));
  const locked = $derived(launch.blocked);
  const setup = $derived(loaded && !locked && !launch.pending && connection === 'connected'
    && !offline && failure === '' && targets.length === 0 && nodes.length === 0 && hubTarget === null);
  const resume = $derived(!!node && suggestions.includes(projectName.trim()) && !prompt.trim() && !scope.files.files.length);
  const ready = $derived((!scope.files.files.length || !!node || !!selected) && !(node && (sharing || sharedSource === null)) && !offline && connection === 'connected' && !locked && !fetching
    && (!creating || (validName && (node !== null || (selected !== null && parents.includes(selected)))))
    && (node !== null || hubTarget !== null || selected !== null) && access !== '' && (resume || prompt.trim() !== ''));

  function applyInventory(available: Awaited<ReturnType<typeof discover>> | null): boolean {
    ({ offline: sleeping, nodes, projects } = available ?? { offline: [], nodes: [], projects: {} });
    const remembered = preferredNode(nodes, scope.target);
    if (scope.files.files.length && targets.some((item) => targetKey(item) === scope.target)) return true;
    if ((scope.files.files.length || node) && !remembered) {
      failure = scope.files.files.length ? 'Your computer is unavailable. Reconnect or remove attachments to switch computers.'
        : 'Reconnect the selected computer or choose another computer.';
      selected = null; access = '';
      node = null;
      return false;
    }
    if (remembered && (scope.files.files.length || node || initialProject)) {
      initialProject = false;
      if (node !== remembered) chooseNode(remembered);
    }
    return true;
  }

  async function loadTargets(): Promise<void> {
    if (fetching || locked || starting) return;
    fetching = true;
    failure = '';
    const [result, available] = await Promise.all([api.targets(), openNode ? discover(hub) : null]);
    fetching = false;
    loaded = true;
    targets = result.ok ? result.value : [];
    if (!applyInventory(available)) return;
    if (!result.ok) {
      if (node && nodes.some((item) => item.device === node?.device)) return;
      node = null;
      selected = null;
      creating = false;
      if (!hubTarget) access = '';
      if (initialProject && nodes[0]) {
        initialProject = false;
        chooseNode(nodes[0]);
      } else failure = remoteError(result.error);
      return;
    }
    restoreSelection();
  }

  function restoreSelection(): void {
    if (hubTarget) return;
    const last = selected === null ? scope.target : targetKey(selected);
    selected = targets.find((target) => targetKey(target) === last) ?? null;
    if (node) { access = 'ask'; }
    else if (selected === null) { access = ''; creating = false; }
    else if (dedicated(selected) || (creating && parents.includes(selected))) access = 'ask';
    if (initialProject) {
      initialProject = false;
      beginProject();
    }
  }

  let initialProject = untrack(() => startProject);
  function beginProject(): void {
    const preferred = preferredNode(nodes, scope.target);
    if (preferred) { chooseNode(preferred); return; }
    const root = selected && parents.includes(selected) ? selected : roots.find((target) => target.program === 'codex') ?? roots[0];
    if (root) newProject(root);
    else if (nodes[0]) chooseNode(nodes[0]);
  }

  function newProject(target: StartTarget): void {
    hubTarget = null;
    node = null;
    selected = target;
    access = 'ask';
    creating = true;
    scope.rememberTarget(targetKey(target), true);
  }

  const lifetime = new AbortController(); onDestroy(() => lifetime.abort());

  async function refreshSelection(target: StartTarget): Promise<boolean> {
    const draft = { prompt, creating, projectName, access };
    await loadTargets();
    if (!selected || targetKey(selected) !== targetKey(target) || !(Date.parse(selected.expiresAt) > Date.now())) {
      if (!failure) failure = 'This computer is no longer available. Refresh or choose another computer.';
      return false;
    }
    return !lifetime.signal.aborted && ready && draft.prompt === prompt && draft.creating === creating
      && draft.projectName === projectName && draft.access === access;
  }

  async function start(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (!ready || access === '') return;
    if (node) {
      const target = { ...node, project: projectName.trim().normalize('NFC') };
      starting = { target: sharedSource ? { ...target, source: sharedSource } : target, task: prompt };
      return;
    }
    if (hubTarget) {
      const input = { ...hubTarget, device: null, hubLoad: true, access: 'ask', prompt };
      void launch.start((id) => api.startHub({ ...input, launch: id }));
      return;
    }
    if (selected === null) return;
    const { device, project, folder, program, expiresAt } = selected;
    if (!(Date.parse(expiresAt) > Date.now() + 5000)) {
      if (!await refreshSelection(selected)) return;
    }
    const path = creating ? folder + '/' + projectName.trim().normalize('NFC') : folder;
    const input = { device, project, folder: path, program, access, prompt };
    const transfer = upload.take(scope.files);
    void launch.start((id) => api.start({ ...input, launch: id }, transfer));
  }

  $effect(() => { if (thread && launch.receipt?.firstCommand) holdFirst(scope, thread, launch.receipt.firstCommand, prompt); });

  function differentThread(): void {
    scope.files.clear();
    launch.acknowledge();
    node = null;
    hubTarget = null;
    selected = null;
    access = '';
    creating = false;
    projectName = '';
    prompt = '';
    void loadTargets();
  }

  $effect(() => { if (!locked && !loaded) untrack(() => { void loadTargets(); }); });

  $effect(() => {
    untrack(() => { void launch.refresh(); });
    return watchRemote(() => { void launch.refresh(); });
  });

  $effect(() => {
    if (connection === 'connected') untrack(() => { void launch.refresh(); if (loaded && !thread) void loadTargets(); });
  });

</script>

<svelte:window ononline={() => { offline = false; if (!starting) void loadTargets(); }} onoffline={() => { offline = true; }} />

<section class="new-conversation" aria-label="Start a conversation">
  {#if starting}
    <PhoneProject target={starting.target} task={starting.task} {scope}
      cancel={() => { starting = null; }}
      open={(target, sent) => {
        starting = null;
        if (sent) { scope.files.clear(); prompt = ''; projectName = ''; }
        else if (prompt.trim()) failure = 'Check command delivery before trying again.';
        openNode?.({ ...target, conversations: scope.conversations });
      }} />
  {:else}
  <header class="chat-header">
    <button type="button" class="icon-button" aria-label={startProject || creating ? "Back to Code" : "History"} onclick={() => onhistory(creating)}><CodeIcon name={startProject || creating ? "arrow-left" : "panel-left"} size="lg" /></button>
    <h1 id="remote-launch-title">{creating ? (node && suggestions.includes(projectName.trim()) ? 'Saved project' : 'New project') : 'Anima Code'}</h1>
    {#if creating}
      <SavedProjects {nodes} {projects} {machines} {scope} {chooseNode} bind:name={projectName} disabled={locked || fetching || sharing || scope.files.files.length > 0} />
    {:else}
    <button type="button" class="icon-button" aria-label="New thread" disabled={locked || launch.pending} onclick={differentThread}><CodeIcon name="square-pen" size="lg" /></button>
    {/if}
  </header>

  {#if thread !== null}
    <p role="status">Thread started on the {hubTarget ? 'hub' : 'computer'}.</p>
    {#if launch.receipt?.firstCommand}<FirstCommand {api} {scope} id={launch.receipt.firstCommand} />{/if}
    <a href={resolve(`/code?thread=${encodeURIComponent(thread)}`)} class="remote-link" onclick={() => { launch.acknowledge(); }}>Open thread</a>
  {:else if launch.completed && launch.receipt !== null}
    <p role="status">{launchMessage(launch.receipt)}</p>
    <FormButton size="lg" onclick={differentThread}>Start a different thread</FormButton>
  {:else}
    <LaunchProgress {launch} {offline} {failure} {fetching} {connection} {loadTargets} />
    {#if setup}
      <ConnectProject computers={() => { choosing = true; }} refresh={() => { void loadTargets(); }} />
    {:else}
    {#if !creating}<div class="welcome"><h2>What can I help with?</h2></div>{/if}
    {#if creating && (selected || node)}
      <ProjectFields {selected} {node} {scope} {machines} {roots} {nodes} {parents} {suggestions} {validName} {locked} {fetching}
        {newProject} {chooseNode} bind:projectName bind:sharedSource bind:sharing />
    {:else}
    <div class="project-context">
      <button class="project-chip" type="button" aria-label="Project and access" onclick={() => { choosing = true; }}>
        <CodeIcon name="monitor" size="md" /><span>{hubTarget ? hubTarget.persistWorkspace ? 'Hub · Saved' : 'Hub' : selected === null ? 'Computer' : machines.get(selected.device) ?? 'Computer'}</span>
      </button>
      <button class="project-chip" type="button" aria-label="Choose project" onclick={() => { choosing = true; }}>
        <CodeIcon name="folder" size="md" /><span>{hubTarget ? hubTarget.project : selected === null ? 'Choose project' : selected.folder.split('/').filter(Boolean).at(-1)}</span>
      </button>
      {#if roots.length > 0 || nodes.length > 0}
        <button class="project-chip" type="button" disabled={locked || fetching || scope.files.files.length > 0} onclick={beginProject}><CodeIcon name="plus" />New project</button>
      {/if}
    </div>
    {/if}
    {/if}
    <PromptComposer files={node || selected || scope.files.files.length ? scope.files : undefined} expanded start={creating} {resume} placeholder={resume ? 'Optional message' : creating ? 'Describe what to build' : 'Describe a task or ask a question'} bind:value={prompt} label="First prompt" action={resume ? 'Open project' : launch.canReenter ? 'Resubmit start' : 'Start thread'} {ready} {locked} submit={start}>
      {#if upload.message}<span role="status">{upload.message}</span>
      {:else if setup}
        <span class="access-label">Draft a message while you connect</span>
      {:else if creating}
        <span class="access-label">Supervised</span>
      {:else}
      <button class="agent-chip" type="button" aria-label="Choose agent and access" onclick={() => { choosing = true; }}>
        {agent ? programName(agent) : 'Choose agent'}<CodeIcon name="chevron-down" />
      </button>
      {#if access !== ''}<span class="access-label">{accessLabel}</span>{/if}
      {/if}
    </PromptComposer>
    <LaunchOptions bind:choosing bind:selected bind:hubTarget bind:access bind:prompt {setup} {onnodes} {targets}
      {machines} {scope} {locked} {fetching} {failure} {loadTargets} />

    {#if sleeping.length && !locked}<Offline computers={sleeping} refresh={loadTargets} busy={fetching} />{/if}
  {/if}
  {/if}
</section>

<style>
  .new-conversation { scroll-margin-block-start: var(--space-2); display: flex; flex-direction: column; gap: var(--space-3); min-inline-size: 0; min-block-size: calc(100dvh - var(--phone-bar-block-size, 0px) - var(--safe-block-start, 0px) - var(--space-8)); }
  .chat-header { display: flex; align-items: center; gap: var(--space-3); }
  h1 { margin: 0 auto 0 0; overflow-wrap: anywhere; font-size: var(--text-xl); font-weight: var(--weight-medium); }

  .icon-button { display: grid; place-items: center; min-inline-size: var(--target-min-touch); min-block-size: var(--target-min-touch); border: 0; border-radius: var(--radius-pill); background: var(--surface-raised); color: var(--text); cursor: pointer; }
  .welcome { display: grid; place-items: center; flex: 1; min-block-size: calc(var(--space-16) * 4); text-align: center; }

  .welcome h2 { margin: 0; font-size: var(--text-2xl); font-weight: var(--weight-medium); }
  .project-chip { max-inline-size: 60%; padding-inline: var(--space-3); display: inline-flex; align-items: center; gap: var(--space-2); min-block-size: var(--target-min-touch); border: 0; border-radius: var(--radius-pill); color: var(--text); background: var(--surface-raised); font: inherit; cursor: pointer; }
  .project-context { display: flex; flex-wrap: wrap; gap: var(--space-2); }
  .project-chip span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .agent-chip { display: inline-flex; align-items: center; gap: var(--space-2); min-block-size: var(--target-min-touch); padding-inline: var(--space-3); border: 0; border-radius: var(--radius-pill); background: var(--surface-base); color: var(--text); font: inherit; }
  .access-label { overflow-wrap: anywhere; display: inline-block; padding-inline-start: var(--space-2); font-size: var(--text-sm); }
</style>
