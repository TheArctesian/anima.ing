<script lang="ts">
  import { useSessions } from '$lib/sessions/sessions.svelte';
  import MachineUpdateBanner from './machines/banner/MachineUpdateBanner.svelte';
  import UpdateBanner from './UpdateBanner.svelte';
  import WebBuildNotice from './web/WebBuildNotice.svelte';

  const sessions = useSessions();
</script>

<!-- The desktop app offers its own update, and the hub offers the daemon's (U7 of daemon-and-hub-update-plan.md); a page in a browser offers the new build of the web client (UPD-001, UPD-016). -->
<div class="notices">
  <UpdateBanner />
  <MachineUpdateBanner />
</div>
<WebBuildNotice liveSessions={() => sessions.tabs.length > 0} />

<style>
  /* Fixed, so a banner never moves the content (UI-009); the banners stack above each other in the corner. */
  .notices {
    position: fixed;
    inset-block-end: var(--space-6);
    inset-inline-end: var(--space-6);
    z-index: var(--layer-toast);
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: var(--space-3);
    pointer-events: none;
  }

  .notices > :global(*) {
    pointer-events: auto;
  }
</style>
