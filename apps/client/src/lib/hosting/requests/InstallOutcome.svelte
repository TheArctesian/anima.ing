<script lang="ts">
  const { state, health, compact = false }: {
    state: string;
    health: string;
    compact?: boolean;
  } = $props();
</script>

<dl class:compact>
  <div>
    <dt>Apply state</dt>
    <dd class:done={state === 'Completed'} class:failed={state === 'Failed'} class:pending={state === 'Running' || state === 'Preparing' || state === 'Finishing'}>{state}</dd>
  </div>
  <div>
    <dt>Observed health</dt>
    <dd class:done={health === 'Healthy'} class:failed={health === 'Unhealthy'}>{health}</dd>
  </div>
</dl>

<style>
  dl {
    display: grid;
    margin: 0;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-3);
  }

  dt {
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  dd {
    display: flex;
    align-items: baseline;
    gap: var(--space-2);
    margin: var(--space-1) 0 0;
    font-size: var(--text-lg);
    font-weight: var(--weight-medium);
    overflow-wrap: anywhere;
  }

  dd::before {
    content: '';
    display: inline-block;
    inline-size: var(--space-2);
    block-size: var(--space-2);
    flex: none;
    border-radius: var(--radius-pill);
    background: var(--status-unknown);
  }

  .pending::before { background: var(--accent); }
  .done::before { background: var(--status-up); }
  .failed::before { background: var(--status-down); }
  .failed { color: var(--status-down-text); }
  .compact dd { font-size: var(--text-md); }
  .compact dt { font-size: var(--text-xs); }
</style>
