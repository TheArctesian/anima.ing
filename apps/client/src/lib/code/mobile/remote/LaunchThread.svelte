<script lang="ts">
  import { resolve } from '$app/paths';
  import { untrack } from 'svelte';
  import { programName } from '$lib/agent-threads/thread';
  import type { Mode } from '$lib/agent-threads/live/run';
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { Connection } from '$lib/hub/hub';
  import type { CommandReceipt, RemoteCodeApi, StartTarget } from '../api';
  import type { RecoveryScope } from './recovery';
  import { followReceipt, watchRemote } from './receipt.svelte';
  import { commandMessage, commandWaiting, confirmedThread, launchAcknowledgement, launchMessage, launchWaiting, remoteError } from './status';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import ConnectProject from '../setup/ConnectProject.svelte';
  import DesktopWorkspace from '../setup/DesktopWorkspace.svelte';
  import WorkspaceOptions from '../setup/WorkspaceOptions.svelte';
  import Computers from '../setup/Computers.svelte';
  import TargetPicker from '../setup/TargetPicker.svelte';
  import PromptComposer from './PromptComposer.svelte';
  import CodeIcon from '$lib/code/icons/CodeIcon.svelte';
  import './controls.css';

  let offline = $state(typeof navigator !== 'undefined' && !navigator.onLine);

  interface Props {
    api: RemoteCodeApi;
    scope: RecoveryScope;
    machines: ReadonlyMap<string, string>;
    connection: Connection;
    onnodes?: (() => void) | undefined;
    onhistory: () => void;
  }

  const { api, scope, machines, connection, onhistory, onnodes }: Props = $props();
  const launch = untrack(() => followReceipt(
    (id) => api.launch(id),
    { waiting: launchWaiting, acknowledge: launchAcknowledgement },
    { scope, key: scope.key('launch') },
  ));
  let targets = $state.raw<readonly StartTarget[]>([]);
  let selected = $state.raw<StartTarget | null>(null);
  let hubTarget = $state<{ project: string; program: StartTarget['program']; persistWorkspace?: true } | null>(null);
  const agent = $derived(hubTarget?.program ?? selected?.program);
  let access = $state<Mode | ''>('');
  let prompt = $state(untrack(() => scope.draft('')));
  $effect(() => { scope.saveDraft('', thread === null ? prompt : ''); });
  const accessLabel = $derived(access === 'ask' ? 'Supervised' : access === 'accept_edits' ? 'Accept edits' : access === 'plan' ? 'Plan' : access === 'full_access' ? 'Full access' : 'Choose access');
  let fetching = $state(false);
  let failure = $state('');
  let loaded = $state(false);
  let choosing = $state(false);
  let first = $state.raw<CommandReceipt | null>(null);
  const thread = $derived(launch.receipt === null ? null : confirmedThread(launch.receipt));
  const locked = $derived(launch.blocked);
  const setup = $derived(loaded && !locked && !launch.pending && connection === 'connected'
    && !offline && failure === '' && targets.length === 0 && hubTarget === null);
  const ready = $derived(!offline && connection === 'connected' && !locked && !fetching
    && (hubTarget !== null || selected !== null) && access !== '' && prompt.trim() !== '');

  function dedicated(target: StartTarget): boolean {
    return /^Anima-Workspaces(?:-\d+)?$/.test(target.folder.split('/').at(-1) ?? '');
  }

  function targetKey({ device, project, folder, program }: StartTarget): string {
    return JSON.stringify([device, project, folder, program]);
  }

  async function loadTargets(): Promise<void> {
    if (fetching || locked) return;
    fetching = true;
    failure = '';
    const result = await api.targets();
    fetching = false;
    loaded = true;
    if (!result.ok) {
      targets = [];
      selected = null;
      if (!hubTarget) access = '';
      failure = remoteError(result.error);
      return;
    }
    if (hubTarget) { targets = result.value; return; }
    const last = selected === null ? scope.target : targetKey(selected);
    targets = result.value;
    selected = targets.find((target) => targetKey(target) === last) ?? null;
    if (selected === null) access = '';
    else if (dedicated(selected)) access = 'ask';
  }

  function start(event: SubmitEvent): void {
    event.preventDefault();
    if (!ready || access === '') return;
    if (hubTarget) {
      const input = { ...hubTarget, device: null, hubLoad: true, access: 'ask', prompt };
      void launch.start((id) => api.startHub({ ...input, launch: id }));
      return;
    }
    if (selected === null) return;
    const { device, project, folder, program, expiresAt } = selected;
    if (!(Date.parse(expiresAt) > Date.now())) {
      void loadTargets().then(() => {
        if (failure === '') failure = 'The target expired. Choose a current target and try again.';
      });
      return;
    }
    const input = { device, project, folder, program, access, prompt };
    void launch.start((id) => api.start({ ...input, launch: id }));
  }

  function differentThread(): void {
    launch.acknowledge();
    hubTarget = null;
    selected = null;
    access = '';
    prompt = '';
    void loadTargets();
  }

  $effect(() => {
    if (!locked && !loaded) untrack(() => { void loadTargets(); });
  });

  $effect(() => {
    untrack(() => { void launch.refresh(); });
    return watchRemote(() => { void launch.refresh(); });
  });

  $effect(() => {
    if (connection === 'connected') untrack(() => { void launch.refresh(); });
  });

  $effect(() => {
    const command = thread === null ? null : launch.receipt?.firstCommand;
    if (command == null) return;
    let active = true;
    let checking = false;
    let settled = false;
    async function readFirst(id: string): Promise<void> {
      if (checking || settled) return;
      checking = true;
      const authorized = await scope.authorize();
      const result = authorized.ok ? await api.command(id) : authorized;
      checking = false;
      if (!active) return;
      first = result.ok ? result.value : null;
      settled = result.ok && !commandWaiting(result.value);
    }
    void readFirst(command);
    const remove = watchRemote(() => { void readFirst(command); });
    return () => {
      active = false;
      remove();
    };
  });
</script>

<svelte:window ononline={() => { offline = false; }} onoffline={() => { offline = true; }} />

<section class="new-conversation" aria-labelledby="remote-launch-title">
  <header class="chat-header">
    <button type="button" class="icon-button" aria-label="History" onclick={onhistory}><CodeIcon name="panel-left" size="lg" /></button>
    <h1 id="remote-launch-title">Anima <span>Code</span></h1>
    <button type="button" class="icon-button" aria-label="New thread" disabled={locked || launch.pending} onclick={differentThread}><CodeIcon name="square-pen" size="lg" /></button>
  </header>

  {#if thread !== null}
    <p role="status">Thread started on the {hubTarget ? 'hub' : 'computer'}.</p>
    {#if first !== null}<p role="status">First prompt · {commandMessage(first)}</p>{/if}
    <a href={resolve(`/code?thread=${encodeURIComponent(thread)}`)} class="remote-link" onclick={() => { launch.acknowledge(); }}>Open thread</a>
  {:else if launch.completed && launch.receipt !== null}
    <p role="status">{launchMessage(launch.receipt)}</p>
    <FormButton size="lg" onclick={differentThread}>Start a different thread</FormButton>
  {:else}
    {#if setup}
      <ConnectProject computers={() => { choosing = true; }} refresh={() => { void loadTargets(); }} />
    {:else}
    <div class="welcome">
      <h2>What can I help with?</h2>
    </div>
    <div class="project-context">
      <button class="project-chip" type="button" aria-label="Project and access" onclick={() => { choosing = true; }}>
        <CodeIcon name="monitor" size="md" /><span>{hubTarget ? hubTarget.persistWorkspace ? 'Hub · Saved' : 'Hub' : selected === null ? 'Computer' : machines.get(selected.device) ?? 'Computer'}</span>
      </button>
      <button class="project-chip" type="button" aria-label="Choose project" onclick={() => { choosing = true; }}>
        <CodeIcon name="folder" size="md" /><span>{hubTarget ? hubTarget.project : selected === null ? 'Choose project' : selected.folder.split('/').filter(Boolean).at(-1)}</span>
      </button>
    </div>
    {/if}
    <PromptComposer expanded placeholder="Describe a task or ask a question" bind:value={prompt} label="First prompt" action={launch.canReenter ? 'Resubmit start' : 'Start thread'} {ready} {locked} submit={start}>
      {#if setup}
        <span class="access-label">Draft a message while you connect</span>
      {:else}
      <button class="agent-chip" type="button" aria-label="Choose agent and access" onclick={() => { choosing = true; }}>
        {agent ? programName(agent) : 'Choose agent'}<CodeIcon name="chevron-down" />
      </button>
      {#if access !== ''}<span class="access-label">{accessLabel}</span>{/if}
      {/if}
    </PromptComposer>
    <Modal open={choosing} title={setup ? 'Choose workspace' : 'Project & agent'} onClose={() => { choosing = false; }} dismissible solid>
      <div class="remote-control code-project setup-fields">

      <WorkspaceOptions {onnodes} disabled={locked || fetching} choose={(project, program, keep) => {
        selected = null;
        hubTarget = keep ? { project, program, persistWorkspace: true } : { project, program };
        access = 'ask';
        choosing = false;
      }} />
      {#if !fetching}<Computers {targets} expanded={setup} />{/if}
      {#if targets.length > 0}
        <TargetPicker {targets} {machines} {selected} disabled={locked || fetching} choose={(target) => {
          hubTarget = null;
          if (selected !== target) access = dedicated(target) ? 'ask' : '';
          selected = target;
          scope.rememberTarget(targetKey(target));
        }} />
      {#if !hubTarget}
      {#if !selected || !dedicated(selected)}
      <label>
        Requested access
        <select bind:value={access} disabled={locked || selected === null || fetching}>
          <option value="">Choose access</option>
          <option value="ask">Supervised</option>
          <option value="accept_edits">Accept edits</option>
          {#if selected?.program === 'claude_code'}<option value="plan">Plan</option>{/if}
          <option value="full_access">Full access</option>
        </select>
      </label>
      {#if access === 'full_access'}
        <p class="remote-note">The agent can run commands without asking. Anima does not stop what it does with the computer’s tools.</p>
      {/if}
      {/if}
      {#if selected && dedicated(selected)}
        {#key targetKey(selected)}
          <DesktopWorkspace disabled={locked || fetching} prepare={(instruction) => {
            access = 'ask';
            prompt = prompt ? instruction + '\n\n' + prompt : instruction;
            choosing = false;
          }} />
        {/key}
      {/if}
      {/if}
      {:else if fetching}
        <p role="status">Looking for shared projects…</p>
      {:else}
        <p role="status">{failure || 'No desktop is offering a folder right now. Check that Code is enabled on the computer.'}</p>
      {/if}
      <div class="remote-actions">
        {#if !setup}<FormButton size="lg" disabled={fetching || (!hubTarget && selected === null) || access === ''} onclick={() => { choosing = false; }}>Done</FormButton>{/if}
        <FormButton size="lg" tone="ghost" disabled={locked || fetching} onclick={() => { void loadTargets(); }}>Refresh targets</FormButton>
      </div>
      </div>
    </Modal>

    {#if offline}
      <p role="status">This phone is offline. Check Wi-Fi or mobile data.</p>
    {:else if failure !== ''}
      <p role="status">{failure}</p>
    {:else if fetching}
      <p role="status">Loading targets…</p>
    {:else if connection !== 'connected'}
      <p role="status">Waiting for the hub…</p>
    {/if}

    {#if launch.receipt !== null}
      <p role="status">{launchMessage(launch.receipt)}</p>
    {:else if launch.busy}
      <p role="status">Checking the start…</p>
    {/if}
    {#if launch.error !== null}
      <p role="status">{remoteError(launch.error)}</p>
    {/if}
    {#if launch.pending}
      {#if launch.canReenter}
        <p class="remote-note">Re-enter the target, access and prompt to submit using the original start ID.</p>
      {:else}
        <p class="remote-note">You can close this form and check the same start again from Code.</p>
      {/if}
      <FormButton size="lg" disabled={launch.busy} onclick={() => { void launch.refresh(); }}>Check start status</FormButton>
      {#if launch.canRetry}
        <FormButton size="lg" onclick={() => { void launch.retry(); }}>Retry same start</FormButton>
      {/if}
    {/if}
  {/if}
</section>

<style>
  .new-conversation { display: flex; flex-direction: column; gap: var(--space-3); min-inline-size: 0; min-block-size: calc(100dvh - var(--phone-bar-block-size, 0px) - var(--safe-block-start, 0px) - var(--space-8)); }
  .chat-header { display: flex; align-items: center; gap: var(--space-3); }
  h1 { margin: 0 auto 0 0; font-size: var(--text-lg); font-weight: var(--weight-medium); }
  h1 span { color: var(--text-secondary); font-weight: var(--weight-regular); }
  .icon-button { display: grid; place-items: center; min-inline-size: var(--target-min-touch); min-block-size: var(--target-min-touch); border: 0; border-radius: var(--radius-pill); background: var(--surface-raised); color: var(--text); cursor: pointer; }
  .welcome { display: grid; place-items: center; flex: 1; min-block-size: calc(var(--space-16) * 4); text-align: center; }
  .welcome h2 { margin: 0; font-size: var(--text-2xl); font-weight: var(--weight-medium); }
  .project-chip { max-inline-size: 60%; padding-inline: var(--space-3); display: inline-flex; align-items: center; gap: var(--space-2); min-block-size: var(--target-min-touch); border: 0; border-radius: var(--radius-pill); color: var(--text); background: var(--surface-raised); font: inherit; cursor: pointer; }
  .project-context { display: flex; gap: var(--space-2); }
  .project-chip span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .agent-chip { display: inline-flex; align-items: center; gap: var(--space-2); min-block-size: var(--target-min-touch); padding-inline: var(--space-3); border: 0; border-radius: var(--radius-pill); background: var(--surface-base); color: var(--text); font: inherit; }
  .access-label { display: inline-block; padding-inline-start: var(--space-2); font-size: var(--text-sm); }
  .setup-fields { margin: 0; padding: 0; border: 0; background: transparent; }
  .new-conversation > p { margin: 0; color: var(--text-secondary); font-size: var(--text-sm); }
</style>
