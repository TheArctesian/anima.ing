<script lang="ts">
  import { onDestroy, tick } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import { useHub } from '$lib/hub/context';
  import { phoneReceiptApi, type TestPhoneReceipt } from '../../phone-receipts/api';

  const { id, generation, onConfirmed }: { id: string; generation: number; onConfirmed: () => void } = $props();
  const api = phoneReceiptApi(useHub());
  let receipt = $state<TestPhoneReceipt>();
  let busy = $state(false);
  let notice = $state('');
  let heading = $state<HTMLHeadingElement>();
  let area = $state<HTMLDivElement>();
  let destroyed = false;
  onDestroy(() => { destroyed = true; });

  async function review(): Promise<void> {
    if (busy) return;
    busy = true;
    notice = '';
    const answer = await api.read({ id, generation });
    if (destroyed) return;
    busy = false;
    receipt = answer.ok ? answer.value.deviceLeasePhoneCleanupReceipt ?? undefined : undefined;
    if (receipt === undefined) notice = 'The exact cleanup receipt is unavailable.';
    else {
      await tick();
      heading?.focus();
    }
  }

  async function confirm(): Promise<void> {
    if (busy || receipt === undefined) return;
    busy = true;
    notice = '';
    const answer = await api.confirm({ id, generation }, receipt.id);
    if (destroyed) return;
    busy = false;
    if (!answer.ok) {
      notice = 'The hub could not confirm this receipt. Retry to check the same receipt.';
      return;
    }
    receipt = undefined;
    onConfirmed();
  }

  async function close(): Promise<void> {
    receipt = undefined;
    await tick();
    area?.querySelector('button')?.focus();
  }
</script>

<div class="cleanup" bind:this={area}>
  {#if receipt === undefined}
    <FormButton size="sm" tone="ghost" disabled={busy} onclick={() => void review()}>Review cleanup</FormButton>
  {:else}
    <h3 bind:this={heading} tabindex="-1">Removed by this lease</h3>
    {#if receipt.removed.length === 0}
      <p>The lease added no apps or files.</p>
    {:else}
      <ul>
        {#each receipt.removed as item (item.kind + item.label)}
          <li>{item.kind === 'APP' ? 'App' : 'File'} · {item.label}</li>
        {/each}
      </ul>
    {/if}
    <FormButton size="sm" disabled={busy} onclick={() => void confirm()}>Confirm cleanup</FormButton>
    <FormButton size="sm" tone="ghost" disabled={busy} onclick={() => void close()}>Close receipt</FormButton>
  {/if}
  {#if notice !== ''}<p role="status">{notice}</p>{/if}
</div>

<style>
  .cleanup { margin-block-start: var(--space-2); overflow-wrap: anywhere; }
  h3, p { font-size: inherit; margin-block: var(--space-1); }
</style>
