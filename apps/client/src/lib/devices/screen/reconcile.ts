import { addBeat, latestBeats, type Beat } from '$lib/checks/heartbeats';
import type { DeviceList } from '../list';
import type { CardDevice } from '../api';

/** A configuration read can overlap a live push. Keep newer telemetry and
 * return the original row when its GraphQL fields have not changed. */
function reconcileRow(row: CardDevice, current: CardDevice, before: CardDevice | undefined): CardDevice {
  let next = row;
  if (before && before.status !== current.status) next = { ...next, status: current.status };
  if (current.readings && before?.readings !== current.readings) next = { ...next, readings: current.readings };
  return JSON.stringify(current) === JSON.stringify(next) ? current : next;
}

export function reconcile(
  result: DeviceList,
  current: DeviceList | null,
  before: DeviceList | null,
  beats: Map<string, readonly Beat[]>,
): DeviceList {
  const prior = new Map(before?.devices.map((row) => [row.id, row]));
  const live = new Map(current?.devices.map((row) => [row.id, row]));
  const devices = result.devices.map((row) => {
    const known = live.get(row.id);
    const next = known ? reconcileRow(row, known, prior.get(row.id)) : row;
    if (known !== next || !beats.has(row.id)) {
      const checks = new Set(row.checks.map((check) => check.id));
      let history = latestBeats(row.checks);
      for (const beat of beats.get(row.id) ?? []) {
        if (checks.has(beat.checkId)) history = addBeat(history, beat);
      }
      beats.set(row.id, history);
    }
    return next;
  });
  const retained = new Set(devices.map((row) => row.id));
  for (const id of beats.keys()) if (!retained.has(id)) beats.delete(id);
  if (current && current.totalCount === result.totalCount && current.endCursor === result.endCursor &&
      current.hasNextPage === result.hasNextPage && current.devices.length === devices.length &&
      devices.every((row, index) => row === current.devices[index])) return current;
  return { ...result, devices };
}
