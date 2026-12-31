<script lang="ts">
  import { cleanUpApi } from '$lib/hosting/cleanup/api';
  import { hostingApi } from '$lib/hosting/api';
  import { VolumeStore } from '$lib/hosting/storage/store.svelte';
  import VolumeList from '$lib/hosting/storage/VolumeList.svelte';
  import { useHub } from '$lib/hub/context';

  // Storage stays read-only for volumes. The machine action reuses the operator review from Machines.
  const hub = useHub();
  const hosting = hostingApi(hub);
  const store = new VolumeStore(hosting);
  const cleanUp = cleanUpApi(hub, (id) => hosting.storage(id));
  $effect(() => {
    void store.load();
  });
</script>

<VolumeList {store} {cleanUp} />
