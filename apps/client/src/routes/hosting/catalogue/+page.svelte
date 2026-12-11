<script lang="ts">
  import { catalogueApi } from '$lib/catalogue/api';
  import CatalogueView from '$lib/catalogue/CatalogueView.svelte';
  import { CatalogueStore } from '$lib/catalogue/store.svelte';
  import { hardwareProfilesApi } from '$lib/hardware-profiles/api';
  import HardwareProfiles from '$lib/hardware-profiles/HardwareProfiles.svelte';
  import { HardwareProfileStore } from '$lib/hardware-profiles/store.svelte';
  import { hostingApi } from '$lib/hosting/api';
  import { HostingStore } from '$lib/hosting/store.svelte';
  import { useHub } from '$lib/hub/context';

  // The catalogue that ships with the hub (tasks H38, H39 and H55): its rows say on which machines each program runs, and its
  // description says where it can run, from the containers that the hub reads on each machine (HSE-022, HSE-023).
  // Below it, the GPU hardware profiles of Anima OS (AOS-051), read only.
  const hub = useHub();
  const store = new CatalogueStore(catalogueApi(hub));
  const machines = new HostingStore(hostingApi(hub));
  const profiles = new HardwareProfileStore(hardwareProfilesApi(hub));
  $effect(() => {
    void store.open();
    void machines.load();
    void profiles.load();
  });
</script>

<CatalogueView {store} machines={machines.places} />
<HardwareProfiles store={profiles} />
