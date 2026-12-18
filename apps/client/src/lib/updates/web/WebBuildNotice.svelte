<script lang="ts">
  import { fade } from '$lib/motion/roles/transitions';
  import { press } from '$lib/motion/roles/press';
  import { webBuildWatch } from './start';

  const { liveSessions }: { liveSessions: () => boolean } = $props();

  // Only a page in a browser watches; the desktop shell has its own updates (UPD-001, UPD-016, R-895).
  const build = webBuildWatch(() => liveSessions());
  $effect(() => build?.start());
</script>

<!-- Always in the page, so screen readers announce it; fixed, so it never moves the content (UPD-004, UI-009). -->
<div class="live" role="status">
  {#if build?.notice != null}
    <div class="banner" transition:fade>
      <p>{build.notice}</p>
      <button type="button" tabindex="0" onclick={() => { build.reload(); }} {@attach press()}>Reload</button>
    </div>
  {/if}
</div>

<style>
  .live {
    position: fixed;
    inset-block-end: var(--space-6);
    inset-inline-end: var(--space-6);
    z-index: var(--layer-toast);
    max-inline-size: calc(100vw - var(--nav-inline-size) - var(--space-12));
  }

  .banner {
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
