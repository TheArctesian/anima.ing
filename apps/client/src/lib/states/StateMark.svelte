<script lang="ts">
  import Icon from '$lib/icons/Icon.svelte';
  import type { IconName } from '$lib/icons/icons';
  import type { NoticeTone } from './notice';

  const { icon, tone = 'info', compact = false }: { icon: IconName; tone?: NoticeTone; compact?: boolean } = $props();
</script>

<span class={tone} class:compact><Icon name={icon} size={compact ? 'sm' : 'lg'} /></span>

<style>
  span {
    display: inline-grid;
    place-items: center;
    inline-size: var(--space-10);
    block-size: var(--space-10);
    margin-block-end: var(--space-1);
    border-radius: var(--radius-pill);
    background: var(--accent-tint);
    color: var(--accent);
  }

  .compact {
    inline-size: var(--space-8);
    block-size: var(--space-8);
    margin: 0;
  }

  .success { background: var(--status-up-tint); color: var(--status-up-text); }
  .warning { background: var(--status-degraded-tint); color: var(--status-degraded-text); }
  .error { background: var(--status-down-tint); color: var(--status-down-text); }
</style>
