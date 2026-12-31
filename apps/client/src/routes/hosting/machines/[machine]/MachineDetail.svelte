<script lang="ts">
  import { AndroidInventory } from '$lib/hosting/remote/inventory.svelte';
  import { remoteApps } from '$lib/hosting/remote/api';
  import { usePage } from '$lib/page/workspace/context';
  const page = usePage();
  import { addApi } from '$lib/application-routes/adding/api';
  import { routesApi } from '$lib/application-routes/api';
  import { catalogueApi } from '$lib/catalogue/api';
  import { hostingApi } from '$lib/hosting/api';
  import MachinePage from '$lib/hosting/machines/MachinePage.svelte';
  import { MachinePageStore } from '$lib/hosting/machines/page.svelte';
  import { computePolicyApi } from '$lib/hosting/policy/api';
  import { machineToolProbe, machineVersion } from '$lib/hosting/readiness/api';
  import { thresholdApi } from '$lib/hosting/thresholds/api';
  import { hubIsHosted } from '$lib/hosted/mark';
  import { useHub } from '$lib/hub/context';
  import { metricsApi } from '$lib/metrics/api';
  import { copiesApi } from '$lib/model-copies/api';

  // The Hosting page of one machine (HSE-018, task H51): the name of a machine in Machines opens it.
  const hub = useHub();
  const store = $derived(
    new MachinePageStore(
      page.params['machine'] ?? '',
      { android: new AndroidInventory(remoteApps(hub)), hosting: hostingApi(hub), metrics: metricsApi(hub), copies: copiesApi(hub), routes: routesApi(hub), catalogue: catalogueApi(hub),
        tools: machineToolProbe(hub), version: machineVersion(hub) },
      hubIsHosted(hub.address.origin),
    ),
  );
  // While a model copy waits, downloads or is removed, its rows read again every few seconds, as in Models (PULL-007).
  const EVERY_MS = 5000;

  $effect(() => {
    void store.load();
  });

  $effect(() => {
    if (!page.active || !store.models.moving && !store.models.watchPlacement) return;
    const models = store.models;
    const timer = setInterval(() => void models.load(true), store.models.moving ? EVERY_MS : 15_000);
    return () => {
      clearInterval(timer);
    };
  });
</script>

<MachinePage {store} adder={addApi(hub)} policy={computePolicyApi(hub)} thresholds={thresholdApi(hub)} />
