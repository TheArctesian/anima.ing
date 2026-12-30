<script lang="ts">
  import CodeIcon from '../../icons/CodeIcon.svelte';
  import '../disclosure/summary.css';
  import { onDestroy } from 'svelte';
  import { useHub } from '$lib/hub/context';
  import { wakeApi } from '$lib/sessions/wake/api';
  import type { InboxNode } from '../../nodes/api';

  const { computers, refresh, busy }: {
    computers: readonly InboxNode[];
    refresh: () => Promise<void>;
    busy: boolean;
  } = $props();
  const api = wakeApi(useHub());
  let checking = $state('');
  let message = $state('');
  let warningFor = $state('');
  // A manual refresh may remove only the woken computer and leave this disclosure mounted.
  $effect(() => {
    if (warningFor && !computers.some(item => item.id === warningFor)) {
      message = '';
      warningFor = '';
    }
  });
  let closed = false;
  onDestroy(() => { closed = true; });

  async function wake(computer: InboxNode) {
    if (checking || !computer.macAddress) return;
    checking = computer.id;
    warningFor = '';
    message = '';
    const result = await api.wakeDevice(computer.id);
    if (!result.ok) {
      checking = '';
      warningFor = computer.id;
      message = result.error.message;
      return;
    }
    message = 'Wake request sent. Checking for ' + computer.name + '…';
    for (let count = 0; count < 6; count++) {
      await new Promise((resolve) => setTimeout(resolve, 5000));
      if (closed) return;
      await refresh();
      if (!computers.some((item) => item.id === computer.id)) {
        message = 'Check available projects for ' + computer.name + '.';
        checking = '';
        return;
      }
    }
    warningFor = computer.id;
    message = 'Still offline. Check the computer’s power and network, then refresh.';
    checking = '';
  }
</script>

<details>
  <summary class="code-phone-disclosure"><span>Offline computers ({computers.length})</span><CodeIcon name="chevron-down" /></summary>
  {#each computers as computer (computer.id)}
    <div>
      <span>{computer.name} · Offline</span>
      {#if computer.macAddress}
        <button type="button" disabled={busy || !!checking} onclick={() => void wake(computer)}>Wake {computer.name}</button>
      {/if}
    </div>
  {/each}
  <button type="button" disabled={busy} onclick={() => void refresh()}>Refresh computers</button>
  {#if message}<p role="status">{message}</p>{/if}
</details>

<style>
  details { min-inline-size: 0; overflow-wrap: anywhere; }
  details > :is(div, button) { margin-block-start: var(--space-2); }
  div { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: var(--space-2); }
  button { cursor: pointer; min-block-size: var(--target-min-touch); align-content: center; }
  button { color: var(--text); background: var(--surface-raised); font: inherit; padding-inline: var(--space-3); border: var(--border-thin) solid var(--border-subtle); border-radius: var(--radius-md); max-inline-size: 100%; overflow-wrap: anywhere; }
</style>
