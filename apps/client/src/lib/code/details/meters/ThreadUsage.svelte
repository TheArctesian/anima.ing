<script lang="ts">
  import Section from '../row/Section.svelte';
  import TokenBreakdown from './TokenBreakdown.svelte';
  import { reportedCost, reportedCount, type CountedUsage, type ThreadUsage } from './thread-usage';

  const { usage }: { usage: ThreadUsage } = $props();

  const usd = new Intl.NumberFormat(undefined, {
    style: 'currency', currency: 'USD', currencyDisplay: 'code', maximumFractionDigits: 6,
  });

  const ownCost = $derived(reportedCost(usage.own));
  const branchCost = $derived(reportedCost(usage.branch));

  function shown(count: CountedUsage): string {
    const { total, measured } = reportedCount(count, 'tokens');
    return measured === 0 ? 'Unavailable' : `${total.toLocaleString()} tokens`;
  }

  function shownCost(cost: number): string {
    return cost > 0 && cost < 0.000001 ? `< ${usd.format(0.000001)}` : usd.format(cost);
  }
</script>

<Section label="Thread usage" heading="Thread usage">
  <dl>
    <div><dt>This thread</dt><dd>{shown(usage.own)}</dd></div>
    {#if usage.branch.visible > 1}
      <div><dt>With visible child threads</dt><dd>{shown(usage.branch)}</dd></div>
    {/if}
  </dl>
  {#if usage.own.sessions.size > 0}
    <TokenBreakdown usage={usage.own} title="Token breakdown for this thread" />
  {/if}
  {#if usage.branch.visible > 1}
    <p>Measured on {usage.branch.sessions.size} of {usage.branch.visible} visible threads.</p>
    <TokenBreakdown usage={usage.branch} title="Token breakdown with visible child threads" />
    {#if branchCost.measured > 0}
      <p>Claude list-price estimate across visible threads {shownCost(branchCost.total)} ({branchCost.measured} of {usage.branch.visible} reported).</p>
    {/if}
  {/if}
  {#if ownCost.measured === 0}
    <p>Cost estimate unavailable.</p>
  {:else}
    <p>Claude list-price estimate for this thread {shownCost(ownCost.total)}</p>
  {/if}
</Section>

<style>
  dl,
  p {
    margin: 0;
    padding-inline: var(--space-2);
    font-size: var(--code-text-meta);
  }

  dl > div {
    display: flex;
    justify-content: space-between;
    gap: var(--space-2);
    padding-block: var(--space-1);
  }

  dd {
    flex: none;
    margin: 0;
    font-variant-numeric: tabular-nums;
  }

  p {
    color: var(--code-quiet-text);
  }
</style>
