<script lang="ts">
  import LineChart from '$lib/charts/LineChart.svelte';
  import { shortDay, type DayLines } from './shape';

  interface Props {
    /** What the chart counts, for each UTC day; its accessible name. */
    title: string;
    lines: DayLines;
    /** The text of a value on the value axis. */
    axisValue: (value: number) => string;
    /** The text of a value of one day. */
    dayValue: (value: number | null) => string;
  }

  const { title, lines, axisValue, dayValue }: Props = $props();
  const count = $derived(lines.days.length);
  const many = $derived(lines.series.length > 1);

  /** The centre of day `index`, as a share of the plot: the line has a point at each day, the first at 0 and the last at 1. */
  const centre = (index: number) => (count <= 1 ? 1 : index / (count - 1));
  /** A tip near an end of the plot stands inside it. */
  const side = (index: number) => (centre(index) < 0.2 ? 'start' : centre(index) > 0.8 ? 'end' : 'middle');
</script>

<!-- One line for each program, filled down to zero (AIS-020). Under the pointer a day shows its value and the part of each
     line; each day is also text for a screen reader, so the chart never relies on colour or on a pointer. -->
<div class="day-chart">
  <LineChart {title} series={lines.series} span={lines.span} axis="open" format={axisValue} zone="utc" curve="smooth" />
  <ol class="days" aria-label={title}>
    {#each lines.days as day, index (day.day)}
      <li style:--at={centre(index)} style:--width={count <= 1 ? 1 : 1 / (count - 1)} class={side(index)}>
        <span class="sr">{day.day}: {dayValue(day.value)}</span>
        <span class="tip" aria-hidden="true">
          <b>{shortDay(day.day)}</b>
          <span class="sum">{dayValue(day.value)}</span>
          {#if many}
            {#each lines.series as line, at (line.label)}
              <span class="part" style:--series="var(--chart-series-{line.colour})">{line.label} {dayValue(day.parts[at] ?? null)}</span>
            {/each}
          {/if}
        </span>
      </li>
    {/each}
  </ol>
</div>

<style>
  .day-chart {
    /* The value column and the plot of ChartFrame; the days and the axis stand on the same plot. */
    --chart-value-gutter: calc(var(--space-12) + var(--space-2));
    --chart-plot-height: calc(var(--space-16) * 3.75);

    position: relative;
    min-inline-size: 0;
  }

  .days {
    position: absolute;
    inset-inline: calc(var(--chart-value-gutter) + var(--space-2)) 0;
    inset-block-start: var(--space-2);
    block-size: var(--chart-plot-height);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  /* Each day is a column centred on its point; the columns of the two ends go half outside the plot. */
  .days li {
    position: absolute;
    inset-block: 0;
    inset-inline-start: calc((var(--at) - var(--width) / 2) * 100%);
    inline-size: calc(var(--width) * 100%);
  }

  .days li::after {
    position: absolute;
    inset-block: 0;
    inset-inline-start: 50%;
    border-inline-start: var(--border-thin) solid var(--chart-axis);
    content: '';
    opacity: 0;
  }

  .tip {
    position: absolute;
    inset-block-start: 0;
    inset-inline-start: 50%;
    display: none;
    flex-direction: column;
    gap: var(--space-0);
    padding: var(--space-2) var(--space-3);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    background: var(--surface-raised);
    box-shadow: var(--elevation-2);
    font-size: var(--text-xs);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
    translate: -50% 0;
    pointer-events: none;
  }

  .start .tip {
    translate: 0 0;
  }

  .end .tip {
    translate: -100% 0;
  }

  .days li:hover::after {
    opacity: 1;
  }

  .days li:hover .tip {
    display: flex;
  }

  .tip b {
    font-weight: var(--weight-medium);
  }

  .sum {
    font-size: var(--text-sm);
  }

  .part {
    color: var(--text-secondary);
    display: flex;
    align-items: center;
    gap: var(--space-1);
  }

  .part::before {
    inline-size: var(--space-2);
    block-size: var(--border-focus);
    background: var(--series);
    content: '';
  }

  .sr {
    position: absolute;
    overflow: hidden;
    inline-size: 1px;
    block-size: 1px;
    clip-path: inset(50%);
    white-space: nowrap;
  }
</style>
