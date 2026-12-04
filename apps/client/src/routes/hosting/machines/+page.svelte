<script lang="ts">
  import { hostingApi } from '$lib/hosting/api';
  import { copiesApi } from '$lib/model-copies/api';
  import MachineList from '$lib/hosting/machines/MachineList.svelte';
  import { MachineStore } from '$lib/hosting/machines/store.svelte';
  import { useHub } from '$lib/hub/context';

  // Machines (HSE-016, HSE-017): the machines that can host, with their status, load and numbers, read only.
  const hub = useHub();
  const store = new MachineStore(hostingApi(hub), copiesApi(hub));
  $effect(() => {
    void store.load();
  });
</script>

<MachineList {store} />
