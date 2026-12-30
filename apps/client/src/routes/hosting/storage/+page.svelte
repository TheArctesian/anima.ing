<script lang="ts">
  import KeepPage from '$lib/page/workspace/KeepPage.svelte';
  import HostingFrame from '../HostingFrame.svelte';
  import StoragePage from './StoragePage.svelte';
</script>

<KeepPage content={StoragePage} frame={HostingFrame} />
