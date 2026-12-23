<script lang="ts">
  import { onMount } from 'svelte';
  import { hubIsHosted } from '$lib/hosted/mark';
  import { useHub } from '$lib/hub/context';
  import { capabilities } from '$lib/platform/platform';
  import { readInstalledVersion } from '../desktop.svelte';
  import { VERSION } from './api';

  const hub = useHub();
  const hosted = hubIsHosted(hub.address.origin);
  let server = $state<string | null>(null);
  let client = $state<string | null>(null);

  onMount(() => {
    void hub.request(VERSION, {}).then((result) => {
      if (result.ok) server = result.value.updates.hubVersion;
    });
    if (capabilities().updates) {
      void readInstalledVersion()
        .then((version) => { client = version; }, () => { client = null; });
    }
  });
</script>

<div class="versions">
  <p>{hosted ? 'Anima.ing manages this hub. Retry after its update or contact support if this continues.' : 'Ask the hub owner to update the hub, then retry.'}</p>
  <p class="numbers">Hub {server ?? 'version unavailable'} · App {client ?? 'version unavailable'}</p>
</div>

<style>
  .versions { max-inline-size: 46ch; }
  p { margin: 0; }
  .numbers { margin-block-start: var(--space-1); font-size: var(--text-sm); color: var(--text-secondary); }
</style>
