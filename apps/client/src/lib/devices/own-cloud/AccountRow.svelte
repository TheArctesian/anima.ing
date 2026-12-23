<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import ConfirmModal from '$lib/forms/modal/ConfirmModal.svelte';
  import type { HubResult } from '$lib/hub/hub';
  import AccountLimits from './AccountLimits.svelte';
  import type { Account, CloudApi } from './api';
  import { spendingOf } from './offer';

  interface Props {
    account: Account;
    api: Pick<CloudApi, 'disconnect' | 'limit'>;
    onrenew: () => void;
    /** The account was disconnected, or its limits changed. */
    onchanged: () => void;
  }

  const { account, api, onrenew, onchanged }: Props = $props();
  let asking = $state(false);
  let limiting = $state(false);

  async function disconnect(): Promise<HubResult<unknown>> {
    const answer = await api.disconnect(account.id);
    if (answer.ok) {
      asking = false;
      onchanged();
    }
    return answer;
  }
</script>

<li>
  <div>
    <b>{account.label}</b>
    {#if account.label !== account.provider.name}<p>{account.provider.name}</p>{/if}
    <p>{spendingOf(account)}</p>
    {#if account.state === 'FAILING'}<p class="fault">{account.fault}</p>{/if}
  </div>
  <div class="actions">
    <FormButton size="sm" aria-expanded={limiting} aria-label="Limits of {account.label}" onclick={() => { limiting = !limiting; }}>Limits</FormButton>
    <FormButton size="sm" aria-label="New credentials for {account.label}" onclick={onrenew}>New credentials</FormButton>
    <FormButton size="sm" tone="ghost" aria-label="Disconnect {account.label}" onclick={() => { asking = true; }}>Disconnect</FormButton>
  </div>
  {#if limiting}
    <AccountLimits {account} {api} ondone={() => { limiting = false; onchanged(); }} oncancel={() => { limiting = false; }} />
  {/if}
</li>

<ConfirmModal
  open={asking}
  title="Disconnect {account.label}?"
  body="This hub forgets the credentials. The servers stay at {account.provider.name}, which bills them, and in Devices. Anima can then not delete them, also not at the time that you chose."
  confirmLabel="Disconnect"
  onConfirm={disconnect}
  onCancel={() => { asking = false; }}
/>

<style>
  li {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2) var(--space-3);
    align-items: start;
    justify-content: space-between;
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
    color: var(--status-down);
  }
</style>
