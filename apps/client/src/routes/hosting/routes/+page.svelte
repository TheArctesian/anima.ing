<script lang="ts">
  import { resolve } from '$app/paths';
  import { page } from '$app/state';
  import { addApi } from '$lib/application-routes/adding/api';
  import { routesApi } from '$lib/application-routes/api';
  import RoutesSection from '$lib/application-routes/RoutesSection.svelte';
  import { RoutesStore } from '$lib/application-routes/store.svelte';
  import { hubIsHosted } from '$lib/hosted/mark';
  import { useHub } from '$lib/hub/context';

  // The routes of the hub (task H21), moved here from Settings (HSE-005, HSE-010); a hosted hub has no streams (OD-HOST-47).
  const hub = useHub();
  const routes = new RoutesStore(routesApi(hub), hubIsHosted(hub.address.origin));
  // HSE-019: the overview opens this section with Needs you chosen, or with one route open.
  $effect(() => {
    routes.filter = page.url.searchParams.get('show') === 'needs-you' ? 'NEEDS_YOU' : 'ALL';
    routes.select(page.url.searchParams.get('route'));
  });
</script>

<a href={resolve('/hosting/routes/domain')}>Connect a domain</a>
<RoutesSection store={routes} adder={addApi(hub)} />

<style>
  a { color: var(--accent); text-underline-offset: 0.15em; }
</style>
