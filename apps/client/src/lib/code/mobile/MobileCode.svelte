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

  const { onnodes }: { onnodes?: () => void } = $props();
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

  function openHistory(): void { history = true; }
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
      scope = account === undefined ? null : recoveryScope(hub.address.http, account, remote);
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

<div class="mobile-code">
  {#if id === null}
    {#if scope !== null && composing}
      {#key scope}
        <LaunchThread api={remote} {scope} {machines} {connection} onhistory={openHistory} />
      {/key}
    {:else}
      {#key scope}
        <ThreadInbox {api} {remote} {scope} {connection} {machines} {onnodes} {startLabel} compose={scope === null ? undefined : openStart} />
      {/key}
    {/if}
  {:else}
    {#key id}
      <ThreadConversation {api} {remote} {scope} {id} {machines} {connection} onhistory={openHistory} />
    {/key}
  {/if}
  <Modal open={history} title="History" onClose={() => { history = false; }} dismissible solid>
    <div class="code-history">
      <ThreadInbox {api} {remote} {scope} {connection} {machines} {onnodes} {startLabel} onopen={() => { history = false; }} compose={scope === null ? undefined : openStart} />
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
