import type { Placement } from './placements';

export interface District {
  readonly name: string;
  readonly west: number;
  readonly east: number;
  readonly south: number;
  readonly north: number;
}

// Bounds of the bundled zoom-14 tile coverage. See static/atlas/NOTICE.txt.
const DISTRICTS: readonly District[] = [
  { name: 'Berkeley', west: -122.2998047, east: -122.2338867, south: 37.8401568, north: 37.8921955 },
  { name: 'Hong Kong', west: 114.2578125, east: 114.3237305, south: 22.2890964, north: 22.3500758 },
];

export function districtAt(place: Placement | undefined): District | null {
  if (place === undefined) return null;
  return DISTRICTS.find(({ west, east, south, north }) =>
    place.longitude >= west && place.longitude <= east && place.latitude >= south && place.latitude <= north,
  ) ?? null;
}
