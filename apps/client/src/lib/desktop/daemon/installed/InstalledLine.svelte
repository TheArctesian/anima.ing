<script lang="ts">
  import { fade } from '$lib/motion/roles/transitions';
  import { press } from '$lib/motion/roles/press';
  import { daemonInstalledNow } from '../state.svelte';
</script>

<!-- Always in the page, so screen readers announce it; fixed at the other corner from the update banner, so it never moves the content (UI-009). -->
<div class="live" role="status">
  {#if daemonInstalledNow.shown}
    <div class="line" transition:fade>
      <!-- R-382: one line says that the app installed the daemon; HMD-057: it says what the daemon reports. -->
      <p>The daemon is installed on this computer: it reports its metrics, its tools and the use counts of its AI agents to this hub.</p>
      <button type="button" onclick={() => (daemonInstalledNow.shown = false)} {@attach press()}>OK</button>
    </div>
  {/if}
</div>

<style>
  .live {
    position: fixed;
    inset-block-end: var(--space-6);
    inset-inline-start: calc(var(--nav-inline-size) + var(--space-6));
    z-index: var(--layer-toast);
    /* Never reaches the nav, however narrow the window (NAV-005). */
    max-inline-size: calc(100vw - var(--nav-inline-size) - var(--space-12));
  }

  /* The phone layout (MOB-010): the bar is at the bottom of the screen. */
  @media (max-width: 767.98px) {
    .live {
      inset-block-end: calc(var(--space-6) + var(--phone-bar-block-size));
    }
  }

  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-4);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    background: var(--surface-overlay);
    box-shadow: var(--elevation-2);
    color: var(--text);
    font-family: var(--font-ui);
    font-size: var(--text-md);
  }

  p {
    margin: 0;
  }

  button {
    box-sizing: border-box;
    block-size: var(--space-8);
    padding: 0 var(--space-4);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    background: var(--surface-raised);
    color: var(--text);
    font: inherit;
    transition: background-color var(--duration-fast) var(--ease-enter);
  }

  button:hover {
    background: var(--surface-overlay);
  }

  button:focus-visible {
    outline: var(--border-focus) solid var(--accent);
    outline-offset: var(--border-focus);
  }
</style>
