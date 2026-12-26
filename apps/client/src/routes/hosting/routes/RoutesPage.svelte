<script lang="ts">
  import { resolve } from '$app/paths';
  import { usePage } from '$lib/page/workspace/context';
  const page = usePage();
  import { addApi } from '$lib/application-routes/adding/api';
  import { routesApi } from '$lib/application-routes/api';
  import RoutesSection from '$lib/application-routes/RoutesSection.svelte';
  import { RoutesStore } from '$lib/application-routes/store.svelte';
  import { useHead } from '$lib/hosting/sections/head.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import { hubIsHosted } from '$lib/hosted/mark';
  import { useHub } from '$lib/hub/context';

  // The routes of the hub (task H21), moved here from Settings (HSE-005, HSE-010); a hosted hub has no streams (OD-HOST-47).
  const head = useHead();
  $effect(() => {
    head.actions = domain;
    return () => { head.actions = undefined; };
  });
  const hub = useHub();
  const routes = new RoutesStore(routesApi(hub), hubIsHosted(hub.address.origin));
  // HSE-019: the overview opens this section with Needs you chosen, or with one route open.
  $effect(() => {
    routes.filter = page.url.searchParams.get('show') === 'needs-you' ? 'NEEDS_YOU' : 'ALL';
    routes.select(page.url.searchParams.get('route'));
  });
</script>

{#snippet domain()}
  <a href={resolve('/hosting/routes/domain')}><Icon name="carbon:branch" size="sm" />Connect a domain</a>
{/snippet}
<RoutesSection store={routes} adder={addApi(hub)} />

<style>
  a {
    box-sizing: border-box;
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    background: var(--surface-raised);
    color: var(--text);
    text-decoration: none;
    font-size: var(--text-sm);
  }
  a:hover { background: var(--surface-hover); }
</style>
