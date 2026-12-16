<script lang="ts">
  import { onDestroy, onMount, untrack } from 'svelte';
  import { useHub } from '$lib/hub/context';
  import type { RecoveryScope } from '../../mobile/remote/recovery';
  import { nodeCodeApi } from '../api';
  import { NodeSession } from '../session.svelte';
  import ProviderLogin from '../ProviderLogin.svelte';
  import type { Workspace } from '../receipts';
  import { current, prepare, projectId, type Destination, type OpenNode, type Setup } from './phone';
  import '../nodes.css';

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
  let workspace = $state.raw<Workspace>();
  let status = $state('Connecting to your computer…');
  let error = $state('');
  let sending = $state(false);
  let setup: Setup;

  async function connect() {
    try {
      const project = target.project;
      const key = 'anima.phone.workspace:' + JSON.stringify([hub.address.http, scope.account, device, program, ...(target.source ? [target.source] : []), ...(project ? ['project', project] : [])]);
      setup = {
        api, device, signal: stop.signal, storage: localStorage,
        key, ...(project ? { project: await projectId(JSON.stringify([scope.account, device, program, target.source, project])),
          label: { name: project, program, ...(target.source ? { source: target.source } : {}) } } : {}),
        authorize: async () => (await scope.authorize()).ok,
        progress: (text) => { status = text; },
      };
      workspace = await prepare(setup);
    } catch (cause) {
      error = cause instanceof Error ? cause.message : 'Unable to connect to this workspace.';
    }
  }

  async function launch(row: Workspace) {
    if (sending || stop.signal.aborted) return;
    sending = true;
    status = 'Starting your project…';
    try {
      const fresh = await current(setup, row.workspace, row.generation);
      if (!fresh?.enabled || stop.signal.aborted) {
        throw new Error('Workspace access changed. Check the node and try again.');
      }
      const session = new NodeSession(api, localStorage, 'anima-code-node:' + hub.address.origin);
      await session.refresh();
      if (stop.signal.aborted) return;
      if (session.error || !await setup.authorize() || stop.signal.aborted) {
        throw new Error(session.error || 'Your account changed. Return to Code and try again.');
      }
      const accepted = await session.send(device, fresh, {
        call: 'start', program, folder: '/home/agent/workspace', mode: 'ask',
        model: null, effort: null, prompt: task, worktree: false,
      });
      if (!stop.signal.aborted) open({ ...target, workspace: fresh.workspace, generation: fresh.generation }, accepted);
    } catch (cause) {
      error = cause instanceof Error ? cause.message : 'Check command delivery in Code.';
    }
  }
  onMount(() => { void connect(); });
  onDestroy(() => stop.abort());
</script>

<section aria-label="Start project">
  <button class="node-secondary" type="button" onclick={cancel}>{sending && !error ? 'Close and check progress later' : 'Back to project'}</button>
  <h2>{target.name}</h2>
  {#if error}<p role="alert">{error}</p>
  {:else if !workspace || sending}<p role="status">{status}</p>{/if}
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
