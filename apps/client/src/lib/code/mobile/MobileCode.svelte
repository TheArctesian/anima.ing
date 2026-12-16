<script lang="ts">
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import { untrack } from 'svelte';
  import { page } from '$app/state';
  import { devicesApi } from '$lib/devices/client';
  import { useHub } from '$lib/hub/context';
  import { mobileCodeApi, remoteCodeApi } from './api';
  import ThreadConversation from './ThreadConversation.svelte';
  import ThreadInbox from './ThreadInbox.svelte';
  import LaunchThread from './remote/LaunchThread.svelte';
  import { onReturn } from './live.svelte';
  import { recoveryScope, type RecoveryScope } from './remote/recovery';

  import type { OpenNode } from '../nodes/workspace/phone';
  const { onnodes, openNode }: { onnodes?: () => void; openNode?: (node: OpenNode) => void } = $props();
  const hub = useHub();
  const api = mobileCodeApi(hub);
  const remote = remoteCodeApi(hub);
  const connection = $derived(hub.status.current.connection);
  let history = $state(false);
  let scope = $state.raw<RecoveryScope | null>(null);
  const startLabel = $derived(scope?.hasLaunch() ? 'Check previous start' : 'New thread');
  const id = $derived(page.url.searchParams.get('thread'));
  /** The start of a new thread, behind the compose button of the Code tab (Code v6). */
  const composing = $derived(page.url.searchParams.has('new'));
  let machines = $state.raw<ReadonlyMap<string, string>>(new Map());

  let edge: Touch | undefined;
  function begin(event: TouchEvent): void {
    const touch = event.touches[0];
    edge = event.touches.length === 1 && touch && touch.clientX < 24 ? touch : undefined;
  }
  function finish(event: TouchEvent): void {
    const start = edge;
    edge = undefined;
    const end = event.changedTouches[0];
    if (!start || !end || start.identifier !== end.identifier || event.touches.length > 0) return;
    if ((composing || id !== null) && !document.querySelector('[role="dialog"], dialog[open]')
      && end.clientX - start.clientX > 72 && Math.abs(end.clientY - start.clientY) < 40) openHistory();
  }

  function openHistory(project = false): void {
    if (composing && id === null && (project || page.url.searchParams.has("project"))) void goto(resolve('/code'));
    else history = true;
  }
  function openProject(): void {
    history = false;
    void goto(resolve('/code?new&project'));
  }
  function openStart(): void {
    history = false;
    if (!composing || id !== null) void goto(resolve('/code?new'));
  }

  $effect(() => {
    let active = true;
    void devicesApi(hub).deviceHosts().then((result) => {
      if (active && result.ok) machines = new Map(result.value.map((device) => [device.id, device.name]));
    });
    return () => { active = false; };
  });

  $effect(() => {
    let active = true;
    let checking = false;
    async function refreshOperator(): Promise<void> {
      if (checking) return;
      checking = true;
      const result = await remote.operator();
      checking = false;
      if (!active) return;
      const account = result.ok ? result.value?.id : undefined;
      if (scope?.active === true && account === scope.account) return;
      if (!result.ok && result.error.code !== 'UNAUTHENTICATED' && result.error.code !== 'FORBIDDEN') return;
      scope?.close();
      scope = account === undefined ? null : recoveryScope(hub.address.http, account, remote, () => {
        history = false;
        scope = null;
      });
    }
    untrack(() => { void refreshOperator(); });
    const stop = onReturn(() => { void refreshOperator(); });
    return () => {
      active = false;
      stop();
      scope?.close();
    };
  });
</script>

<div class="mobile-code" role="group" aria-label="Code workspace" ontouchstart={begin} ontouchend={finish} ontouchcancel={() => { edge = undefined; }}>
  {#if id === null}
    {#if scope !== null && composing}
      {#key scope}
        <LaunchThread {openNode} startProject={page.url.searchParams.has('project')} {onnodes} api={remote} {scope} {machines} {connection} onhistory={openHistory} />
      {/key}
    {:else}
      {#key scope}
        <ThreadInbox newProject={scope && !scope.hasLaunch() ? openProject : undefined} {api} {remote} {scope} {connection} {machines} {onnodes} {startLabel} compose={scope === null ? undefined : openStart} />
      {/key}
    {/if}
  {:else}
    {#key id}
      <ThreadConversation {api} {remote} {scope} {id} {machines} {connection} onhistory={openHistory} />
    {/key}
  {/if}
  <Modal open={history} title="History" onClose={() => { history = false; }} dismissible solid>
    <div class="code-history">
      <ThreadInbox {api} {remote} {scope} {connection} {machines} onnodes={onnodes && id === null ? () => { history = false; onnodes(); } : undefined} {startLabel} onopen={() => { history = false; }} compose={scope === null ? undefined : openStart} />
    </div>
  </Modal>
</div>

<style>
  .mobile-code {
    inline-size: 100%;
    max-inline-size: 48rem;
    min-inline-size: 0;
    margin-inline: auto;
  }
</style>
