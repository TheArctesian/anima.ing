<script lang="ts">
  import Toast from '$lib/nav/notices/Toast.svelte';
  import { daemonInstalledNow } from '../state.svelte';
</script>

<!-- Always in the page, so screen readers announce it; fixed at the other corner from the update banner, so it never moves the content (UI-009). -->
<div class="live" role="status">
  {#if daemonInstalledNow.shown}
    <Toast dismiss={() => (daemonInstalledNow.shown = false)}>
      <!-- R-382: one line says that the app installed the daemon; HMD-057: it says what the daemon reports. -->
      <p>The daemon is installed on this computer: it reports its metrics, its tools and the use counts of its AI agents to this hub.</p>
    </Toast>
  {/if}
</div>

<style>
  p {
    margin: 0;
  }
</style>
