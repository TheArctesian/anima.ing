<script lang="ts">
  import Interrupted from './recovery/Interrupted.svelte';
  import { checkpoint } from './recovery/checkpoint';
  import { capabilities } from '$lib/platform/platform';
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import { untrack } from 'svelte';
  import { usePage } from '$lib/page/workspace/context';
  const page = usePage();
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
    if (!page.active) return;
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

  let backup = $state.raw<ReturnType<typeof checkpoint>>();
  let warning = $state('');
  $effect(() => { backup?.changed(); });

  $effect(() => {
    let active = true;
    let checking = false;
    async function loadDrafts(next: RecoveryScope) {
      if (!capabilities().deviceLink || typeof indexedDB === 'undefined') return;
      const store = checkpoint(next, (value) => { if (active && next.active) warning = value; });
      await store.load();
      if (active) backup = store;
    }
    async function refreshOperator(): Promise<void> {
      if (checking) return;
      checking = true;
      const result = await remote.operator();
      if (!active) return;
      checking = false;
      const account = result.ok ? result.value?.id : undefined;
      if (scope?.active === true && account === scope.account) return;
      if (!result.ok && result.error.code !== 'UNAUTHENTICATED' && result.error.code !== 'FORBIDDEN') return;
      backup?.forget();
      backup = undefined;
      scope?.close();
      scope = null;
      warning = '';
      if (!account) return;
      const next = recoveryScope(hub.address.http, account, remote, () => {
        backup?.forget();
        backup = undefined;
        history = false;
        scope = null;
      });
      checking = true;
      await loadDrafts(next);
      checking = false;
      if (!active) { next.close(); return; }
      scope = next;
    }
    untrack(() => { void refreshOperator(); });
    const stop = onReturn(() => { void refreshOperator(); });
    return () => {
      active = false;
      stop();
      backup?.flush();
      scope?.close();
    };
  });
</script>

<svelte:window onpagehide={() => backup?.flush()} />
<svelte:document onvisibilitychange={() => { if (document.hidden) backup?.flush(); }} />
{#if warning}<p role="status">{warning}</p>{/if}
<div class="mobile-code" role="group" aria-label="Code workspace" ontouchstart={begin} ontouchend={finish} ontouchcancel={() => { edge = undefined; }}>
  {#if id === null}
    {#if scope !== null && composing}
      {#key scope}
        <LaunchThread {openNode} startProject={page.url.searchParams.has('project')} {onnodes} api={remote} {scope} {machines} {connection} onhistory={openHistory} />
      {/key}
    {:else}
      {#key scope}
        {#if scope && !scope.hasLaunch()}<Interrupted {scope} review={openProject} />{/if}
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

  :global(.surface:has(.code-history) > h2) {
    min-block-size: max(var(--space-8), var(--target-min-touch));
  }

  :global(.surface:has(.code-history) > [data-dismiss]) {
    min-inline-size: var(--target-min-touch);
    min-block-size: var(--target-min-touch);
  }

  /* Preserve both system insets while giving the list room for a whole row at large text. */
  @media (height <= 28rem) {
    :global(.frame:has(.code-history)) {
      padding-block: calc(var(--safe-block-start) + var(--space-1)) calc(var(--safe-block-end) + var(--space-1));
    }

    :global(.surface:has(.code-history)) {
      padding-block: var(--space-2);
      gap: var(--space-2);
    }

    :global(.surface:has(.code-history) > [data-dismiss]) { inset-block-start: var(--space-2); }
  }
</style>
