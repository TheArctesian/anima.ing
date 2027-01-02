<script lang="ts">
  import ActionLink from '$lib/forms/ActionLink.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import ConfirmModal from '$lib/forms/modal/ConfirmModal.svelte';
  import type { HubResult } from '$lib/hub/hub';
  import Companion from './Companion.svelte';
  import type { ReadingAccounts } from './reading.svelte';
  import { canRefresh, isLocal, meaningOf, type ReadingAccount } from './providers';

  const { reading, account }: { reading: ReadingAccounts; account: ReadingAccount } = $props();
  let asking = $state(false);
  let failure = $state('');
  const code = $derived(account.state === 'waiting' && reading.approval?.id === account.id ? reading.approval.code : null);

  async function refresh(): Promise<void> {
    failure = '';
    const answer = await reading.manage({ action: 'refresh', id: account.id });
    if (!answer.ok) failure = answer.error.message;
  }

  async function disconnect(): Promise<HubResult<unknown>> {
    const answer = await reading.manage({ action: 'disconnect', id: account.id });
    if (answer.ok) asking = false;
    return answer;
  }
</script>

<li>
  <div>
    <b>{account.label}</b>
    <p class:fault={meaningOf(account).attention}>{meaningOf(account).words}</p>
    {#if account.checked}<p>Last read {new Date(account.checked).toLocaleString()}</p>{/if}
    {#if code !== null}
      <p>Enter <strong>{code}</strong> at Hardcover to approve reading access.</p>
    {/if}
  </div>
  <div class="actions">
    {#if code !== null}<ActionLink primary size="sm" icon="carbon:launch" href="https://hardcover.app/link" target="_blank" rel="noopener noreferrer">Open Hardcover</ActionLink>{/if}
    <FormButton size="sm" aria-label="Refresh {account.label}" aria-disabled={reading.busy || !canRefresh(account)} onclick={() => void refresh()}>Refresh</FormButton>
    <FormButton size="sm" tone="danger" aria-label="Disconnect {account.label}" aria-disabled={reading.busy} onclick={() => { asking = true; }}>Disconnect</FormButton>
  </div>
  {#if isLocal(account)}<Companion {account} />{/if}
  {#if failure !== ''}<p class="fault" role="alert">{failure}</p>{/if}
</li>

<ConfirmModal
  open={asking}
  title="Disconnect {account.label}?"
  body={`The hub stops reading ${account.provider} and forgets what it holds for this account. The books and films that you saved stay.${isLocal(account) ? ' Then stop the companion on your computer. Its command with --forget removes its local profile: copy that command first.' : ''}`}
  confirmLabel="Disconnect"
  onConfirm={disconnect}
  onCancel={() => { asking = false; }}
/>

<style>
  li {
    display: grid;
    gap: var(--space-2);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  p {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .fault {
    color: var(--status-down-text);
  }
</style>
