<script lang="ts">
  import DeviceBar from './header/DeviceBar.svelte';
  import KeepPage from '$lib/page/workspace/KeepPage.svelte';
  import DeviceDetail from './detail/DeviceDetail.svelte';
  import DeviceMissing from './detail/DeviceMissing.svelte';
  import type { PageData } from './$types';

  const { data }: { data: PageData } = $props();
</script>

{#if data.id === null}
  <section class="detail">
    <!-- A malformed ID: only the back link and the not-found state, and no request goes to the hub (D-14). -->
    <DeviceBar device={null} checks={null} onConnect={() => undefined} onSettings={() => undefined} />
    <DeviceMissing />
  </section>
{:else}
  <KeepPage content={DeviceDetail} />
{/if}

<style>
  .detail {
    min-inline-size: 0;
  }
</style>
