export interface Placement {
  readonly name: string;
  readonly latitude: number;
  readonly longitude: number;
}

export type Placements = Readonly<Record<string, Placement>>;

export interface MapPin extends Placement {
  readonly ids: readonly string[];
}

export function placement(name: string, latitude: number, longitude: number): Placement | null {
  const label = name.trim();
  return label !== '' && label.length <= 80 && Math.abs(latitude) <= 85 && Math.abs(longitude) <= 180
    ? { name: label, latitude, longitude }
    : null;
}

function parsed(value: unknown): Placement | null {
  if (typeof value !== 'object' || value === null) return null;
  const { name, latitude, longitude } = value as Record<string, unknown>;
  if (typeof name !== 'string' || typeof latitude !== 'number' || typeof longitude !== 'number') return null;
  return placement(name, latitude, longitude);
}

export function readPlacements(key: string): Placements {
  try {
    const value: unknown = JSON.parse(localStorage.getItem(key) ?? '{}');
    if (typeof value !== 'object' || value === null || Array.isArray(value)) return {};
    const accepted = Object.entries(value).flatMap(([id, entry]) => {
      const place = parsed(entry);
      return place === null ? [] : [[id, place] as const];
    });
    return Object.fromEntries(accepted);
  } catch {
    return {};
  }
}

export function writePlacements(key: string, placements: Placements): boolean {
  try {
    localStorage.setItem(key, JSON.stringify(placements));
    return true;
  } catch {
    return false;
  }
}

export function pinsFor(ids: readonly string[], places: Placements, zoom: number): MapPin[] {
  const pins: MapPin[] = [];
  for (const id of ids) {
    if (!Object.hasOwn(places, id)) continue;
    const place = places[id];
    if (place === undefined) continue;
    const near = pins.findIndex((pin) => distance(pin, place) < 12 / zoom);
    const pin = pins[near];
    if (pin === undefined) pins.push({ ...place, ids: [id] });
    else pins[near] = { ...pin, ids: [...pin.ids, id] };
  }
  return pins;
}

function distance(first: Placement, second: Placement): number {
  const width = Math.abs(first.longitude - second.longitude);
  return Math.hypot(Math.min(width, 360 - width), first.latitude - second.latitude);
}
