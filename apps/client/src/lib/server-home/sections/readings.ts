import type { DeviceMetricsView, MetricKind } from '$lib/metrics/api';
import type { Part, Readings } from '../home';
import { aged, partOf, sampled, secondsOf, type Read } from '../part';

/** A sample older than this is not the state of now, also when the hub still serves it. */
export const FRESH_SECONDS = 5 * 60;

/** The sample's own time is the time of the part, not the time of the answer. */
export function readingsPart(read: Read<DeviceMetricsView | null>, now: number): Part<Readings> {
  const part = partOf(read, (view) => (view === null ? null : readingsOf(view)));
  if (!sampled(part)) return part;
  const timed: Part<Readings> = { state: 'known', at: part.value.at, value: part.value.readings };
  return now - timed.at > FRESH_SECONDS ? aged(timed, null) : timed;
}

function readingsOf(view: DeviceMetricsView): { at: number; readings: Readings } | null {
  const at = secondsOf(view.readings?.at);
  if (view.readings == null || at === null) return null;
  const { cpuPercent, memoryPercent } = view.readings;
  return {
    at,
    readings: { cpu: cpuPercent, memoryPercent, memoryUsed: newest(view, 'MEMORY_BYTES', at), memoryTotal: null, uptime: newest(view, 'UPTIME_SECONDS', at) },
  };
}

/** The last value of a series, only when it belongs to the same sample as the readings. */
function newest(view: DeviceMetricsView, kind: MetricKind, at: number): number | null {
  const point = view.series.find((series) => series.kind === kind)?.points.at(-1);
  const time = secondsOf(point?.at);
  return point === undefined || time === null || Math.abs(at - time) > FRESH_SECONDS ? null : point.value;
}
