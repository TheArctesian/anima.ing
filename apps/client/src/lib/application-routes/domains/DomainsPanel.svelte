<script lang="ts">
  import { resolve } from '$app/paths';
  import FormButton from '$lib/forms/FormButton.svelte';
  import EmptyState from '$lib/states/EmptyState.svelte';
  import ErrorState from '$lib/states/ErrorState.svelte';
  import LoadingState from '$lib/states/LoadingState.svelte';
  import type { ApplicationRoute } from '../api';
  import TablePanel from '../panel/TablePanel.svelte';
  import type { DnsAccount } from './api';
  import DomainTable from './DomainTable.svelte';
  import RecordTable from './RecordTable.svelte';
  import type { DomainsStore } from './store.svelte';

  const { dns, routes, onadd }: { dns: DomainsStore; routes: readonly ApplicationRoute[]; onadd: (domain: string) => void } = $props();
  const id = $props.id();
  const zone = $derived(dns.domains.find((domain) => domain.key === dns.zone));
  const first = $derived(dns.providers[0]);
  const connected = $derived(dns.status === 'ready' && dns.accounts.length > 0);
  const stopped = $derived(dns.accounts.filter((account) => dns.faults[account.id] !== undefined));

  function again(account: DnsAccount): void {
    const provider = dns.providers.find((each) => each.key === account.provider.key);
    if (provider) dns.dialog = { kind: 'connect', provider, replaces: account.id };
  }
</script>

{#snippet manual()}<a href={resolve('/hosting/routes/domain')}>Another DNS provider</a>{/snippet}

{#if zone}
  <RecordTable {dns} domain={zone} fill />
{:else}
  <TablePanel title="Domains" fill>
    {#snippet actions()}
      {#if connected}
        {#each dns.accounts as account (account.id)}
          <FormButton icon="simple-icons:cloudflare" onclick={() => { dns.dialog = { kind: 'manage', account: account.id }; }}>
            {dns.accounts.length > 1 ? account.label : account.provider.name}
          </FormButton>
        {/each}
        <FormButton icon="carbon:renew" label="Read again" onclick={() => void dns.load()} />
        <FormButton tone="primary" icon="carbon:add" onclick={() => { dns.dialog = { kind: 'choose' }; }}>Connect a domain</FormButton>
      {/if}
    {/snippet}
    {#each stopped as account (account.id)}
      <div class="stopped" role="status">
        <div><b>The hub cannot read the domains of {account.label}</b><p>{dns.faults[account.id]} Your routes keep working.</p></div>
        <FormButton tone="primary" onclick={() => { again(account); }}>Connect again</FormButton>
      </div>
    {/each}
    {#if dns.status === 'failed' && dns.olderHub}
      <div class="blank"><EmptyState title="Update the hub to connect a DNS provider" line="This hub is older than this page. You can still connect a domain and add its records yourself." action={manual} /></div>
    {:else if dns.status === 'failed'}
      <div class="blank"><ErrorState message={dns.problem} onRetry={() => void dns.load()} /></div>
    {:else if dns.status !== 'ready'}
      <div class="blank"><LoadingState label="Loading the domains" /></div>
    {:else if !connected}
      <div class="blank">
        <EmptyState icon="carbon:earth" title="See every domain you own" line="Connect {first?.name ?? 'a DNS provider'} once. Your domains and their DNS records show here, and Anima asks you before it changes one.">
          {#snippet action()}
            <span class="ways">
              {#if first}<FormButton tone="primary" onclick={() => { dns.dialog = { kind: 'connect', provider: first, replaces: null }; }}>Connect {first.name}</FormButton>{/if}
              {@render manual()}
            </span>
          {/snippet}
        </EmptyState>
      </div>
    {:else if dns.domains.length > 0}
      <DomainTable {dns} {routes} {onadd} />
    {:else if dns.reading}
      <div class="blank"><LoadingState label="Loading the domains" /></div>
    {:else if stopped.length === 0}
      <div class="blank"><EmptyState title="No domains" line="The account has no domain that this token can read." /></div>
    {/if}
    {#snippet foot()}
      {#if connected}
        <FormButton size="sm" aria-disabled="true" aria-describedby="{id}-why">Add a name</FormButton>
        <span id="{id}-why">Not ready: Anima cannot open an app at its own name yet. Use Add a route.</span>
      {/if}
    {/snippet}
  </TablePanel>
{/if}

<style>
  .blank { flex: 1; display: grid; place-content: center; padding: var(--space-6) var(--space-4); }
  .ways { display: flex; flex-wrap: wrap; justify-content: center; gap: var(--space-2); }

  .stopped {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-4);
    padding: var(--space-3) var(--space-4);
    border-block-start: var(--border-thin) solid var(--border-subtle);
    background: var(--status-degraded-tint);
  }

  .stopped > :global(button) { flex: none; }
  .stopped b { font-weight: var(--weight-medium); }
  .stopped p { margin: 0; color: var(--text-secondary); overflow-wrap: anywhere; }

  a {
    display: inline-flex;
    align-items: center;
    min-block-size: var(--control-md);
    box-sizing: border-box;
    padding-inline: var(--space-3);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-control);
    background: var(--surface-raised);
    color: var(--text);
    font-size: var(--text-base);
    text-decoration: none;
  }

  a:hover { background: var(--surface-hover); }
  a:focus-visible { outline: var(--border-focus) solid var(--focus-ring); outline-offset: var(--border-focus); }
</style>
