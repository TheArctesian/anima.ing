<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { HubResult } from '$lib/hub/hub';
  import type { VncCredentialSource } from '$lib/hub/generated/graphql';
  import Icon from '$lib/icons/Icon.svelte';
  import type { DaemonAnswer, DaemonWatch } from '$lib/devices/screen-sharing/daemon';

  interface Props {
    /** K1 `credentialStored`: the client never receives the password itself (LVS-005). */
    stored: boolean;
    source: VncCredentialSource | null;
    /** Absent when the device has no daemon that can make one. */
    onNewPassword?: ((watch: DaemonWatch) => Promise<DaemonAnswer>) | undefined;
    onRemove: () => Promise<HubResult<unknown>>;
  }

  const { stored, source, onNewPassword, onRemove }: Props = $props();
  let run = 0;
  let busy = $state(false);
  let status = $state('');
  let problem = $state<string | null>(null);

  $effect(() => () => {
    run += 1;
  });

  /** LVS-006: the daemon makes the password and the hub stores it; nothing is typed here. */
  async function makeNew(): Promise<void> {
    if (busy || onNewPassword === undefined) return;
    const mine = ++run;
    busy = true;
    problem = null;
    status = '';
    const answer = await onNewPassword({
      current: () => mine === run,
      pending: (text) => {
        status = text;
      },
    });
    if (answer.kind === 'dropped') return;
    busy = false;
    status = answer.kind === 'set' ? answer.text : '';
    problem = answer.kind === 'failed' ? answer.text : null;
  }

  async function remove(): Promise<void> {
    if (busy) return;
    busy = true;
    const result = await onRemove();
    busy = false;
    problem = result.ok ? null : result.error.message;
  }
</script>

<div class="secret">
  <span class="label">Password</span>
  <div class="stored">
    {#if stored}
      <span class="state"><Icon name="carbon:locked" size="sm" />Stored</span>
      <span class="quiet">{source === 'DAEMON' ? 'The computer manages this password.' : 'in the hub, encrypted'}</span>
    {:else}
      <span class="quiet">Not stored</span>
    {/if}
    <span class="grow"></span>
    {#if onNewPassword !== undefined}
      <FormButton size="sm" {busy} onclick={() => void makeNew()}>Make a new password</FormButton>
    {/if}
    {#if stored}
      <FormButton size="sm" tone="ghost" aria-disabled={busy} onclick={() => void remove()}>Remove</FormButton>
    {/if}
  </div>
  <p class="status" role="status">{status}</p>
  <p class="problem" role="alert">{problem ?? ''}</p>
</div>

<style>
  .secret {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    grid-column: 1 / -1;
    min-inline-size: 0;
  }

  .label {
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .stored {
    box-sizing: border-box;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
    min-block-size: var(--control-md);
    padding: var(--border-focus) var(--space-1) var(--border-focus) var(--space-3);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    font-size: var(--text-sm);
  }

  .state {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    color: var(--status-up-text);
  }

  .quiet {
    color: var(--text-tertiary);
  }

  .grow {
    flex: 1;
  }

  .status,
  .problem {
    margin: 0;
    padding-inline-start: var(--space-2);
    border-inline-start: var(--border-focus) solid transparent;
    font-size: var(--text-sm);
  }

  .status {
    color: var(--text-secondary);
  }

  .problem:not(:empty) {
    border-inline-start-color: var(--status-down);
  }

  .status:empty,
  .problem:empty {
    display: none;
  }
</style>
