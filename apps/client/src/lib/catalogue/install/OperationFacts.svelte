<script lang="ts">
  import type { ApplyStatus } from '$lib/hosting/compose/api';

  const { apply, lastObserved = false }: { apply: ApplyStatus; lastObserved?: boolean } = $props();
</script>

<dl class="facts" aria-label="Install operation">
  <dt>Operation ID</dt><dd class="mono">{apply.id}</dd>
  <dt>{lastObserved ? 'Last observed apply state' : 'Apply state'}</dt><dd>{apply.state}</dd>
  <dt>{lastObserved ? 'Last observed health' : 'Observed health'}</dt><dd>{apply.health?.replaceAll('_', ' ') ?? 'Unavailable'}</dd>
</dl>

<style>
  dt { color: var(--text-secondary); }

  .facts {
    display: grid;
    grid-template-columns: max-content minmax(0, 1fr);
    gap: var(--space-1) var(--space-4);
    inline-size: 100%;
    margin: 0;
    font-size: var(--text-sm);
  }

  dd {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    margin: 0;
    overflow-wrap: anywhere;
    color: var(--text);
  }

  .mono {
    font-family: var(--font-mono);
    font-weight: var(--weight-regular);
  }

  @container (max-width: 28rem) {
    .facts { grid-template-columns: minmax(0, 1fr); }
  }
</style>
