<script lang="ts">
  import type { Connection } from '$lib/hub/hub';
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { LaunchReceipt } from '../api';
  import type { followReceipt } from '../remote/receipt.svelte';
  import { launchMessage, remoteError } from '../remote/status';

  const { launch, offline, failure, fetching, connection, loadTargets }: {
    launch: ReturnType<typeof followReceipt<LaunchReceipt>>;
    offline: boolean;
    failure: string;
    fetching: boolean;
    connection: Connection;
    loadTargets: () => Promise<void>;
  } = $props();
  function reveal(element: HTMLElement) {
    element.closest('.new-conversation')?.scrollIntoView?.({ block: 'start' });
  }
</script>

{#if offline}
  <p role="status">This phone is offline. Check Wi-Fi or mobile data.</p>
{:else if failure !== ''}
  <p role="status" use:reveal>{failure}</p>
{:else if fetching}
  <p role="status">Looking for computers…</p>
{:else if connection !== 'connected'}
  <p role="status">Waiting for the hub…</p>
{/if}

{#if failure && !launch.pending && !launch.error && !offline}
  <FormButton size="lg" disabled={fetching || launch.busy} onclick={() => { void loadTargets(); }}>Refresh list</FormButton>
{/if}
{#if launch.receipt !== null}
  <p role="status">{launchMessage(launch.receipt)}</p>
{:else if launch.busy}
  <p role="status">Checking the start…</p>
{/if}
{#if launch.error !== null}
  <p role="status" use:reveal>{remoteError(launch.error)}</p>
  {#if !launch.pending && launch.error.code === 'INTERNAL' && launch.error.reason === 'target_unavailable'}
    <FormButton size="lg" disabled={fetching || launch.busy || offline} onclick={() => {
      launch.dismissTargetError();
      void loadTargets();
    }}>Refresh list</FormButton>
  {/if}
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
