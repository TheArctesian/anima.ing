<script lang="ts">
  import { statusLabel } from '$lib/devices/card/card';
  import { MACHINE_TONES } from '../list';
  import type { Machine } from '../api';

  const { state }: { state: Machine['state'] } = $props();
</script>

<span class="state {MACHINE_TONES[state]}"><span class="dot" aria-hidden="true"></span>{statusLabel(state)}</span>

<style>
  .state {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    white-space: nowrap;
    font-weight: var(--weight-medium);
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
</style>
