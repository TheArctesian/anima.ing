<script lang="ts">
  import { interrupted as marker } from '../../mobile/recovery/project';
  import { onDestroy, onMount, untrack } from 'svelte';
  import { useHub } from '$lib/hub/context';
  import type { RecoveryScope } from '../../mobile/remote/recovery';
  import { transfer } from '../files/transfer';
  import { nodeCodeApi } from '../api';
  import { NodeSession } from '../session.svelte';
  import ProviderLogin from '../ProviderLogin.svelte';
  import type { Workspace } from '../receipts';
  import { preferredModel, validModel } from './preference/model';
  import { current, prepare, projectId, SetupDisconnected, type Destination, type OpenNode, type Setup } from './phone';
  import '../nodes.css';
  import { usePage } from '$lib/page/workspace/context';

  const panelPage = usePage();

  const { target, task, scope, cancel, open }: {
    target: Destination;
    task: string;
    scope: RecoveryScope;
    cancel: () => void;
    open: (node: OpenNode, sent: boolean) => void;
  } = $props();
  const hub = useHub();
  const api = nodeCodeApi(hub);
  const stop = new AbortController();
  const { device, program } = untrack(() => target);
  const model = untrack(() => preferredModel(scope, target));
  const local = model.startsWith('@');
  let workspace = $state.raw<Workspace>();
  let status = $state('Connecting to your computer…');
  let error = $state('');
  let sending = $state(false);
  let setup: Setup;
  let interrupted = $state(false);
  let connecting = false;
  let beforeSend: Workspace | undefined;

  function resume() {
    if (!panelPage.active || document.hidden || !interrupted || connecting || sending || !scope.active || stop.signal.aborted) return;
    if (beforeSend) void launch(beforeSend);
    else if (!workspace) void connect();
  }

  async function connect() {
    connecting = true;
    interrupted = false;
    error = '';
    status = 'Connecting to your computer…';
    try {
      if (!validModel(model)) throw new Error('Enter a valid model ID before starting a session.');
      const project = target.project;
      const key = 'anima.phone.workspace:' + JSON.stringify([hub.address.http, scope.account, device, program, ...(target.source ? [target.source] : []), ...(project ? ['project', project] : [])]);
      setup = {
        api, device, signal: stop.signal, storage: localStorage,
        key, ...(project ? { project: await projectId(JSON.stringify([scope.account, device, program, target.source, project])),
          label: { name: project, program, ...(target.source ? { source: target.source } : {}) } } : {}),
        connection: () => scope.authorize(),
        authorize: async () => {
          const owner = await scope.authorize();
          if (!owner.ok && owner.error.code === 'unreachable') throw new SetupDisconnected('Waiting for your connection…');
          return owner.ok;
        },
        progress: (text) => { status = text; },
      };
      const row = await prepare(setup);
      if (stop.signal.aborted) return;
      verifySelection(row);
      if (!task.trim() && row.session) {
        scope.saveDraft(marker, '');
        open({ ...target, workspace: row.workspace, generation: row.generation }, false);
        return;
      }
      if (local && row.session) {
        throw new Error('This workspace already has a session. Open it without a prompt or choose a new project for this local model.');
      }
      if (local || canReuse(row)) {
        await launch(row);
        return;
      }
      workspace = row;
    } catch (cause) {
      interrupted = cause instanceof SetupDisconnected;
      error = cause instanceof Error ? cause.message : 'Unable to connect to this workspace.';
    } finally { connecting = false; }
  }

  function verifySelection(row: Workspace) {
    const grant = row.sharing?.[program];
    if ((row.session && row.session.program !== program) || (!local && grant && grant.source !== target.source)) {
      throw new Error('The project uses a different sign-in or provider. Open it from Saved projects.');
    }
  }

  function canReuse(row: Workspace) {
    const grant = row.sharing?.[program];
    return !!target.source && grant?.source === target.source && grant.available
      && Date.parse(grant.expiresAt) > Date.now() + 60000;
  }

  function verifyDelivery(row: Workspace, fresh: Workspace) {
    verifySelection(fresh);
    if (local && fresh.session) throw new Error('Check the active session before sending your draft.');
    const grant = fresh.sharing?.[program];
    if (fresh.session?.request !== row.session?.request || fresh.session?.pending) {
      throw new Error('The conversation changed. Open the saved project before sending your draft.');
    }
    if (!local && ((target.source && !grant) || (grant && (!grant.available || !(Date.parse(grant.expiresAt) > Date.now()))))) {
      throw new Error('Sign-in access changed. Go back and reconnect before sending your draft.');
    }
  }

  async function revalidate(row: Workspace) {
    const fresh = await checkWorkspace(row);
    if (!await setup.authorize() || stop.signal.aborted) {
      throw new Error('Your account changed. Return to Code and try again.');
    }
    verifyDelivery(row, fresh);
  }

  async function attach(row: Workspace) {
    if (!scope.files.files.length) return {};
    return transfer({
      api, device, workspace: row, thread: row.session?.request ?? null, signal: stop.signal, progress: setup.progress,
      verifyUpload: () => revalidate(row),
    }, scope.files.files);
  }

  async function authorizedSession(fresh: Workspace) {
    const session = new NodeSession(api, localStorage, 'anima-code-node:' + hub.address.origin);
    await session.refresh();
    if (session.error || !await setup.authorize() || stop.signal.aborted) {
      throw new Error(session.error || 'Your account changed. Return to Code and try again.');
    }
    if (fresh.session || scope.files.files.length) {
      await api.messageTerms({ device, program });
      await revalidate(fresh);
    }
    return session;
  }

  async function checkWorkspace(row: Workspace): Promise<Workspace> {
    const fresh = await current(setup, row.workspace, row.generation);
    if (!fresh?.enabled || stop.signal.aborted) {
      throw new Error('Workspace access changed. Check the node and try again.');
    }
    return fresh;
  }

  async function launch(row: Workspace) {
    if (sending || stop.signal.aborted) return;
    sending = true;
    interrupted = false;
    error = '';
    beforeSend = undefined;
    let safe = true;
    status = 'Starting your project…';
    try {
      const fresh = await checkWorkspace(row);
      verifyDelivery(row, fresh);
      if (!task.trim()) {
        scope.saveDraft(marker, '');
        open({ ...target, model, workspace: fresh.workspace, generation: fresh.generation }, false);
        return;
      }
      const session = await authorizedSession(fresh);
      // From the first file or command onwards delivery can be uncertain.
      // Recover using the existing receipts. Never replay the submission.
      safe = false;
      const upload = await attach(fresh);
      if (stop.signal.aborted) return;
      status = 'Sending your first prompt…';
      const accepted = await session.send(device, fresh, fresh.session ? {
        call: 'send', thread: fresh.session.request, text: task, skills: [], attachments: [], ...upload,
      } : {
        ...upload,
        call: 'start', program, folder: '/home/agent/workspace', mode: 'ask',
        model: model || null, effort: null, prompt: task, worktree: false,
      });
      if (!accepted && session.rejected) throw new Error(session.error);
      if (!stop.signal.aborted) finish(session, fresh, accepted);
    } catch (cause) {
      if (safe && cause instanceof SetupDisconnected && !stop.signal.aborted) {
        beforeSend = row;
        interrupted = true;
        sending = false;
      }
      error = cause instanceof Error ? cause.message : 'Check command delivery in Code.';
    }
  }
  function finish(session: NodeSession, row: Workspace, accepted: boolean) {
    const intent = session.intents.at(-1);
    if (accepted && intent) {
      const draft = scope.conversations.forThread(device, row.workspace, row.generation, row.session?.request ?? null);
      draft.queued(intent.request, task, scope.files.files);
    }
    if (accepted) scope.saveDraft(marker, '');
    open({ ...target, model, workspace: row.workspace, generation: row.generation }, accepted);
  }
  onMount(() => {
    if (target.project) scope.saveDraft(marker, JSON.stringify(target));
    void connect();
    window.addEventListener('online', resume);
    document.addEventListener('visibilitychange', resume);
    const timer = setInterval(() => { if (navigator.onLine) resume(); }, 30000);
    return () => {
      clearInterval(timer);
      window.removeEventListener('online', resume);
      document.removeEventListener('visibilitychange', resume);
    };
  });
  onDestroy(() => stop.abort());
</script>

<section aria-label="Start project">
  <button class="node-secondary" type="button" onclick={() => { if (!sending) scope.saveDraft(marker, ''); cancel(); }}>{sending && !error ? 'Close and check progress later' : 'Back to project'}</button>
  <h2>{target.name}</h2>
  {#if error}<p role="alert">{error}</p>
  {:else if !workspace || sending}<p role="status">{status}</p>{/if}
  {#if interrupted}<button type="button" class="node-secondary" onclick={resume}>Retry connection</button>{/if}
  {#if workspace && !sending && !error}
    {@const row = workspace}
    <ProviderLogin {api} {device} workspace={row} provider={program} source={target.source} onready={() => { void launch(row); }} />
  {/if}
</section>

<style>
  section { display: grid; grid-template-columns: minmax(0, 1fr); gap: var(--space-3); overflow-wrap: anywhere; }
  section > button { justify-self: start; }
  section :global(:is(button, input, a)) { min-block-size: var(--target-min-touch); box-sizing: border-box; max-inline-size: 100%; }
  section :global(:is(form, label, .node-provider)) { display: grid; grid-template-columns: minmax(0, 1fr); gap: var(--space-2); }
  section :global(input) { min-inline-size: 0; font-size: max(1rem, var(--text-lg)); }
  h2 { font-size: var(--text-xl); font-weight: var(--weight-medium); }
  h2, p { margin: 0; }
</style>
