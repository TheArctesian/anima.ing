<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import { plotDomain, valuePosition, type ChartPoint, type ChartSelection, type ReplyChart as Chart } from './chart';

  interface Props {
    chart: Chart;
    onSelection?: ((value: ChartSelection) => boolean) | undefined;
  }

  const { chart, onSelection }: Props = $props();
  let selected = $state<readonly ChartPoint[]>([]);
  let detail = $state('');
  let problem = $state('');
  const id = $props.id();
  const domain = $derived(plotDomain(chart.series));
  const zero = $derived(valuePosition(0, domain));
  const number = new Intl.NumberFormat(undefined, { maximumSignificantDigits: 21 });

  function shown(value: number): string {
    return chart.unit === '' ? number.format(value) : `${number.format(value)} ${chart.unit}`;
  }

  function same(a: ChartPoint, b: ChartPoint): boolean {
    return a.category === b.category && a.series === b.series;
  }

  function describe(point: ChartPoint): string {
    return `${point.series}, ${point.category}, ${shown(point.value)}`;
  }

  function toggle(point: ChartPoint): void {
    selected = selected.some((item) => same(item, point)) ? selected.filter((item) => !same(item, point)) : [...selected, point];
    detail = describe(point);
    problem = '';
  }

  function pointsFor(series: Chart['series'][number]): ChartPoint[] {
    return chart.categories.flatMap((category, index) => {
      const value = series.values[index];
      return value === undefined || value === null ? [] : [{ series: series.label, category, value }];
    });
  }

  function hasSeries(points: readonly ChartPoint[]): boolean {
    return points.length > 0 && points.every((point) => selected.some((item) => same(item, point)));
  }

  function toggleSeries(series: Chart['series'][number]): void {
    const points = pointsFor(series);
    const rest = selected.filter((point) => point.series !== series.label);
    selected = hasSeries(points) ? rest : [...rest, ...points];
    detail = series.label;
    problem = '';
  }

  function send(): void {
    if (onSelection === undefined || selected.length === 0) return;
    const delivered = onSelection({ title: chart.title, unit: chart.unit, points: selected });
    if (delivered) selected = [];
    problem = delivered ? '' : 'The selected chat could not accept these data points.';
  }
</script>

<figure aria-labelledby="{id}-title">
  <figcaption id="{id}-title">{chart.title}</figcaption>
  <ul class="legend" aria-label="Chart series">
    {#each chart.series as series (series.label)}
      {@const points = pointsFor(series)}
      <li>
        <FormButton tone="ghost" size="sm" aria-label={'Select series ' + series.label} aria-pressed={hasSeries(points)} disabled={points.length === 0} onclick={() => toggleSeries(series)}>
          <span class="sample" aria-hidden="true" style:--series="var(--chart-series-{series.colour})"></span>{series.label}
        </FormButton>
      </li>
    {/each}
  </ul>
  <div class="chart-area">
    <div class="axis" aria-hidden="true">
      <span>{shown(domain.high)}</span>
      <span>{shown(domain.low)}</span>
    </div>
    <!-- svelte-ignore a11y_no_noninteractive_tabindex (The scroll region takes focus for keyboard panning.) -->
    <div class="scroll" role="region" aria-label="Chart data points" tabindex="0">
      <div class="groups" style:--series-count={chart.series.length}>
        {#each chart.categories as category, column (category)}
          <div class="group">
            <div class="bars" style:--zero="{zero}%">
              {#each chart.series as series (series.label)}
                {@const value = series.values[column] ?? null}
                {#if value === null}
                  <span aria-hidden="true"></span>
                {:else}
                  {@const point = { series: series.label, category, value }}
                  {@const position = valuePosition(value, domain)}
                  <button
                    type="button"
                    class="point"
                    aria-label={describe(point)}
                    aria-pressed={selected.some((item) => same(item, point))}
                    title={describe(point)}
                    style:--series="var(--chart-series-{series.colour})"
                    style:--start="{Math.min(zero, position)}%"
                    style:--size="{Math.abs(zero - position)}%"
                    onfocus={() => (detail = describe(point))}
                    onpointerenter={() => (detail = describe(point))}
                    onclick={() => toggle(point)}
                  ><span class="bar"></span></button>
                {/if}
              {/each}
            </div>
            <span class="category" title={category}>{category}</span>
          </div>
        {/each}
      </div>
    </div>
  </div>
  {#if detail !== ''}<p class="detail">{detail}</p>{/if}
  {#if onSelection !== undefined}
    <FormButton size="sm" disabled={selected.length === 0} onclick={send}>Add selected points to chat</FormButton>
    {#if problem !== ''}<p role="alert">{problem}</p>{/if}
  {/if}
  <details>
    <summary>Data table</summary>
    <div class="scroll">
      <table>
        <caption>{chart.title}</caption>
        <thead><tr><th scope="col">Category</th>{#each chart.series as series (series.label)}<th scope="col">{series.label}</th>{/each}</tr></thead>
        <tbody>
          {#each chart.categories as category, column (category)}
            <tr>
              <th scope="row">{category}</th>
              {#each chart.series as series (series.label)}
                {@const value = series.values[column] ?? null}
                <td>{value === null ? 'No value' : shown(value)}</td>
              {/each}
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  </details>
</figure>

<style>
  figure {
    display: grid;
    gap: var(--space-2);
    min-inline-size: 0;
    margin: 0;
    padding: var(--space-3);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
  }

  figcaption {
    font-weight: var(--weight-medium);
  }

  .legend {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-4);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .legend li {
    display: flex;
    gap: var(--space-2);
    align-items: center;
  }

  .sample {
    display: inline-block;
    inline-size: var(--space-2);
    block-size: var(--space-2);
    margin-inline-end: var(--space-2);
    background: var(--series);
  }

  .chart-area {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: var(--space-2);
  }

  .axis {
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    block-size: calc(var(--space-16) * 2);
  }

  .axis,
  .category,
  .detail {
    color: var(--chart-axis);
    font-size: var(--text-xs);
    font-variant-numeric: tabular-nums;
  }

  .scroll {
    overflow-x: auto;
    min-inline-size: 0;
  }

  .groups {
    display: grid;
    /* Leave the edge points clear of the scroller's pixel-rounded clip at fractional panel widths. */
    padding-inline: var(--border-focus);
    grid-auto-flow: column;
    grid-auto-columns: minmax(calc(var(--space-8) * var(--series-count)), 1fr);
    gap: var(--space-2);
  }

  .group {
    min-inline-size: 0;
  }

  .bars {
    position: relative;
    display: grid;
    grid-template-columns: repeat(var(--series-count), minmax(0, 1fr));
    block-size: calc(var(--space-16) * 2);
    border-block: var(--border-thin) solid var(--chart-grid);
  }

  .bars::before {
    position: absolute;
    inset-inline: 0;
    inset-block-start: var(--zero);
    border-block-start: var(--border-thin) solid var(--chart-grid);
    content: '';
  }

  .point {
    position: relative;
    display: block;
    padding: 0;
    border: 0;
    background: transparent;
  }

  .point:hover,
  .point[aria-pressed='true'] {
    background: var(--surface-hover);
  }

  .point:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: calc(0px - var(--border-focus));
  }

  .bar {
    position: absolute;
    inset-inline: var(--space-1);
    inset-block-start: var(--start);
    block-size: max(var(--border-thin), var(--size));
    background: var(--series);
  }

  .category {
    display: block;
    overflow: hidden;
    text-align: center;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .detail {
    margin: 0;
  }

  table {
    inline-size: 100%;
    border-collapse: collapse;
    text-align: start;
  }

  th,
  td {
    padding: var(--space-1) var(--space-2);
    border-block-end: var(--border-thin) solid var(--border-subtle);
    text-align: start;
  }
</style>
