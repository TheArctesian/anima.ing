import type { TimeWindow } from '$lib/charts/scales';
import type { DeviceMetricsView, MetricRange, MetricSeries } from '$lib/metrics/api';
import { chartsOf, tileFigures, type Chart } from '$lib/metrics/overview-charts';
import { seriesWindow } from '$lib/metrics/ranges';

/** HSE-018: A machine series, its last recorded value and its peak in the selected range. */
export interface HourTile {
  readonly title: string;
  readonly chart: Chart;
  /** Null when the hour has no sample. */
  readonly now: string | null;
  readonly peak: string | null;
}

/**
 * The primary charts are ordered like the Machines list: processor, memory, the disk of the reading (else the first disk) and
 * the VRAM of the first GPU with its own memory. The charts are those of the device page (MET-007), so a machine with no
 * series of a kind has no tile of it.
 */
export function metricTiles(view: Pick<DeviceMetricsView, 'series' | 'gpus' | 'readings'>, appCpu = false): { primary: readonly HourTile[]; additional: readonly HourTile[] } {
  const charts = chartsOf(view.series, view.gpus, appCpu);
  const find = (test: (chart: Chart) => boolean) => charts.find(test);
  const disks = charts.filter((chart) => chart.key.startsWith('disk:'));
  const mount = view.readings?.diskMount;
  const chosen: readonly (readonly [string, Chart | undefined])[] = [
    [appCpu ? 'Anima process CPU' : 'Processor', find((chart) => chart.key === 'cpu')],
    ['Memory', find((chart) => chart.key === 'memory')],
    ['', disks.find((chart) => chart.key === `disk:${mount ?? ''}`) ?? disks[0]],
    ['VRAM', find((chart) => /^gpu:\d+:vram$/.test(chart.key))],
  ];
  const primary = chosen.flatMap(([title, chart]) => chart === undefined ? [] : [tile(chart, title)]);
  const used = new Set(primary.map(({ chart }) => chart.key));
  const additional = [
    ...charts.filter((chart) => !used.has(chart.key)),
    ...view.series.flatMap((series) => resourceChart(series)),
  ].map((chart) => tile(chart));
  return { primary, additional };
}

function tile(chart: Chart, title = ''): HourTile {
  const figures = tileFigures(chart);
  return { title: title === '' ? chart.title : title, chart, now: figures?.now ?? null, peak: figures?.peak ?? null };
}

function resourceChart(series: MetricSeries): readonly Chart[] {
  if (series.kind !== 'GPU_POWER_W' && series.kind !== 'GPU_TEMPERATURE_C') return [];
  const unit = series.kind === 'GPU_POWER_W' ? 'W' : '°C';
  const title = series.kind === 'GPU_POWER_W' ? 'Power' : 'Temperature';
  return [{
    key: `${series.kind}:${series.gpuIndex ?? series.label}`,
    title: `${series.label} ${title.toLowerCase()}`,
    series: [{ label: title, colour: 1, points: series.points.map((point) => ({ ...point, at: Date.parse(point.at) })) }],
    axis: 'open',
    format: (value) => `${new Intl.NumberFormat(undefined, { maximumFractionDigits: 1 }).format(value)} ${unit}`,
  }];
}

/** Align each chart to the same selected range and preserve missing buckets. */
export function metricSpan(tiles: readonly HourTile[], range: MetricRange, now: number): TimeWindow {
  const times = tiles.flatMap((tile) => tile.chart.series.flatMap((line) => line.points.map((point) => point.at)));
  return seriesWindow(range, new Date(now), times);
}
