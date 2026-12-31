<script lang="ts">
  import { resolve } from '$app/paths';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import type { DnsDialog, DomainsStore } from '../store.svelte';
  import AccountDetails from './AccountDetails.svelte';
  import ChangeReview from './ChangeReview.svelte';
  import ConnectForm from './ConnectForm.svelte';
  import { changeQuestion } from './draft';
  import RecordForm from './RecordForm.svelte';

  /** The dialogs of the domains, one at a time. */
  const { dns, origin, onconnected }: { dns: DomainsStore; origin: string; onconnected: () => void } = $props();
  const dialog = $derived(dns.dialog);
  const account = $derived(dialog?.kind === 'manage' ? dns.accounts.find((each) => each.id === dialog.account) : undefined);

  function titleOf(shown: DnsDialog | null): string {
    switch (shown?.kind) {
      case 'choose': return 'Connect a domain';
      case 'connect': return `Connect ${shown.provider.name}`;
      case 'manage': return account?.provider.name ?? 'DNS account';
      case 'record': return shown.draft.replaces === null ? 'Add a DNS record' : 'Change a DNS record';
      case 'review': return changeQuestion(shown.change);
      case undefined: return '';
    }
  }

  function close(): void {
    dns.dialog = null;
  }

  function connected(): void {
    close();
    onconnected();
  }
</script>

<Modal open={dialog !== null} title={titleOf(dialog)} onClose={close} closeOnScrim={false} dismissible reflow solid lowered>
  <div class="content">
  {#if dialog?.kind === 'choose'}
    <div class="choices">
      {#each dns.providers as provider (provider.key)}
        <button type="button" tabindex="0" onclick={() => { dns.dialog = { kind: 'connect', provider, replaces: null }; }}>
          <span><b>{provider.name}</b><small>See all your domains</small></span><Icon name="carbon:chevron-right" size="sm" />
        </button>
      {/each}
      <a href={resolve('/hosting/routes/domain')} onclick={close}>
        <span><b>Another DNS provider</b><small>You add the records yourself</small></span><Icon name="carbon:chevron-right" size="sm" />
      </a>
    </div>
  {:else if dialog?.kind === 'connect'}
    <ConnectForm {dns} provider={dialog.provider} replaces={dialog.replaces} ondone={connected} onclose={close} />
  {:else if dialog?.kind === 'manage' && account}
    <AccountDetails {dns} {account} onclose={close} />
  {:else if dialog?.kind === 'record'}
    <RecordForm {dns} domain={dialog.domain} draft={dialog.draft} problem={dialog.problem} onclose={close} />
  {:else if dialog?.kind === 'review'}
    {#key dialog.change.id}<ChangeReview {dns} change={dialog.change} {origin} onclose={close} />{/key}
  {/if}
  </div>
</Modal>

<style>
  .content { display: contents; }

  @media (max-width: 767.98px) {
    .content { --control-md: var(--target-min-touch); }
  }

  .choices { display: grid; gap: var(--space-2); }

  :is(button, a) {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-4);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-control);
    background: var(--surface-raised);
    color: var(--text);
    font: inherit;
    text-align: start;
    text-decoration: none;
    cursor: pointer;
  }

  :is(button, a):hover { background: var(--surface-hover); }
  :is(button, a):focus-visible { outline: var(--border-focus) solid var(--focus-ring); outline-offset: var(--border-thin); }
  span { display: grid; gap: var(--space-1); }
  b { font-weight: var(--weight-medium); }
  small { color: var(--text-secondary); font-size: var(--text-sm); }
</style>
