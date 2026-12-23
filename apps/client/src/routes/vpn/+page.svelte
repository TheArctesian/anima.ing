<script lang="ts">
  import { pageTitle } from '$lib/page/title';
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { supportsExit } from '$lib/desktop/link/exit';
  import { useExtensions } from '$lib/extensions/store.svelte';
  import InternetExit from '$lib/vpn/InternetExit.svelte';

  const extensions = useExtensions();
</script>

<svelte:head><title>{pageTitle('System VPN')}</title></svelte:head>

{#if supportsExit() && extensions.vpnOn}
  <InternetExit onback={() => { void goto(resolve('/extensions')); }} />
{:else}
  <p>System VPN is available in the desktop app. Enable it in <a href={resolve('/extensions')}>Extensions</a>.</p>
{/if}
