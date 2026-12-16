<script lang="ts">
  import { onMount } from 'svelte';
  import { useHub } from '$lib/hub/context';
  import { currentMobileHost } from '$lib/metrics/mobile/report';
  import { comparable } from '$lib/hosted/this-computer';
  import type { CardDevice } from '../../api';
  import { currentComputerId } from '../current-computer';
  import { reporter } from './reporter.svelte';

  let { devices }: { devices: readonly CardDevice[] } = $props();
  const hub = useHub();
  let host = $state<string | null>(null);
  const current = $derived(currentComputerId(devices, host));
  onMount(() => {
    void currentMobileHost(hub).then((address) => { if (address) host = comparable(address); }).catch(() => undefined);
  });

  function change(): void {
    if (reporter.device) reporter.disable(hub.address.origin);
    else if (current) reporter.enable(hub.address.origin, current);
  }
</script>

{#if current || reporter.device}
  <label><input type="checkbox" checked={reporter.device !== null} onchange={change} />
    Share this device’s precise location with the hub including in the background
  </label>
  <span role="status">{reporter.status}</span>
{/if}
