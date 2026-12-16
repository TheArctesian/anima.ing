<script lang="ts">
  import type { Connection } from '$lib/hub/hub';
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { LaunchReceipt } from '../api';
  import type { followReceipt } from '../remote/receipt.svelte';
  import { launchMessage, remoteError } from '../remote/status';

  const { launch, offline, failure, fetching, connection }: {
    launch: ReturnType<typeof followReceipt<LaunchReceipt>>;
    offline: boolean;
    failure: string;
    fetching: boolean;
    connection: Connection;
  } = $props();
</script>

{#if offline}
  <p role="status">This phone is offline. Check Wi-Fi or mobile data.</p>
{:else if failure !== ''}
  <p role="status">{failure}</p>
{:else if fetching}
  <p role="status">Looking for computers…</p>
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
<style>
  p { margin: 0; color: var(--text-secondary); font-size: var(--text-sm); }
</style>
