<script lang="ts">
  import type { Tone } from '../route';

  const { tone, label }: { tone: Tone; label: string } = $props();
</script>

<span class="pill {tone}">{label}</span>

<style>
  .pill {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    min-block-size: var(--space-6);
    padding-inline: var(--space-3);
    border-radius: var(--radius-pill);
    background: var(--tint);
    color: var(--words);
    font-size: var(--text-sm);
    white-space: nowrap;
  }

  .pill::before {
    content: '';
    inline-size: var(--space-2);
    aspect-ratio: 1;
    border-radius: var(--radius-pill);
    background: var(--dot);
  }

  .up { --dot: var(--status-up); --words: var(--status-up-text); --tint: var(--status-up-tint); }
  .degraded { --dot: var(--status-degraded); --words: var(--status-degraded-text); --tint: var(--status-degraded-tint); }
  .down { --dot: var(--status-down); --words: var(--status-down-text); --tint: var(--status-down-tint); }
  .unknown { --dot: var(--status-unknown); --words: var(--status-unknown-text); --tint: var(--status-unknown-tint); }
</style>
