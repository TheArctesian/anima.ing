import type { Region } from '$lib/desktop/link/exit';
import type { LinkDevice } from '$lib/link/api';

// Approximate city centres, never the physical address of a node.
const centres: Record<string, [string, string, number, number]> = {
  ams: ['NL', 'Amsterdam', 52.37, 4.9], atl: ['US', 'Atlanta', 33.75, -84.39], blr: ['IN', 'Bengaluru', 12.97, 77.59], bom: ['IN', 'Mumbai', 19.08, 72.88],
  cdg: ['FR', 'Paris', 48.86, 2.35], del: ['IN', 'Delhi', 28.61, 77.21], dfw: ['US', 'Dallas', 32.78, -96.8], ewr: ['US', 'Newark', 40.74, -74.17],
  fra: ['DE', 'Frankfurt', 50.11, 8.68], hnl: ['US', 'Honolulu', 21.31, -157.86], icn: ['KR', 'Seoul', 37.57, 126.98], itm: ['JP', 'Osaka', 34.69, 135.5],
  jnb: ['ZA', 'Johannesburg', -26.2, 28.05], lax: ['US', 'Los Angeles', 34.05, -118.24], lhr: ['GB', 'London', 51.51, -0.13], mad: ['ES', 'Madrid', 40.42, -3.7],
  man: ['GB', 'Manchester', 53.48, -2.24], mel: ['AU', 'Melbourne', -37.81, 144.96], mex: ['MX', 'Mexico City', 19.43, -99.13], mia: ['US', 'Miami', 25.76, -80.19],
  mxp: ['IT', 'Milan', 45.46, 9.19], nrt: ['JP', 'Tokyo', 35.68, 139.69], ord: ['US', 'Chicago', 41.88, -87.63], sao: ['BR', 'São Paulo', -23.55, -46.63],
  scl: ['CL', 'Santiago', -33.45, -70.67], sea: ['US', 'Seattle', 47.61, -122.33], sgp: ['SG', 'Singapore', 1.35, 103.82], sjc: ['US', 'San Jose', 37.34, -121.89],
  sto: ['SE', 'Stockholm', 59.33, 18.07], syd: ['AU', 'Sydney', -33.87, 151.21], tlv: ['IL', 'Tel Aviv', 32.08, 34.78], waw: ['PL', 'Warsaw', 52.23, 21.01], yto: ['CA', 'Toronto', 43.65, -79.38],
};

const countries = new Intl.DisplayNames(['en'], { type: 'region' });

export function locationOf(region: Region) {
  const { id, country, city } = region;
  const nation = /^[A-Z]{2}$/.test(country) ? countries.of(country) ?? country : country;
  const flag = /^[A-Z]{2}$/.test(country) ? Array.from(country, (c) => String.fromCodePoint(127397 + c.charCodeAt(0))).join('') : '';
  const point = Object.hasOwn(centres, id) ? centres[id] : undefined;
  return { ...region, nation, flag, place: point && { name: city, latitude: point[2], longitude: point[3], approximate: true } };
}
export type Location = ReturnType<typeof locationOf>;

// Geography for the globe and node profiles. A map pin alone never indicates paid capacity.
export function mapLocations(): Location[] {
  return Object.entries(centres).map(([id, [country, city]]) => locationOf({ id, country, city }))
    .sort((a, b) => a.nation.localeCompare(b.nation) || a.city.localeCompare(b.city));
}

export function nodeRegion(name: string): string | undefined {
  return /^exit-([a-z0-9]+)-[a-z0-9-]+-[a-f0-9]{8}$/.exec(name)?.[1];
}

export function displayNode(name: string): string {
  const region = nodeRegion(name);
  return region ? name.slice(5 + region.length + 1, -9) : name;
}

export function preferred(nodes: readonly LinkDevice[], saved: string): LinkDevice | undefined {
  return nodes.find((item) => item.fingerprint === saved) ?? nodes.find((item) => item.path === 'DIRECT') ?? nodes[0];
}

export const nodeTypes = ['Workstation', 'Local server', 'Cloud server'] as const;
export type NodeType = typeof nodeTypes[number];

export function nodeType(node: LinkDevice, profiles: Record<string, string>, inventory: ReadonlyMap<string, string>): NodeType {
  const saved = profiles['type.' + node.key];
  const override = nodeTypes.find((type) => type === saved);
  if (override) return override;
  const kind = inventory.get(node.address)?.toLowerCase();
  if (nodeRegion(node.name) || kind === 'cloud server' || kind === 'cloud-server') return 'Cloud server';
  return kind === 'server' || kind === 'local server' || kind === 'local-server' ? 'Local server' : 'Workstation';
}
