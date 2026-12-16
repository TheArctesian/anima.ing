<script lang="ts">
  const stages = ['DNS zone', 'Ingress', 'Wildcard preview'] as const;
  const { current }: { current: typeof stages[number] } = $props();
</script>

<ol aria-label="Manual domain setup">
  {#each stages as stage, index (stage)}
    <li aria-current={stage === current ? 'step' : undefined}>
      <span aria-hidden="true">{index + 1}</span>
      {stage}
    </li>
  {/each}
</ol>

<style>
  ol {
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    inline-size: 100%;
    gap: var(--space-2);
    list-style: none;
    color: var(--text-secondary);
    font-size: var(--text-sm);
    container-type: inline-size;
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding-block: var(--space-3);
    border-block-end: var(--border-focus) solid var(--border-subtle);
  }

  span {
    display: grid;
    place-items: center;
    inline-size: var(--space-6);
    aspect-ratio: 1;
    border-radius: var(--radius-pill);
    background: var(--surface-raised);
    font-variant-numeric: tabular-nums;
  }

  [aria-current] {
    color: var(--accent);
    border-color: currentColor;
    font-weight: var(--weight-medium);
  }

  [aria-current] span { background: var(--accent-tint); }

  @container (max-width: 30rem) {
    li { flex-direction: column; text-align: center; font-size: var(--text-xs); }
  }
</style>
