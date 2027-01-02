<script lang="ts">
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import type { ApplicationRoute } from '../api';
  import { hostStatus } from '../domains/status';
  import type { DomainsStore } from '../domains/store.svelte';
  import RowMenu, { type RowAction } from '../panel/RowMenu.svelte';
  import StatusPill from '../panel/StatusPill.svelte';
  import { shownDate } from '../route';
  import type { RoutesStore } from '../store.svelte';
  import { certificateCell, destination } from './views';

  interface Props {
    store: RoutesStore;
    dns?: DomainsStore;
    routes: readonly ApplicationRoute[];
    title: string;
    now: () => Date;
    onremove: (route: ApplicationRoute) => void;
  }

  const { store, dns, routes, title, now, onremove }: Props = $props();

  /** Only what the hub can do: it cannot edit a route or switch it off. */
  function actions(route: ApplicationRoute): RowAction[] {
    const domain = dns?.holder(route.name);
    const machine = route.kind !== 'REDIRECT' && store.deviceNames.has(route.deviceId);
    return [
      { label: 'Details', icon: 'carbon:information', run: () => { store.select(route.id); } },
      { label: 'Check now', icon: 'carbon:renew', run: () => void store.check(route.id) },
      ...(domain ? [{ label: 'DNS records', icon: 'carbon:earth', run: () => { store.show('domains'); dns?.enter(domain); } } as const] : []),
      ...(machine ? [{ label: 'Open machine', icon: 'carbon:launch', run: () => void goto(resolve('/hosting/machines/[machine]', { machine: route.deviceId })) } as const] : []),
      { label: 'Remove', icon: 'carbon:trash-can', danger: true, run: () => { onremove(route); } },
    ];
  }
</script>

<table aria-label={title}>
  <thead>
    <tr><td class="mark"></td><th>Source</th><th>Destination</th><th>SSL</th><th class="wide">Access</th><th>Status</th><th class="menu" aria-label="Actions"></th></tr>
  </thead>
  <tbody>
    {#each routes as route (route.id)}
      {@const to = destination(route, store.deviceNames)}
      {@const ssl = certificateCell(route, now())}
      {@const status = hostStatus(route, dns?.recordsFor(route.name))}
      {@const problem = store.checkProblems.get(route.id)}
      {@const attention = ssl.tone === 'degraded' || ssl.tone === 'down'}
      <tr>
        <td class="mark"><span aria-hidden="true">{route.name.charAt(0).toUpperCase()}</span></td>
        <td class="name">
          <button type="button" tabindex="0" class="source" data-route-id={route.id} aria-pressed={store.selected === route.id} onclick={() => { store.select(route.id); }}>{route.name}</button>
          <small>Added {shownDate(route.createdAt)}</small>
        </td>
        <td class="to value">{to.text}{#if to.detail}<small>{to.detail}</small>{/if}</td>
        <td class={attention ? 'attention' : 'plain'}><span class={ssl.tone}>{ssl.head}</span>{#if ssl.detail}<small>{ssl.detail}</small>{/if}</td>
        <td class="wide plain">{route.access === 'PUBLIC' ? 'Public' : 'Private'}</td>
        <td class="status">
          <StatusPill tone={status.tone} label={store.checking.has(route.id) ? 'Checking' : status.label} />
          {#if problem ?? status.reason}<small>{problem ?? status.reason}</small>{/if}
        </td>
        <td class="menu"><RowMenu name={route.name} actions={actions(route)} /></td>
      </tr>
    {/each}
  </tbody>
</table>

<style>
  .degraded { color: var(--status-degraded-text); }
  .down { color: var(--status-down-text); }
</style>
