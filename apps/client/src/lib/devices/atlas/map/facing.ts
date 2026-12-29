import type { Placement } from '../placements';

/** The side of the globe that the world view shows. */
export interface Facing {
  readonly longitude: number;
  readonly latitude: number;
}

/** A globe that leans further than this shows a pole in place of the devices. */
const MAX_LEAN = 40;
const RADIANS = Math.PI / 180;

/** The middle of the places on the sphere, so the world view opens on them; null when they have no common side. */
export function facing(places: readonly Placement[]): Facing | null {
  let x = 0;
  let y = 0;
  let z = 0;
  for (const { longitude, latitude } of places) {
    x += Math.cos(latitude * RADIANS) * Math.cos(longitude * RADIANS);
    y += Math.cos(latitude * RADIANS) * Math.sin(longitude * RADIANS);
    z += Math.sin(latitude * RADIANS);
  }
  if (Math.hypot(x, y, z) < places.length * 0.05 || places.length === 0) return null;
  const latitude = Math.atan2(z, Math.hypot(x, y)) / RADIANS;
  return { longitude: Math.atan2(y, x) / RADIANS, latitude: Math.max(-MAX_LEAN, Math.min(MAX_LEAN, latitude)) };
}
