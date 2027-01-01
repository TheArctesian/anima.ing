<script lang="ts">
  import { untrack } from 'svelte';
  import { usePage } from '$lib/page/workspace/context';
  const page = usePage();
  import { addApi } from '$lib/application-routes/adding/api';
  import { routesApi } from '$lib/application-routes/api';
  import { dnsApi } from '$lib/application-routes/domains/api';
  import { DomainsStore } from '$lib/application-routes/domains/store.svelte';
  import RouteViews from '$lib/application-routes/hosts/RouteViews.svelte';
  import RoutesSection from '$lib/application-routes/RoutesSection.svelte';
  import { RoutesStore } from '$lib/application-routes/store.svelte';
  import { useHead } from '$lib/hosting/sections/head.svelte';
  import { hubIsHosted } from '$lib/hosted/mark';
  import { useHub } from '$lib/hub/context';

  // The routes of the hub (task H21), moved here from Settings (HSE-005, HSE-010); a hosted hub has no streams (OD-HOST-47).
  const head = useHead();
  $effect(() => {
    head.actions = views;
    return () => { head.actions = undefined; };
  });
  const hub = useHub();
  const routes = new RoutesStore(routesApi(hub), hubIsHosted(hub.address.origin));
  const dns = new DomainsStore(dnsApi(hub));
  // HSE-019: the overview opens this section with Needs you chosen, or with one route open. A DNS change opens by its ID.
  $effect(() => {
    const choices = page.url.searchParams;
    untrack(() => {
      routes.arrive(choices.get('show') === 'needs-you' ? 'NEEDS_YOU' : 'ALL', choices.get('route'));
      const change = choices.get('change');
      if (change !== null) void dns.openChange(change);
    });
  });
</script>

{#snippet views()}<RouteViews store={routes} {dns} />{/snippet}
<RoutesSection store={routes} {dns} origin={hub.address.origin} adder={addApi(hub)} />
