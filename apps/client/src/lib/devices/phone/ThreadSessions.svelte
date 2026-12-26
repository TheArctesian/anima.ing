<script lang="ts">
  import { onDestroy } from 'svelte';
  import { useHub } from '$lib/hub/context';
  import { useSessions } from '$lib/sessions/sessions.svelte';
  import type { SessionProtocol } from '$lib/sessions/tabs';
  import { press } from '$lib/motion/roles/press';
  import { connectProtocols, hasWaysIn } from '../actions/actions';
  import { threadComputer } from './api';

  const { thread, device }: { thread: string; device: string } = $props();
  const hub = useHub();
  const sessions = useSessions();
  let active = true;
  let pending = $state<{ protocol: SessionProtocol; viewOnly: boolean }>();
  let error = $state('');
  onDestroy(() => { active = false; });

  async function read() {
    const result = await hub.request(threadComputer, { thread, device });
    if (!result.ok) return null;
    const summary = result.value.agentThread?.summary;
    const target = result.value.device;
    if (summary?.id !== thread || summary.onHub || summary.deviceId !== device) return null;
    return target?.id === device && hasWaysIn(target) ? target : null;
  }

  async function open(protocol: SessionProtocol, button: HTMLButtonElement, viewOnly = false): Promise<void> {
    if (pending) return;
    pending = { protocol, viewOnly };
    error = '';
    const origin = button.getBoundingClientRect();
    const target = await read();
    if (!active) return;
    pending = undefined;
    if (!target || !connectProtocols(target).includes(protocol) || hub.status.current.connection !== 'connected') {
      error = 'Could not verify this session. Reopen the computer details to try again.';
      return;
    }
    sessions.openSession({
      deviceId: target.id, deviceName: target.name, os: target.os, protocol, origin,
      ...(target.distribution ? { distribution: target.distribution } : {}),
      ...(viewOnly ? { viewOnly: true } : {}),
    });
  }
</script>

{#await read()}
  <p role="status">Checking sessions…</p>
{:then target}
  {#if target}
    <div class="ways">
      {#each connectProtocols(target) as protocol (protocol)}
        <div class="pair">
        {#if protocol !== 'SSH'}
          <button type="button" disabled={!!pending} aria-busy={pending?.protocol === protocol && pending.viewOnly} onclick={(event) => void open(protocol, event.currentTarget, true)} {@attach press()}>View {protocol}</button>
        {/if}
        <button type="button" disabled={!!pending} aria-busy={pending?.protocol === protocol && !pending.viewOnly} onclick={(event) => void open(protocol, event.currentTarget)} {@attach press()}>
          {protocol === 'SSH' ? 'SSH terminal' : `Control ${protocol}`}
        </button>
        </div>
      {/each}
    </div>
  {:else}
    <p role="status">Computer unavailable</p>
  {/if}
{/await}
{#if error}<p role="alert">{error}</p>{/if}

<style>
  .ways, .pair {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: var(--space-2);
  }

  .ways {
    margin-block-start: var(--space-2);
  }

  button {
    min-block-size: var(--target-min-touch);
    padding-inline: var(--space-3);
    border: 0;
    border-radius: var(--radius-control);
    background: var(--surface-raised);
    color: var(--text);
    font: inherit;
    cursor: pointer;
  }

  button:disabled {
    cursor: wait;
    opacity: var(--opacity-disabled);
  }

  button[aria-busy='true'] {
    opacity: 1;
    background: var(--surface-selected);
    color: var(--accent);
    box-shadow: inset 0 0 0 var(--border-thin) currentColor;
  }
</style>
