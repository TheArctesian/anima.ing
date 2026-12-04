import type { TimeWindow } from '$lib/charts/scales';
import type { DeviceMetricsView } from '$lib/metrics/api';
import { chartsOf, tileFigures, type Chart } from '$lib/metrics/overview-charts';
import { seriesWindow } from '$lib/metrics/ranges';

/** HSE-018: one tile of the page of a machine: a resource now, the line of its last hour and the peak of that hour. */
export interface HourTile {
  readonly title: string;
  readonly chart: Chart;
  /** Null when the hour has no sample. */
  readonly now: string | null;
  readonly peak: string | null;
}

/**
 * The tiles in the order of the meters of Machines: processor, memory, the disk of the reading (else the first disk) and
 * the VRAM of the first GPU with its own memory. The charts are those of the device page (MET-007), so a machine with no
 * series of a kind has no tile of it.
 */
export function hourTiles(view: Pick<DeviceMetricsView, 'series' | 'gpus' | 'readings'>): readonly HourTile[] {
  const charts = chartsOf(view.series, view.gpus);
  const find = (test: (chart: Chart) => boolean) => charts.find(test);
  const disks = charts.filter((chart) => chart.key.startsWith('disk:'));
  const mount = view.readings?.diskMount;
  const chosen: readonly (readonly [string, Chart | undefined])[] = [
    ['Processor', find((chart) => chart.key === 'cpu')],
    ['Memory', find((chart) => chart.key === 'memory')],
    ['', disks.find((chart) => chart.key === `disk:${mount ?? ''}`) ?? disks[0]],
    ['VRAM', find((chart) => /^gpu:\d+:vram$/.test(chart.key))],
  ];
  return chosen.flatMap(([title, chart]) => {
    if (chart === undefined) return [];
    const figures = tileFigures(chart);
    return [{ title: title === '' ? chart.title : title, chart, now: figures?.now ?? null, peak: figures?.peak ?? null }];
  });
}

/** The last hour before `now` (milliseconds since the epoch), or before the newest point of an earlier answer (FND-007). */
export function hourSpan(tiles: readonly HourTile[], now: number): TimeWindow {
  const times = tiles.flatMap((tile) => tile.chart.series.flatMap((line) => line.points.map((point) => point.at)));
  return seriesWindow('HOUR', new Date(now), times);
}
