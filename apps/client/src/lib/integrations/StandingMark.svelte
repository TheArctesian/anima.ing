<script lang="ts">
  import type { Standing } from './list';

  /** `action`: in the list, where a row that is not connected says what opening it does. */
  const { standing, action = false }: { standing: Standing; action?: boolean } = $props();
  const words = $derived({ connected: 'Connected', attention: 'Needs attention', off: action ? 'Connect' : 'Not connected', unknown: '' }[standing]);
</script>

{#if words !== ''}<span class={standing}>{words}</span>{/if}

<style>
  span {
    display: inline-flex;
    flex: none;
    align-items: center;
    gap: var(--space-2);
    color: var(--text-secondary);
    font-size: var(--text-sm);
    max-inline-size: 100%;
    overflow-wrap: anywhere;
  }

  .connected::before,
  .attention::before {
    content: '';
    flex: none;
    inline-size: var(--space-2);
    block-size: var(--space-2);
    border-radius: var(--radius-pill);
    background: var(--status-up);
  }

  .attention {
    color: var(--status-down-text);
  }

  .attention::before {
    background: var(--status-down);
  }
</style>
