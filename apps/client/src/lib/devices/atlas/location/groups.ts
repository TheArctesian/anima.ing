import type { MapPin, Placement, Placements } from '../placements';
import { districtAt } from '../projection';

// Missing = automatic. An empty name keeps that device separate.
export type Rules = ReadonlyMap<string, string>;
export interface Cluster extends MapPin {
  readonly groups: readonly MapPin[];
}

export function readRules(key: string): Rules {
  try {
    const stored: unknown = JSON.parse(localStorage.getItem(key) ?? '[]');
    const rules = new Map<string, string>();
    if (Array.isArray(stored)) for (const item of stored as unknown[]) {
      if (!Array.isArray(item)) continue;
      const [id, name] = item as unknown[];
      if (typeof id === 'string' && typeof name === 'string' && name.length <= 48) rules.set(id, name.trim());
    }
    return rules;
  } catch {
    return new Map();
  }
}

export function writeRules(key: string, rules: Rules): boolean {
  try {
    localStorage.setItem(key, JSON.stringify([...rules]));
    return true;
  } catch {
    return false;
  }
}

const radians = Math.PI / 180;
function metres(a: Placement, b: Placement): number {
  const dLat = Math.sin((a.latitude - b.latitude) * radians / 2);
  const dLon = Math.sin((a.longitude - b.longitude) * radians / 2);
  const h = dLat ** 2 + Math.cos(a.latitude * radians) * Math.cos(b.latitude * radians) * dLon ** 2;
  return 12_742_000 * Math.asin(Math.min(1, Math.sqrt(h)));
}

function centre(points: readonly Placement[], first: Placement): Placement {
  let latitude = 0;
  let longitude = 0;
  for (const point of points) {
    latitude += point.latitude;
    longitude += ((point.longitude - first.longitude + 540) % 360) - 180;
  }
  return {
    name: first.name, latitude: latitude / points.length,
    longitude: (first.longitude + longitude / points.length + 540) % 360 - 180,
  };
}

interface Batch {
  rule: string | undefined;
  anchor: Placement;
  points: Placement[];
  ids: string[];
}

export function groupsFor(ids: readonly string[], places: Placements, rules: Rules): MapPin[] {
  const batches: Batch[] = [];
  // Fixed anchors keep a chain of individually close neighbours from spanning a city.
  for (const id of [...ids].sort()) {
    const point = places[id];
    if (!point || !Object.hasOwn(places, id)) continue;
    const rule = rules.get(id);
    const match = rule === '' ? undefined : batches.find((batch) =>
      batch.rule === rule && metres(batch.anchor, point) <= (rule === undefined ? 50 : 1000));
    if (match) {
      match.points.push(point);
      match.ids.push(id);
    } else batches.push({ rule, anchor: point, points: [point], ids: [id] });
  }
  return batches.map(({ rule, anchor, points, ids: members }) => ({
    ...centre(points, anchor), ids: members, name: rule || anchor.name,
  }));
}

// Combine labels for display only. At street scale one pin can still contain
// several separately selectable groups at exactly the same coordinates.
export function clustersFor(groups: readonly MapPin[], zoom: number): Cluster[] {
  const radius = 1_330_000 / 2 ** Math.max(0, Math.floor(zoom) - 2);
  const clusters: { anchor: MapPin; members: MapPin[] }[] = [];
  for (const group of groups) {
    const match = clusters.find(({ anchor }) => metres(anchor, group) < radius);
    if (match) match.members.push(group);
    else clusters.push({ anchor: group, members: [group] });
  }
  return clusters.map(({ anchor, members }) => {
    const point = centre(members, anchor);
    const name = members.length === 1 ? anchor.name : districtAt(point)?.name ?? 'Nearby locations';
    return { ...point, name, ids: members.flatMap((member) => member.ids), groups: members };
  });
}

export function editRules(rules: Rules, ids: readonly string[], name?: string): Rules {
  const next = new Map(rules);
  for (const id of ids) {
    if (name === undefined) next.delete(id);
    else next.set(id, name);
  }
  return next;
}
