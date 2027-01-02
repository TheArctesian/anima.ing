export interface Placement {
  // The coordinates are only a region.
  readonly approximate?: boolean;
  // The coordinates are exact, but only a regional report supports them.
  readonly probable?: boolean;
  // Metres around a reported position.
  readonly accuracy?: number;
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

const radians = Math.PI / 180;
export function metres(a: Placement, b: Placement): number {
  const dLat = Math.sin((a.latitude - b.latitude) * radians / 2);
  const dLon = Math.sin((a.longitude - b.longitude) * radians / 2);
  const h = dLat ** 2 + Math.cos(a.latitude * radians) * Math.cos(b.latitude * radians) * dLon ** 2;
  return 12_742_000 * Math.asin(Math.min(1, Math.sqrt(h)));
}

// A pin is set by hand, so it can be this far from a precise report of the same place.
const PIN_SLACK = 250;

// A pin names where a device usually is. A report from elsewhere replaces it. A pin without a
// report stays, because nothing contradicts it.
export function settlePins(pins: Placements, reports: Placements): Placements {
  return Object.fromEntries(Object.entries(pins).map(([id, pin]) => {
    const report = Object.hasOwn(reports, id) ? reports[id] : undefined;
    if (!report) return [id, pin];
    if (metres(pin, report) > (report.accuracy ?? 0) + PIN_SLACK) return [id, report];
    return [id, report.approximate ? { ...pin, probable: true } : pin];
  }));
}
