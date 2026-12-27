<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { CommandReceipt } from '../api';
  import type { followReceipt } from './receipt.svelte';
  import { commandMessage, remoteError } from './status';

  interface Props {
    action: ReturnType<typeof followReceipt<CommandReceipt>>;
    label: string;
    offered: boolean;
    offline?: boolean;
    hasDraft?: boolean;
  }

  const { action, label, offered, offline = false, hasDraft = false }: Props = $props();
</script>

{#if action.receipt !== null}
  {#if action.receipt.state === 'refused' && !action.receipt.cause && offered && hasDraft && !action.blocked}
    <p class="recovery" role="status">{commandMessage(action.receipt)} <strong>Edit and resend.</strong></p>
  {:else}
    <p role="status">{label} · {commandMessage(action.receipt)}</p>
  {/if}
{:else if action.busy}
  <p role="status">{label} · Checking the action…</p>
{/if}
{#if action.error !== null}
  <p role="status">{label} · {remoteError(action.error)}</p>
{/if}
{#if action.canRetry}
  <FormButton size="lg" reflow disabled={offline} onclick={() => { void action.retry(); }}>Retry same {label.toLowerCase()}</FormButton>
{/if}

{#if action.pending}
  <FormButton size="lg" reflow disabled={offline || action.busy} onclick={() => { void action.refresh(); }}>Check {label.toLowerCase()} status</FormButton>
{/if}

{#if action.canReenter && offered}
  <p class="remote-note">Submit the {label.toLowerCase()} again to use its original request ID.</p>
{/if}

<style>
  .recovery {
    margin: 0;
    font-size: var(--text-sm);
    line-height: var(--leading-tight);
    color: var(--text-secondary);
    text-wrap: balance;
  }
  .recovery strong { color: var(--text); font-weight: var(--weight-medium); }
  @container phone-thread (inline-size < 12rem) {
    .recovery { font-size: var(--text-xs); }
  }
</style>
