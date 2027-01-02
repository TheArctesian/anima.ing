<script lang="ts">
  import { resolve } from '$app/paths';
  import FormButton from '$lib/forms/FormButton.svelte';
  import ActionLink from '$lib/forms/ActionLink.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import AccountRow from './accounts/AccountRow.svelte';
  import { type ComponentProps, untrack } from 'svelte';
  import type { Account, Provider } from './api';
  import ConnectAccount from './accounts/ConnectAccount.svelte';
  import ImportServer from './import/ImportServer.svelte';
  import { MOST_AT_ONCE } from './offer';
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
    /** An account that was connected just now in a different place: "New server" opens with it at once (CVM-035). */
    startWith?: string | undefined;
    /** What opens first when the hub has an account: the list, a new server, or the import of one (CVM-035). */
    opening?: 'list' | 'order' | 'import';
    /** Called when a server came into Devices or went out of it. */
    onchanged?: () => void;
    /** Called when the person goes to the accounts in Settings. */
    onleave?: () => void;
    pollMs?: number;
  }

  const { cloud, provider, active = true, also, startWith, opening = 'list', onchanged, onleave, pollMs = 5000 }: Props = $props();
  let view = $state<'list' | 'connect' | 'order' | 'import'>(untrack(() => ((cloud.accounts?.length ?? 0) > 0 ? opening : 'list')));
  /** The account that gets new credentials; null for a new account. */
  let renewed = $state.raw<Account | null>(null);
  /** The account that "New server" starts with. */
  let first = $state<string>();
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

  /** A new account goes straight to its first server (CVM-035); new credentials go back to the list. */
  async function connected(account: string): Promise<void> {
    const renewing = renewed !== null;
    await load();
    if (renewing) show('list');
    else open(account);
  }

  /** "New server" of the account, or the list when the hub does not have the account. */
  function open(account: string): void {
    first = account;
    show(accounts?.some((one) => one.id === account) === true ? 'order' : 'list');
  }

  /** Each account that comes in opens its first server, also when this page was open before it. */
  async function start(account: string | undefined): Promise<void> {
    const first = cloud.accounts === null;
    await load();
    if (account !== undefined) open(account);
    else if (first && (cloud.accounts?.length ?? 0) > 0) show(opening);
  }

  $effect(() => {
    const account = startWith;
    untrack(() => void start(account));
  });
  $effect(() => {
    if (!active || !cloud.pending) return undefined;
    const timer = setInterval(() => void loadServers(), pollMs);
    return () => { clearInterval(timer); };
  });
</script>

{#snippet able(start: string)}
  <div class="able">
    <p>{start}</p>
    <ul>
      <li><Icon name="carbon:bare-metal-server" size="sm" />Make one server, or up to {MOST_AT_ONCE} at once</li>
      <li><Icon name="carbon:chart-line" size="sm" />See the price first, and set a limit</li>
      <li><Icon name="carbon:timer" size="sm" />Delete it after a time, or when idle</li>
      <li><Icon name="carbon:download" size="sm" />Add the servers that you have</li>
    </ul>
  </div>
{/snippet}

{#if view === 'connect' && provider !== undefined}
  <ConnectAccount {api} {provider} {also} replaces={renewed} ondone={(account) => void connected(account)} oncancel={() => { show('list'); }} />
{:else if view === 'order' && accounts !== null}
  <ServerOrder {api} {accounts} {first} {pollMs} onlimited={() => void load()} ondone={finished} oncancel={() => { show('list'); }} />
{:else if view === 'import' && accounts !== null}
  <ImportServer {api} {accounts} ondone={finished} oncancel={() => { show('list'); }} />
{:else}
  <div class="cloud">
    {#if cloud.problem !== null}
      <p role="alert">{cloud.problem.message}</p>
      <FormButton reflow icon="carbon:renew" onclick={() => void load()}>Try again</FormButton>
    {:else if accounts === null}
      <p role="status">Reading your cloud accounts…</p>
    {/if}
    {#if accounts?.length === 0 && provider !== undefined}
      {@render able(`Your account at ${provider.name}, which bills you:`)}
      <ConnectAccount {api} {provider} {also} replaces={null} ondone={(account) => void connected(account)} />
    {:else if accounts?.length === 0}
      {@render able('Your own account at Hetzner, DigitalOcean, Vultr, AWS, Azure, Google Cloud, OVHcloud or Proxmox, which bills you:')}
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
        {#if accounts.length > 0}<FormButton reflow icon="carbon:add" tone="primary" onclick={() => { show('order'); }}>New server</FormButton>
          <FormButton reflow icon="carbon:download" onclick={() => { show('import'); }}>Import server</FormButton>{/if}
        {#if provider === undefined}
          <ActionLink icon={accounts.length > 0 ? 'carbon:settings-adjust' : 'carbon:connect'} primary={accounts.length === 0} href={resolve('/settings#settings-integrations')} onclick={() => onleave?.()}>{accounts.length > 0 ? 'Manage accounts' : 'Connect account'}</ActionLink>
        {:else if accounts.length > 0}
          <FormButton reflow icon="carbon:connect" onclick={() => { show('connect'); }}>Connect another account</FormButton>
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

  .able {
    display: grid;
    gap: var(--space-2);
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .able ul {
    grid-template-columns: repeat(auto-fit, minmax(min(calc(var(--space-16) * 3.5), 100%), 1fr));
    gap: var(--space-2) var(--space-4);
  }

  .able li {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-items: center;
    gap: var(--space-2);
  }

  .able li :global(svg) {
    color: var(--accent);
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
