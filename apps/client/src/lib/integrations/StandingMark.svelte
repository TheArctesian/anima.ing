<script lang="ts">
  import type { Standing } from './list';

  /** `row`: in the list, where a row that is not connected says what opening it does, and a dot is enough for the others: its line says the rest. */
  const { standing, row = false }: { standing: Standing; row?: boolean } = $props();
  const words = $derived({ connected: 'Connected', attention: 'Needs attention', off: row ? 'Connect' : 'Not connected', unknown: '' }[standing]);
</script>

{#if words !== ''}<span class={[standing, row && 'row']}><span>{words}</span></span>{/if}

<style>
  span.connected, span.attention, span.off {
    display: inline-flex;
    flex: none;
    align-items: center;
    gap: var(--space-2);
    color: var(--text-secondary);
    font-size: var(--text-sm);
    max-inline-size: 100%;
    overflow-wrap: anywhere;
  }

  /* The words stay for a screen reader. */
  .row:is(.connected, .attention) > span {
    position: absolute;
    inline-size: 1px;
    block-size: 1px;
    overflow: hidden;
    clip-path: inset(50%);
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
