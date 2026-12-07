<script lang="ts">
  import type { UsageSums } from '../api';
  import type { Count } from '../query';
  import { tokens, whole } from '../report/units';
  import { costText, estimateNote } from '../report/words';
  import DayChart from './DayChart.svelte';
  import { shortDay, tokenParts, totalTokens, type DayLines } from './shape';

  interface Props {
    total: UsageSums;
    pricesAsOf: string;
    /** The lines of the chart, one value for each UTC day of the page. */
    lines: DayLines;
    count: Count;
    /** The program and model that the lines are limited to, in words; empty for all. */
    only: string;
  }

  const { total, pricesAsOf, lines, count, only }: Props = $props();
  const CHART: Readonly<Record<Count, string>> = { cost: 'Estimated cost', tokens: 'Tokens', sessions: 'Sessions' };
  /** The figure of what the page counts leads; the others follow it, smaller (AU-12). */
  const LEAD: Readonly<Record<Count, string>> = { cost: 'Cost, estimate', tokens: 'Tokens', sessions: 'Sessions' };
  const parts = $derived(tokenParts(total));
  const chart = $derived(`${CHART[count]} for each day (UTC)${only === '' ? '' : `, ${only} only`}`);
  const figures = $derived([
    { label: 'Sessions', value: whole(total.sessions), note: '' },
    { label: 'Prompts', value: whole(total.prompts), note: '' },
    { label: 'Tool calls', value: whole(total.toolCalls), note: '' },
    { label: 'Tokens', value: tokens(totalTokens(total)), note: 'all types' },
    { label: 'Cost, estimate', value: costText(total), note: estimateNote(shortDay(pricesAsOf), total.unpricedTokens) },
  ]);

  function dayValue(value: number): string {
    if (count === 'cost') return costText({ estimatedCostUsd: value });
    return count === 'tokens' ? `${tokens(value)} tokens` : `${whole(value)} sessions`;
  }

  /** An axis label is short: whole dollars from $10, cents below. */
  function axisValue(value: number): string {
    if (count === 'cost') return value >= 10 || value === 0 ? `$${whole(value)}` : costText({ estimatedCostUsd: value });
    return count === 'tokens' ? tokens(value) : whole(value);
  }
</script>

<!-- The totals of the choices of the page, one line for each program, and the tokens by kind (AIS-020, AIS-021). -->
<section class="totals" aria-label="Totals">
  <div class="top">
    <dl class="figures">
      {#each figures as figure (figure.label)}
        <div class:lead={figure.label === LEAD[count]}>
          <dt>{figure.label}</dt>
          <dd>{figure.value}</dd>
          {#if figure.note !== ''}<dd class="note">{figure.note}</dd>{/if}
        </div>
      {/each}
    </dl>
    <DayChart title={chart} {lines} {axisValue} {dayValue} />
  </div>
  <div class="kinds">
    <div class="bar" role="img" aria-label="Tokens by type">
      {#each parts as part, index (part.label)}<i style:flex-grow={part.tokens} data-series={index + 1}></i>{/each}
    </div>
    <ul>
      {#each parts as part (part.label)}<li>{part.label} {tokens(part.tokens)}</li>{/each}
    </ul>
  </div>
</section>

<style>
  .totals {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    /* No panel: the figures and the chart stand on the page, closed off by one line under them (operator, 2026-12-04). */
    padding-block-end: var(--space-4);
    border-block-end: var(--border-thin) solid var(--border-subtle);
  }

  /* The figures at the side and the chart beside them; in a narrow window the chart goes under the figures. */
  .top {
    display: grid;
    grid-template-columns: minmax(calc(var(--space-16) * 3.5), 1fr) minmax(0, 2.4fr);
    gap: var(--space-6);
    align-items: start;
  }

  .figures {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-4);
    margin: 0;
  }

  .figures div {
    display: flex;
    flex-direction: column;
    gap: var(--space-0);
    min-inline-size: 0;
  }

  /* The lead figure stands first and alone in its row, whatever its place in the list. */
  .figures div.lead {
    grid-column: 1 / -1;
    order: -1;
  }

  dt {
    color: var(--text-secondary);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
    letter-spacing: var(--tracking-small);
  }

  /* The numbers are in the face of the page; tabular figures keep them in line (AU-12). */
  dd {
    margin: 0;
    font-size: var(--text-lg);
    font-weight: var(--weight-medium);
    font-variant-numeric: tabular-nums;
  }

  .lead dd:not(.note) {
    font-size: var(--text-2xl);
    letter-spacing: var(--tracking-display);
    line-height: var(--leading-tight);
  }

  dd.note,
  .kinds ul {
    color: var(--text-secondary);
    font-size: var(--text-xs);
    font-weight: var(--weight-regular);
  }

  .kinds {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .bar {
    display: flex;
    overflow: hidden;
    block-size: var(--space-2);
    border-radius: var(--radius-md);
    background: var(--surface-selected);
  }

  .bar i[data-series='1'] {
    background: var(--chart-series-1);
  }

  .bar i[data-series='2'] {
    background: var(--chart-series-2);
  }

  .bar i[data-series='3'] {
    background: var(--chart-series-3);
  }

  .bar i[data-series='4'] {
    background: var(--chart-series-4);
  }

  .kinds ul {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1) var(--space-4);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  @media (width <= 60rem) {
    .top {
      grid-template-columns: minmax(0, 1fr);
    }

    .figures {
      grid-template-columns: repeat(4, minmax(0, 1fr));
    }
  }

  @media (width <= 36rem) {
    .figures {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }
</style>
