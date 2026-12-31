<script lang="ts">
  import Odometer from '$lib/motion/odometer/Odometer.svelte';
  import type { CopyRow } from '../rows';

  const { row, fleet }: { row: CopyRow; fleet: boolean } = $props();
</script>

<div class:fleet>
  <span class="state {row.tone}"><span class="dot" aria-hidden="true"></span>{row.state}</span>
  {#if row.percent !== null}
    <progress max="100" value={row.percent} aria-label="Download of {row.address}"></progress>
    <span class="sub"><Odometer value={row.progress} /></span>
  {/if}
  {#if row.reason !== ''}<span class="sub reason">{row.reason}</span>{/if}
  {#if row.load !== ''}<span class="sub load">{row.load}</span>{/if}
</div>

<style>
  .sub { display: block; color: var(--text-secondary); }
  .fleet .sub { font-size: var(--text-xs); }
  /* The dot carries the failure colour. The reason must stay legible on both tinted row fills. */
  .reason { color: var(--text); }

  progress {
    display: block;
    inline-size: 100%;
    block-size: var(--space-1);
    margin-block: var(--space-1);
    accent-color: var(--accent);
  }

  .state {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    white-space: nowrap;
  }

  /* The dot repeats the word beside it; colour is never the only sign (MAT-005). */
  .dot {
    inline-size: var(--space-2);
    block-size: var(--space-2);
    border-radius: var(--radius-pill);
    background: var(--status-unknown);
  }

  .up .dot {
    background: var(--status-up);
  }

  .down .dot {
    background: var(--status-down);
  }

  .warning .dot {
    background: var(--status-warning);
  }
  @container (max-width: 36rem) {
    .state { white-space: normal; }
  }
</style>
