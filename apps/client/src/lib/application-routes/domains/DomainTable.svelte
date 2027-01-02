<script lang="ts">
  import Icon from '$lib/icons/Icon.svelte';
  import type { ApplicationRoute } from '../api';
  import RowMenu, { type RowAction } from '../panel/RowMenu.svelte';
  import StatusPill from '../panel/StatusPill.svelte';
  import type { Status } from '../route';
  import { EMPTY_RECORD } from './dialogs/draft';
  import { grouped, type Domain } from './grouping';
  import type { DomainsStore } from './store.svelte';

  const { dns, routes, onadd }: { dns: DomainsStore; routes: readonly ApplicationRoute[]; onadd: (domain: string) => void } = $props();
  const held = $derived(new Map(grouped(routes, dns.domains).used.map(({ domain, routes: rows }) => [domain.key, rows.length])));
  const domains = $derived(dns.domains.toSorted((a, b) => a.name.localeCompare(b.name)));
  const providerOf = (domain: Domain): string => dns.accounts.find((account) => account.id === domain.account)?.provider.name ?? '';
  const placeOf = (domain: Domain): string => [providerOf(domain), ...dns.whichOne({ account: domain.account, domain: domain.id, domainName: domain.name })].join(', ');

  function status(domain: Domain): Status {
    switch (domain.state) {
      case 'ACTIVE': return { label: 'Active', tone: 'up', detail: '' };
      case 'PENDING': return { label: 'Pending', tone: 'degraded', detail: 'Waits for its name servers' };
      case 'PAUSED': return { label: 'Paused', tone: 'unknown', detail: `Paused at ${providerOf(domain)}` };
    }
  }

  function actions(domain: Domain): RowAction[] {
    return [
      { label: 'DNS records', icon: 'carbon:earth', run: () => { dns.enter(domain); } },
      { label: 'Add a record', icon: 'carbon:add', run: () => { dns.dialog = { kind: 'record', domain, draft: EMPTY_RECORD }; } },
      { label: 'Add a route', icon: 'carbon:branch', run: () => { onadd(domain.name); } },
    ];
  }
</script>

<table aria-label="Domains">
  <thead>
    <tr><td class="mark"></td><th>Domain</th><th>Provider</th><th>Routes</th><th>Status</th><th class="menu" aria-label="Actions"></th></tr>
  </thead>
  <tbody>
    {#each domains as domain (domain.key)}
      {@const shown = status(domain)}
      <tr>
        <td class="mark"><span><Icon name="carbon:earth" size="sm" /></span></td>
        <td class="name"><button type="button" tabindex="0" class="source" onclick={() => { dns.enter(domain); }}>{domain.name}</button></td>
        <td class="to">{placeOf(domain)}</td>
        <td class="plain">{held.get(domain.key) ?? 'None'}</td>
        <td class="status"><StatusPill tone={shown.tone} label={shown.label} />{#if shown.detail}<small>{shown.detail}</small>{/if}</td>
        <td class="menu"><RowMenu name={domain.name} actions={actions(domain)} /></td>
      </tr>
    {/each}
  </tbody>
</table>
