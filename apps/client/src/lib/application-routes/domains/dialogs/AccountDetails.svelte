<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import ConfirmModal from '$lib/forms/modal/ConfirmModal.svelte';
  import type { HubResult } from '$lib/hub/hub';
  import { shownDate } from '../../route';
  import type { DnsAccount } from '../api';
  import type { DomainsStore } from '../store.svelte';

  const { dns, account, onclose }: { dns: DomainsStore; account: DnsAccount; onclose: () => void } = $props();
  let asking = $state(false);
  const fault = $derived(dns.faults[account.id] ?? account.fault);
  const provider = $derived(dns.providers.find((each) => each.key === account.provider.key));

  async function disconnect(): Promise<HubResult<unknown>> {
    const opened = dns.dialog;
    // The account leaves this dialog with the answer.
    const { name } = account.provider;
    const answer = await dns.disconnect(account.id);
    if (answer.ok) {
      dns.note = `${name} is disconnected.`;
      if (dns.dialog === opened) onclose();
    }
    return answer;
  }
</script>

<dl>
  <div><dt>Account</dt><dd>{account.label}</dd></div>
  <div><dt>Token</dt><dd>{fault ?? 'Works'}</dd></div>
  <div><dt>Connected</dt><dd>{shownDate(account.connectedAt)}</dd></div>
</dl>
<p>Anima asks before each DNS change, and changes only records it made.</p>
<div class="actions">
  {#if provider}<FormButton onclick={() => { dns.dialog = { kind: 'connect', provider, replaces: account.id }; }}>Replace the token</FormButton>{/if}
  <FormButton tone="danger" onclick={() => { asking = true; }}>Disconnect</FormButton>
</div>
<ConfirmModal
  open={asking}
  title="Disconnect {account.provider.name}?"
  body="The hub deletes the token of {account.label}, and the domains leave this page. Your routes keep working."
  lines={[`Delete the token at ${account.provider.name} too.`]}
  confirmLabel="Disconnect"
  onConfirm={disconnect}
  onCancel={() => { asking = false; }}
/>

<style>
  dl, dd, p { margin: 0; }
  dl { font-size: var(--text-sm); }
  dl div { display: flex; justify-content: space-between; gap: var(--space-4); padding-block: var(--space-2); }
  dl div + div { border-block-start: var(--border-thin) solid var(--border-subtle); }
  dt, p { color: var(--text-secondary); font-size: var(--text-sm); }
  dd { text-align: end; overflow-wrap: anywhere; }
  .actions { display: flex; flex-wrap: wrap; gap: var(--space-2); }
</style>
