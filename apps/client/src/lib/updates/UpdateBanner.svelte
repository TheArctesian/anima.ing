<script lang="ts">
  import Icon from '$lib/icons/Icon.svelte';
  import { fade } from '$lib/motion/roles/transitions';
  import { press } from '$lib/motion/roles/press';
  import StoreUpdateGate from '$lib/store-updates/StoreUpdateGate.svelte';
  import { restartLines } from './restart/stops';
  import { useUpdates } from './updates.svelte';

  const updates = useUpdates();
  let problem = $state<string | null>(null);
  const shown = $derived(updates.snapshot.state);
  // What the restart stops, from the last look of the idle rule (UPD-013).
  const stops = $derived(updates.restartFacts === null ? [] : restartLines(updates.restartFacts.stops, updates.restartFacts.hubHere));

  async function restart(): Promise<void> {
    try {
      await updates.restart();
    } catch {
      problem = 'Could not restart. Quit and reopen Anima.ing.';
    }
  }
</script>

<!-- Always in the page, so screen readers announce it (UPD-004); fixed, so it never moves the content (UI-009). -->
<div class="live" role="status">
  {#if shown.kind === 'ready' && !updates.closed}
    <div class="banner" transition:fade>
      <div class="words">
        <p>Anima {shown.version} is ready</p>
        <p class="idle">Restarts by itself when idle</p>
        {#if stops.length > 0}
          <ul class="stops">
            {#each stops as line (line)}<li>{line}</li>{/each}
          </ul>
        {/if}
      </div>
      <button type="button" class="restart" tabindex="0" onclick={restart} {@attach press()}>Restart to update</button>
      <!-- Closing hides the banner only: the restart at idle still occurs (UPD-004). -->
      <button type="button" class="close" aria-label="Close" title="Close" onclick={() => { updates.close(); }} {@attach press()}>
        <Icon name="carbon:close" />
      </button>
      {#if problem !== null}
        <p class="problem">{problem}</p>
      {/if}
    </div>
  {/if}
</div>
<!-- The store form of this notice, on the iOS app only (UPD-017). -->
<StoreUpdateGate />

<style>
  .live {
    position: fixed;
    inset-block-end: var(--space-6);
    inset-inline-end: var(--space-6);
    z-index: var(--layer-toast);
    /* Never reaches the nav, however narrow the window (NAV-005). */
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
    font-size: var(--text-md);
  }

  .words {
    display: grid;
    gap: var(--space-1);
    min-inline-size: 0;
  }

  .idle,
  .stops {
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .stops {
    margin: 0;
    padding-inline-start: var(--space-4);
  }

  .restart {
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

  .restart:hover {
    background: var(--surface-overlay);
  }

  button:focus-visible {
    outline: var(--border-focus) solid var(--accent);
    outline-offset: var(--border-focus);
  }

  .close {
    display: grid;
    place-items: center;
    box-sizing: border-box;
    inline-size: var(--space-8);
    block-size: var(--space-8);
    padding: 0;
    border: 0;
    border-radius: var(--radius-md);
    background: none;
    color: var(--text-secondary);
    font: inherit;
    transition: background-color var(--duration-fast) var(--ease-enter);
  }

  .close:hover {
    background: var(--surface-hover);
    color: var(--text);
  }

  .problem {
    flex-basis: 100%;
    padding-inline-start: var(--space-2);
    border-inline-start: var(--border-focus) solid var(--status-down);
  }
</style>
