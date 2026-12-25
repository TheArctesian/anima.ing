<script lang="ts">
  import { AndroidInventory } from '$lib/hosting/remote/inventory.svelte';
  import { remoteApps } from '$lib/hosting/remote/api';
  import { hostingApi } from '$lib/hosting/api';
  import { copiesApi } from '$lib/model-copies/api';
  import { cleanUpApi } from '$lib/hosting/cleanup/api';
  import MachineList from '$lib/hosting/machines/MachineList.svelte';
  import { MachineStore } from '$lib/hosting/machines/store.svelte';
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { metricsApi } from '$lib/metrics/api';
  import { useHub } from '$lib/hub/context';

  // Machines (HSE-016, HSE-017): the machines that can host, with their status, load and numbers, read only.
  const hub = useHub();
  const hosting = hostingApi(hub);
  const metrics = metricsApi(hub);
  const store = new MachineStore(hosting, copiesApi(hub), Date.now, new AndroidInventory(remoteApps(hub)));
  // HOST-023: the clean-up of a machine; the hub refuses it to anything but an operator session.
  const cleanUp = cleanUpApi(hub, (id) => hosting.storage(id));
  $effect(() => {
    void store.load();
  });
</script>

<MachineList {store} {cleanUp} {metrics} openMachine={(machine) => void goto(resolve('/hosting/machines/[machine]', { machine }))} />
