import { raisedWarnings } from '../actions/actions';
import type { CardDevice } from '../api';

type DeviceHealth = Pick<CardDevice, 'status' | 'accessWarnings'>;
const HEALTH = ['up', 'warning', 'down', 'maintenance', 'unknown'] as const;
type Health = (typeof HEALTH)[number];

function healthOf(device: DeviceHealth): Health {
  if (device.status === 'DOWN') return 'down';
  if (device.status === 'MAINTENANCE') return 'maintenance';
  if (device.status === 'UNKNOWN') return 'unknown';
  return device.status === 'DEGRADED' || raisedWarnings(device.accessWarnings).length > 0 ? 'warning' : 'up';
}

export function healthCounts(devices: readonly (DeviceHealth | undefined)[]) {
  const counts = new Map<Health, number>();
  for (const device of devices) {
    if (device === undefined) continue;
    const health = healthOf(device);
    counts.set(health, (counts.get(health) ?? 0) + 1);
  }
  return HEALTH.flatMap((health) => {
    const count = counts.get(health);
    const label = health === 'maintenance' ? 'in maintenance' : health;
    return count === undefined ? [] : [{ health, count, label: `${count} ${label}` }];
  });
}
