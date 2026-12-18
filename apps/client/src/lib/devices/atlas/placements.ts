export interface Placement {
  readonly lastKnown?: boolean;
  readonly approximate?: boolean;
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
