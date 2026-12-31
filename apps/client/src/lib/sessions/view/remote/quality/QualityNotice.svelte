<script lang="ts">
  import { press } from '$lib/motion/roles/press';
  import { popover } from '$lib/motion/roles/transitions';
  import Notice from '../../pane/Notice.svelte';
  import { relayedChecks, USE_LOW, WHAT_TO_CHECK } from './notices';
  import type { SessionQuality } from './quality.svelte';

  /** The notice of the session's quality in the toolbar's cover: "connection unstable" (RA-070) or the relayed path (TRL-005). */
  const { quality }: { quality: SessionQuality } = $props();
  const checksId = $props.id();
  let checking = $state(false);
  let trigger: HTMLButtonElement | undefined = $state();
  const notice = $derived(quality.notice);
  const offerChecks = $derived(notice?.kind === 'relayed' || (notice?.kind === 'unstable' && notice.offerChecks));
</script>

{#if notice !== undefined}
  <Notice
    text={notice.text}
    ondismiss={() => {
      checking = false;
      quality.close();
    }}
  >
    {#snippet actions()}
      {#if offerChecks}
        <span class="checks">
          <button type="button" bind:this={trigger} aria-expanded={checking} aria-controls={checksId} onclick={() => (checking = !checking)} {@attach press()}>{WHAT_TO_CHECK}</button>
          {#if checking}
            <!-- Solid, not a translucent material: the list lies over the live display (MAT-008). -->
            <ul id={checksId} aria-label={WHAT_TO_CHECK} transition:popover={{ from: trigger }}>
              {#each relayedChecks(quality.route) as check (check)}<li>{check}</li>{/each}
            </ul>
          {/if}
        </span>
      {/if}
      {#if notice.kind === 'unstable' && notice.offerLow}
        <button
          type="button"
          onclick={() => {
            quality.useLow();
            quality.close();
          }}
          {@attach press()}>{USE_LOW}</button
        >
      {/if}
    {/snippet}
  </Notice>
{/if}

<style>
  .checks {
    position: relative;
    flex: none;
  }

  button {
    flex: none;
    min-block-size: var(--target-min-desktop);
    padding: 0 var(--space-3);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    background: var(--surface-overlay);
    color: var(--text);
    font: inherit;
    font-size: var(--text-sm);
    white-space: nowrap;
  }

  button:focus-visible {
    outline: var(--border-focus) solid var(--accent);
    outline-offset: calc(var(--border-focus) * -1);
  }

  ul {
    position: absolute;
    inset-block-start: calc(100% + var(--space-2));
    inset-inline-end: 0;
    z-index: var(--layer-popover);
    box-sizing: border-box;
    min-inline-size: calc(var(--space-16) * 5);
    margin: 0;
    padding: var(--space-3) var(--space-3) var(--space-3) var(--space-6);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    background: var(--surface-overlay);
    color: var(--text);
    box-shadow: var(--elevation-2);
    font-size: var(--text-sm);
  }

  li + li {
    margin-block-start: var(--space-1);
  }
</style>
