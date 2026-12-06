<script lang="ts">
  import Section from '../row/Section.svelte';
  import type { CountedUsage, ThreadUsage } from './thread-usage';

  const { usage }: { usage: ThreadUsage } = $props();

  const usd = new Intl.NumberFormat(undefined, {
    style: 'currency', currency: 'USD', currencyDisplay: 'code', maximumFractionDigits: 6,
  });

  const reported = $derived(usage.reported);
  const uncached = $derived(reported?.cachedInput === undefined || reported.cacheWriteInput === undefined
    ? undefined : reported.input - reported.cachedInput - reported.cacheWriteInput);

  function shown(count: CountedUsage): string {
    return count.measured === 0 ? 'Unavailable' : `${count.tokens.toLocaleString()} tokens`;
  }
</script>

<Section label="Thread usage" heading="Thread usage">
  <dl>
    <div><dt>This thread</dt><dd>{shown(usage.own)}</dd></div>
    {#if usage.branch.visible > 1}
      <div><dt>With visible child threads</dt><dd>{shown(usage.branch)}</dd></div>
    {/if}
  </dl>
  {#if reported !== undefined}
    <details>
      <summary>Token breakdown for this thread</summary>
      <dl>
        <div><dt>Uncached input</dt><dd>{uncached?.toLocaleString() ?? 'Unavailable'}</dd></div>
        <div><dt>Cache reads</dt><dd>{reported.cachedInput?.toLocaleString() ?? 'Unavailable'}</dd></div>
        <div><dt>Cache writes</dt><dd>{reported.cacheWriteInput?.toLocaleString() ?? 'Unavailable'}</dd></div>
        <div><dt>Output</dt><dd>{reported.output.toLocaleString()}</dd></div>
      </dl>
    </details>
  {/if}
  {#if usage.branch.visible > 1}
    <p>Measured on {usage.branch.measured} of {usage.branch.visible} visible threads.</p>
  {/if}
  {#if usage.ownCostUsd === null}
    <p>Cost estimate unavailable.</p>
  {:else}
    <p>Claude list-price estimate for this thread {usage.ownCostUsd > 0 && usage.ownCostUsd < 0.000001
      ? `< ${usd.format(0.000001)}` : usd.format(usage.ownCostUsd)}</p>
  {/if}
</Section>

<style>
  details,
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
