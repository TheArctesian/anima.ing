<script lang="ts">
  import { fade } from '$lib/motion/roles/transitions';
  import { press } from '$lib/motion/roles/press';
  import { StoreUpdates } from './store-updates.svelte';
  import { phoneStore, storeTarget } from '$lib/desktop/store-updates/store';

  const updates = new StoreUpdates(phoneStore(storeTarget()));

  $effect(() => {
    void updates.checkIfDue();
    const onShow = (): void => {
      if (document.visibilityState === 'visible') void updates.checkIfDue();
    };
    document.addEventListener('visibilitychange', onShow);
    return () => {
      document.removeEventListener('visibilitychange', onShow);
    };
  });
</script>

<!-- Always in the page, so screen readers announce it (UPD-004, UPD-017); fixed, so it never moves the content (UI-009). -->
<div class="live" role="status">
  {#if updates.notice !== null}
    <div class="notice" transition:fade>
      <p>Anima {updates.notice.version} is available</p>
      <button type="button" onclick={() => void updates.update()} {@attach press()}>Update</button>
      <button type="button" class="quiet" onclick={() => { updates.close(); }} {@attach press()}>Close</button>
      {#if updates.asksAutomaticUpdates}
        <p class="hint">Turn on automatic updates in your store, and Anima updates by itself.</p>
      {/if}
      {#if updates.problem !== null}
        <p class="problem">{updates.problem}</p>
      {/if}
    </div>
  {/if}
</div>

<style>
  .live {
    position: fixed;
    inset-block-end: calc(var(--space-6) + env(safe-area-inset-bottom));
    inset-inline: var(--space-4);
    z-index: var(--layer-toast);
  }

  .notice {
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
  }

  .quiet {
    border-color: transparent;
    background: transparent;
  }

  button:focus-visible {
    outline: var(--border-focus) solid var(--accent);
    outline-offset: var(--border-focus);
  }

  .hint {
    flex-basis: 100%;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .problem {
    flex-basis: 100%;
    padding-inline-start: var(--space-2);
    border-inline-start: var(--border-focus) solid var(--status-down);
  }
</style>
