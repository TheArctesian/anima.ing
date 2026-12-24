<script lang="ts">
  import NetworkNotice from './NetworkNotice.svelte';
  import InstalledLine from '$lib/desktop/daemon/installed/InstalledLine.svelte';

  const { now }: { now: Date } = $props();
</script>

<div class="toasts">
  <NetworkNotice {now} />
  <InstalledLine />
</div>

<style>
  .toasts {
    position: fixed;
    display: grid;
    justify-items: start;
    pointer-events: none;
    inset-block-end: var(--space-6);
    inset-inline-start: calc(var(--nav-inline-size) + var(--space-6));
    z-index: var(--layer-toast);
    /* Never reaches the nav, however narrow the window (NAV-005). */
    max-inline-size: calc(100vw - var(--nav-inline-size) - var(--space-12));
  }

  /* The phone layout (MOB-010): the bar is at the bottom of the screen. */
  @media (max-width: 767.98px) {
    .toasts {
      inset-block-end: calc(var(--space-6) + var(--phone-bar-block-size));
    }
  }
</style>
