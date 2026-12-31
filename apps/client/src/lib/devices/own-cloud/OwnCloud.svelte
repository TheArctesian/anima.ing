<script lang="ts">
  import { resolve } from '$app/paths';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import AccountRow from './accounts/AccountRow.svelte';
  import type { ComponentProps } from 'svelte';
  import type { Account, Provider } from './api';
  import ConnectAccount from './accounts/ConnectAccount.svelte';
  import ImportServer from './import/ImportServer.svelte';
  import type { OwnCloudState } from './own-cloud.svelte';
  import ServerOrder from './ServerOrder.svelte';
  import ServerRow from './ServerRow.svelte';

  interface Props {
    cloud: OwnCloudState;
    /** The accounts and servers of this provider only (ITG-011); without it, the servers of all, with a link to the accounts. */
    provider?: Provider;
    /** False while the page that holds it is out of sight: it then asks the hub nothing by itself. */
    active?: boolean;
    /** Where the credentials of a new connection can go too, on this computer. */
    also?: ComponentProps<typeof ConnectAccount>['also'];
    /** Called when a server came into Devices or went out of it. */
    onchanged?: () => void;
    /** Called when the person goes to the accounts in Settings. */
    onleave?: () => void;
    pollMs?: number;
  }

  const { cloud, provider, active = true, also, onchanged, onleave, pollMs = 5000 }: Props = $props();
  let view = $state<'list' | 'connect' | 'order' | 'import'>('list');
  /** The account that gets new credentials; null for a new account. */
  let renewed = $state.raw<Account | null>(null);
  const api = $derived(cloud.api);
  const accounts = $derived(cloud.accounts?.filter((account) => provider === undefined || account.provider.key === provider.key) ?? null);
  const servers = $derived(provider === undefined ? cloud.servers : cloud.servers.filter((server) => accounts?.some((account) => account.id === server.account.id)));

  async function loadServers(): Promise<void> {
    if (await cloud.loadServers()) onchanged?.();
  }

  async function load(): Promise<void> {
    if (await cloud.load()) onchanged?.();
  }

  function show(next: typeof view, account: Account | null = null): void {
    renewed = account;
    view = next;
  }

  function finished(): void {
    show('list');
    void load();
  }

  $effect(() => { void load(); });
  $effect(() => {
    if (!active || !cloud.pending) return undefined;
    const timer = setInterval(() => void loadServers(), pollMs);
    return () => { clearInterval(timer); };
  });
</script>

{#if view === 'connect' && provider !== undefined}
  <ConnectAccount {api} {provider} {also} replaces={renewed} ondone={finished} oncancel={() => { show('list'); }} />
{:else if view === 'order' && accounts !== null}
  <ServerOrder {api} {accounts} ondone={finished} oncancel={() => { show('list'); }} />
{:else if view === 'import' && accounts !== null}
  <ImportServer {api} {accounts} ondone={finished} oncancel={() => { show('list'); }} />
{:else}
  <div class="cloud">
    {#if cloud.problem !== null}
      <p role="alert">{cloud.problem.message}</p>
      <FormButton reflow onclick={() => void load()}>Try again</FormButton>
    {:else if accounts === null}
      <p role="status">Reading your cloud accounts…</p>
    {/if}
    {#if accounts?.length === 0 && provider !== undefined}
      <p>Anima makes servers in this account that join this hub, and can add the servers that it has already. Your provider bills you.</p>
      <ConnectAccount {api} {provider} {also} replaces={null} ondone={finished} />
    {:else if accounts?.length === 0}
      <p>Connect your own account at Hetzner, DigitalOcean, Vultr, AWS, Azure, Google Cloud, OVHcloud or Proxmox. Anima then makes servers in it that join this hub, and can add the servers that it has already. Your provider bills you.</p>
    {/if}
    {#if accounts !== null && accounts.length > 0 && provider !== undefined}
      <h3>{accounts.length === 1 ? 'Account' : 'Accounts'}</h3>
      <ul>
        {#each accounts as account (account.id)}
          <AccountRow {account} {api} onrenew={() => { show('connect', account); }} onchanged={() => void load()} />
        {/each}
      </ul>
    {/if}
    {#if servers.length > 0}
      <h3>Servers</h3>
      <ul>
        {#each servers as server (server.id)}
          <ServerRow {server} {api} ondeleted={() => { onchanged?.(); void load(); }} onchanged={() => void loadServers()} />
        {/each}
      </ul>
    {/if}
    {#if accounts !== null}
      <div class="actions">
        {#if accounts.length > 0}<FormButton reflow tone="primary" onclick={() => { show('order'); }}>New server</FormButton>
          <FormButton reflow onclick={() => { show('import'); }}>Import server</FormButton>{/if}
        {#if provider === undefined}
          <a href={resolve('/settings#settings-integrations')} onclick={() => onleave?.()}>{accounts.length > 0 ? 'Manage accounts' : 'Connect account'}<Icon name="carbon:arrow-right" size="sm" /></a>
        {:else if accounts.length > 0}
          <FormButton reflow onclick={() => { show('connect'); }}>Connect another account</FormButton>
        {/if}
      </div>
    {/if}
  </div>
{/if}

<style>
  .cloud,
  ul {
    display: grid;
    gap: var(--space-3);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  h3,
  p {
    margin: 0;
    font-size: var(--text-sm);
  }

  p {
    color: var(--text-secondary);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  a {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    min-block-size: var(--control-md);
    padding-inline: var(--space-2);
    color: var(--accent);
    text-decoration: none;
  }

  a:hover {
    text-decoration: underline;
  }

  @media (pointer: coarse) {
    a { min-block-size: var(--target-min-touch); }
  }

  [role='alert'] {
    color: var(--status-down);
  }
</style>
