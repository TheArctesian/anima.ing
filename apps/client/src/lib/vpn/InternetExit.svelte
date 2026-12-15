<script lang="ts">
  import { onMount } from 'svelte';
  import { changeExit, supportsExit, type ExitStatus } from '$lib/desktop/link/exit';
  import { readLink } from '$lib/desktop/link/shell';
  import CopyText from '$lib/forms/copy/CopyText.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import CloudExit from './CloudExit.svelte';
  import Input from '$lib/forms/input/Input.svelte';

  let available = $state(false);
  let status = $state<ExitStatus>({ action: 'stop', value: '' });
  let mode = $state<'connect' | 'offer'>('connect');
  let key = $state('');
  let entry = $state('');
  let error = $state('');
  let busy = $state(false);

  async function refresh(): Promise<void> {
    if (busy) return;
    try {
      const current = await changeExit('status');
      if (!busy) status = current;
    } catch {
      error = 'Could not read the local exit status.';
    }
  }

  async function run(action: ExitStatus['action']): Promise<void> {
    if (busy) return;
    busy = true;
    error = '';
    try {
      status = await changeExit(action, entry.trim());
      entry = '';
    } catch {
      error = action === 'connect' ? 'Check the exit code and make sure port 1080 is free.' : 'Could not change the exit. Check the device key and network.';
    } finally {
      busy = false;
    }
  }

  onMount(() => {
    if (!supportsExit()) return;
    available = true;
    void readLink().then((result) => {
      if (result.ok) key = result.value.publicKey ?? '';
    });
    void refresh();
    const timer = setInterval(() => void refresh(), 5000);
    return () => clearInterval(timer);
  });
</script>

{#if available}
  <details>
    <summary>Internet exit · {status.action === 'stop' ? 'Off' : status.action === 'offer' ? 'Sharing' : 'Proxy running'}</summary>
    <div class="body">
      {#if status.action === 'stop'}
        <div class="actions">
          {#each ['connect', 'offer'] as choice (choice)}
            <FormButton tabindex={0} aria-pressed={mode === choice} aria-disabled={busy} tone={mode === choice ? 'secondary' : 'ghost'} onclick={() => {
              mode = choice === 'offer' ? 'offer' : 'connect';
              entry = '';
              error = '';
            }}>{choice === 'offer' ? 'Share this connection' : 'Use another node'}</FormButton>
          {/each}
        </div>
        {#if mode === 'connect' && key === ''}
          <p>Join a hub and start Anima Link to use another node.</p>
        {:else}
          {#if mode === 'connect'}
            <CopyText label="Give this device key to the exit node" text={key} />
            <Input type="password" aria-label="Exit code" placeholder="Paste the exit code" autocomplete="off" bind:value={entry} />
          {:else}
            <p>Allow one device to send internet traffic through this computer. Sites will see this computer’s IP address.</p>
            <Input aria-label="Allowed device key" placeholder="Paste the device key" autocomplete="off" bind:value={entry} />
          {/if}
          <div>
            <FormButton tabindex={0} tone="primary" {busy} pendingLabel="Starting" aria-disabled={!entry.trim()} onclick={() => void run(mode)}>
              {mode === 'connect' ? 'Start proxy' : 'Create exit code'}
            </FormButton>
          </div>
        {/if}
      {:else}
        {#if status.action === 'offer'}
          <CopyText label="Send this private code to the allowed device" text={status.value} shown="••••••••" />
        {:else}
          <CopyText label="SOCKS5 proxy for apps on this computer" text={status.value} />
          <p>Only apps configured to use this proxy send traffic through the exit. Enable proxy DNS in those apps.</p>
        {/if}
        <div><FormButton tabindex={0} {busy} pendingLabel="Stopping" onclick={() => void run('stop')}>{status.action === 'offer' ? 'Stop sharing' : 'Stop proxy'}</FormButton></div>
      {/if}
      <CloudExit />
      {#if error}<p role="alert">{error}</p>{/if}
    </div>
  </details>
{/if}

<style>
  details { margin-block-start: var(--space-4); border-block-start: var(--border-thin) solid var(--border-subtle); }
  summary { padding-block: var(--space-3); cursor: pointer; font-weight: var(--weight-medium); }
  .body { display: grid; gap: var(--space-3); grid-template-columns: minmax(0, 1fr); }
  .actions { display: flex; gap: var(--space-2); flex-wrap: wrap; }
  p { margin: 0; color: var(--text-secondary); font-size: var(--text-sm); }
  [role='alert'] { color: var(--status-down); }
</style>
