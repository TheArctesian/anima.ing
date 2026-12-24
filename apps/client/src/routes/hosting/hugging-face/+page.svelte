<script lang="ts">
  import KeepPage from '$lib/page/workspace/KeepPage.svelte';
  import HostingFrame from '../HostingFrame.svelte';
  import RepositoryPage from './RepositoryPage.svelte';
</script>

<KeepPage content={RepositoryPage} frame={HostingFrame} />
