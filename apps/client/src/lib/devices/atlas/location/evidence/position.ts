import type { ReadDeviceMapQuery } from '$lib/hub/generated/graphql';
import { placement, type Placement } from '../../placements';

export type Entry = ReadDeviceMapQuery['deviceMap'][number];

function withinLifetime(row: Entry, now: number): boolean {
  return Date.parse(row.observedAt ?? '') <= now + 60_000 && Date.parse(row.expiresAt ?? '') > now;
}

export function position(row: Entry, now: number, name: string): Placement | null {
  if (!row.automaticLocation) return null;
  if (row.latitude === null || row.longitude === null || row.accuracy === null || row.accuracy < 0) return null;
  const fix = placement(name.slice(0, 80), row.latitude, row.longitude);
  if (row.locationStatus === 'assigned' && row.source === 'verified_site') return fix;
  if (!['current', 'last-known'].includes(row.locationStatus)) return null;
  if (!withinLifetime(row, now)) return null;
  const lastKnown = row.locationStatus === 'last-known';
  const approximate = lastKnown || row.inherited || row.confidence !== 'high' || row.accuracy > 1000;
  return fix && { ...fix, approximate, lastKnown };
}
