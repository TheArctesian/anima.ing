<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { HubError } from '$lib/hub/hub';
  import AccountRow from './AccountRow.svelte';
  import type { Account, CloudApi, Server } from './api';
  import ConnectAccount from './ConnectAccount.svelte';
  import ImportServer from './import/ImportServer.svelte';
  import { isPending } from './offer';
  import ServerOrder from './ServerOrder.svelte';
  import ServerRow from './ServerRow.svelte';

  interface Props {
    api: CloudApi;
    /** Called when a server came into Devices or went out of it. */
    onchanged: () => void;
    pollMs?: number;
  }

  const { api, onchanged, pollMs = 5000 }: Props = $props();
  let accounts = $state.raw<readonly Account[] | null>(null);
  let servers = $state.raw<readonly Server[]>([]);
  let problem = $state<HubError | null>(null);
  let view = $state<'list' | 'connect' | 'order' | 'import'>('list');
  /** The account that gets new credentials; null for a new account. */
  let renewed = $state.raw<Account | null>(null);
  const pending = $derived(servers.some(isPending));

  async function loadServers(): Promise<void> {
    const answer = await api.servers();
    if (!answer.ok) {
      problem = answer.error;
      return;
    }
    const joined = (list: readonly Server[]) => list.filter((server) => server.state === 'JOINED').length;
    const more = joined(answer.value) > joined(servers) && accounts !== null;
    servers = answer.value;
    problem = null;
    if (more) onchanged();
  }

  async function load(): Promise<void> {
    await loadServers();
    const answer = await api.accounts();
    if (answer.ok) accounts = answer.value;
    else problem = answer.error;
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
    if (!pending) return undefined;
    const timer = setInterval(() => void loadServers(), pollMs);
    return () => { clearInterval(timer); };
  });
</script>

{#if view === 'connect'}
  <ConnectAccount {api} replaces={renewed} ondone={finished} oncancel={() => { show('list'); }} />
{:else if view === 'order' && accounts !== null}
  <ServerOrder {api} {accounts} ondone={finished} oncancel={() => { show('list'); }} />
{:else if view === 'import' && accounts !== null}
  <ImportServer {api} {accounts} ondone={finished} oncancel={() => { show('list'); }} />
{:else}
  <div class="cloud">
    {#if problem !== null}
      <p role="alert">{problem.message}</p>
      <FormButton onclick={() => void load()}>Try again</FormButton>
    {:else if accounts === null}
      <p role="status">Reading your cloud accounts…</p>
    {/if}
    {#if accounts?.length === 0}
      <p>Connect your own account at Hetzner, DigitalOcean, Vultr, AWS, Azure, Google Cloud, OVHcloud or Proxmox. Anima then makes servers in it that join this hub, and can add the servers that it has already. Your provider bills you.</p>
    {/if}
    {#if servers.length > 0}
      <h3>Servers</h3>
      <ul>
        {#each servers as server (server.id)}
          <ServerRow {server} {api} ondeleted={() => { onchanged(); void load(); }} onchanged={() => void loadServers()} />
        {/each}
      </ul>
    {/if}
    {#if accounts !== null && accounts.length > 0}
      <h3>Accounts</h3>
      <ul>
        {#each accounts as account (account.id)}
          <AccountRow {account} {api} onrenew={() => { show('connect', account); }} onchanged={() => void load()} />
        {/each}
      </ul>
    {/if}
    {#if accounts !== null}
      <div class="actions">
        {#if accounts.length > 0}<FormButton tone="primary" onclick={() => { show('order'); }}>New server</FormButton>
          <FormButton onclick={() => { show('import'); }}>Import server</FormButton>{/if}
        <FormButton tone={accounts.length > 0 ? 'secondary' : 'primary'} onclick={() => { show('connect'); }}>Connect account</FormButton>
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

  [role='alert'] {
    color: var(--status-down);
  }
</style>
