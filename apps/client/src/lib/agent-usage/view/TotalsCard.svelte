<script lang="ts">
  import Odometer from '$lib/motion/odometer/Odometer.svelte';
  import type { Snippet } from 'svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import type { IconName } from '$lib/icons/icons';
  import type { UsageSums } from '../api';
  import { programIcon } from '../programs';
  import type { Count } from '../query';
  import { NO_PRICE, tokens, whole } from '../report/units';
  import { costText, estimateNote, sourceName } from '../report/words';
  import DayChart from './DayChart.svelte';
  import { shortDay, tokenParts, totalTokens, type DayLines, type ProgramTotal } from './shape';

  interface Props {
    total: UsageSums;
    pricesAsOf: string;
    /** The lines of the chart, one value for each UTC day of the page. */
    lines: DayLines;
    /** The count of each program, largest first. */
    programs: readonly ProgramTotal[];
    count: Count;
    /** The program and model that the lines are limited to, in words; empty for all. */
    only: string;
    /** The choices that limit the chart; they stand directly under it (AU-14). */
    controls?: Snippet;
  }

  interface Figure {
    readonly count: Count | null;
    readonly label: string;
    readonly icon: IconName | null;
    readonly value: string;
    readonly note: string;
  }

  const { total, pricesAsOf, lines, programs, count, only, controls }: Props = $props();
  const CHART: Readonly<Record<Count, string>> = { cost: 'Estimated cost', tokens: 'Tokens', sessions: 'Sessions' };
  const chart = $derived(`${CHART[count]} for each day (UTC)${only === '' ? '' : `, ${only} only`}`);
  const kinds = $derived(tokenParts(total).map((part) => `${part.label} ${tokens(part.tokens)}`).join(' · '));
  const figures = $derived<Figure[]>([
    { count: 'cost', label: 'Cost, estimate', icon: null, value: costText(total), note: estimateNote(shortDay(pricesAsOf), total.unpricedTokens) },
    { count: 'sessions', label: 'Sessions', icon: 'carbon:terminal', value: whole(total.sessions), note: '' },
    { count: null, label: 'Prompts', icon: 'carbon:edit', value: whole(total.prompts), note: '' },
    { count: null, label: 'Tool calls', icon: 'carbon:tool-kit', value: whole(total.toolCalls), note: '' },
    { count: 'tokens', label: 'Tokens', icon: 'carbon:chip', value: tokens(totalTokens(total)), note: kinds },
  ]);
  /** The figure of what the page counts leads; the others follow it as a quiet list (AU-12). */
  const lead = $derived(figures.find((figure) => figure.count === count) ?? figures[0]);
  const rest = $derived(figures.filter((figure) => figure !== lead));

  function valueText(value: number | null): string {
    if (value === null) return NO_PRICE;
    if (count === 'cost') return costText({ estimatedCostUsd: value });
    return count === 'tokens' ? `${tokens(value)} tokens` : `${whole(value)} sessions`;
  }

  /** An axis label is short: whole dollars from $10, cents below. */
  function axisValue(value: number): string {
    if (count === 'cost') return value >= 10 || value === 0 ? `$${whole(value)}` : costText({ estimatedCostUsd: value });
    // Small ranges use fractional grid steps. Rounding these would label several lines with the same count.
    if (!Number.isInteger(value)) return '';
    return count === 'tokens' ? tokens(value) : whole(value);
  }

  function shareText(share: number): string {
    return share > 0 && share < 0.01 ? '<1%' : `${String(Math.round(share * 100))}%`;
  }
</script>

<!-- The totals of the choices of the page: the lead figure, each program, the other figures and one line for each program
     over the days (AIS-020, AIS-021). -->
<section class="totals" aria-label="Totals">
  <div class="side">
    {#if lead !== undefined}
      <div class="lead">
        <span class="label">{lead.label}</span>
        <span class="value"><Odometer value={lead.value} /></span>
        {#if lead.note !== ''}<span class="note">{lead.note}</span>{/if}
      </div>
    {/if}
    {#if programs.length > 0}
      <ul class="programs" aria-label="By program">
        {#each programs as program (program.source)}
          <li>
            <Icon name={programIcon(program.source)} size="sm" />
            <span class="name">{sourceName(program.source)}</span>
            <span class="amount"><Odometer value={valueText(program.value)} /></span>
            {#if program.share !== null}
              <span class="share"><Odometer value={shareText(program.share)} /></span>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}
    <dl class="figures">
      {#each rest as figure (figure.label)}
        <div>
          <dt class:marked={figure.icon !== null}>{#if figure.icon !== null}<Icon name={figure.icon} size="sm" />{/if}{figure.label}</dt>
          <dd><Odometer value={figure.value} /></dd>
          {#if figure.note !== ''}<dd class="note">{figure.note}</dd>{/if}
        </div>
      {/each}
    </dl>
  </div>
  <div class="plot">
    <DayChart title={chart} {lines} {axisValue} dayValue={valueText} />
    {#if controls}{@render controls()}{/if}
  </div>
</section>

<style>
  .plot {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-inline-size: 0;
  }

  /* The figures at the side and the chart beside them; in a narrow window the chart goes under the figures. No panel: one
     line under them closes them off (operator, 2026-12-04). */
  .totals {
    display: grid;
    grid-template-columns: minmax(calc(var(--space-16) * 3.5), 1fr) minmax(0, 2.4fr);
    gap: var(--space-6);
    align-items: start;
    padding-block-end: var(--space-4);
    border-block-end: var(--border-thin) solid var(--border-subtle);
  }

  .side {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    min-inline-size: 0;
  }

  .lead {
    display: flex;
    flex-direction: column;
    gap: var(--space-0);
  }

  .label {
    color: var(--text-secondary);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
    letter-spacing: var(--tracking-small);
  }

  .value {
    font-size: var(--text-2xl);
    font-weight: var(--weight-medium);
    font-variant-numeric: tabular-nums;
    letter-spacing: var(--tracking-display);
    line-height: var(--leading-tight);
  }

  .note {
    color: var(--text-secondary);
    font-size: var(--text-xs);
  }

  /* One line for each program: its mark, its name, its count and its share; the share is quieter. */
  .programs {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    list-style: none;
    font-size: var(--text-md);
  }

  .programs li {
    display: grid;
    grid-template-columns: var(--icon-sm) minmax(0, 1fr) auto calc(var(--space-8) + var(--space-1));
    column-gap: var(--space-2);
    align-items: center;
  }

  .figures div {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    column-gap: var(--space-2);
    align-items: center;
  }

  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .amount,
  .share,
  dd {
    font-variant-numeric: tabular-nums;
    text-align: end;
  }

  .share {
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  /* The other figures: a quiet list of label and value, each with its icon. */
  .figures {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    margin: 0;
    padding-block-start: var(--space-3);
    border-block-start: var(--border-thin) solid var(--border-subtle);
    font-size: var(--text-sm);
  }

  /* The label keeps the place of an icon when it has none, so the labels stand in one column. */
  dt {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding-inline-start: calc(var(--icon-sm) + var(--space-2));
    color: var(--text-secondary);
  }

  dt.marked {
    padding-inline-start: 0;
  }

  dd {
    margin: 0;
  }

  dd.note {
    grid-column: 1 / -1;
    padding-inline-start: calc(var(--icon-sm) + var(--space-2));
    text-align: start;
  }

  @media (width <= 60rem) {
    .totals {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
