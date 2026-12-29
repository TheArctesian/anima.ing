<script lang="ts">
  import KeepPage from '$lib/page/workspace/KeepPage.svelte';
  import HostingFrame from './HostingFrame.svelte';
  import ApplicationsPage from './ApplicationsPage.svelte';
</script>

<KeepPage content={ApplicationsPage} frame={HostingFrame} />
