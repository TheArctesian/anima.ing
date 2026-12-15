import type { ApplicationRoute } from '$lib/application-routes/api';
import { certificateStatus, needsYou, proofStatus } from '$lib/application-routes/route';
import { statusLabel } from '$lib/devices/card/card';
import { placeGroups, type ApplicationRow, type Place, type PlaceGroup } from '../list';
import type { AndroidInventory } from '../remote/inventory.svelte';
import type { ReadStatus } from '../store.svelte';

/** What the sections of Hosting read, as the overview takes it (HSE-019): it reads nothing of its own. */
export interface Reads {
  readonly hosting: { readonly status: ReadStatus; readonly problem: string; readonly olderHub?: boolean; readonly android?: AndroidInventory; readonly places: readonly Place[] };
  readonly routes: { readonly status: ReadStatus; readonly problem: string; readonly olderHub?: boolean; readonly routes: readonly ApplicationRoute[] };
  readonly now: Date;
}

/** The section that a number opens with Needs you chosen. */
export type Section = 'machines' | 'applications' | 'routes';

/** One number of the overview: what it counts, the count, and the word under it. */
export interface Figure {
  readonly section: Section;
  readonly title: string;
  /** The count, or a dash while it is read or when the read failed. */
  readonly value: string;
  readonly word: string;
  /** The word changes colour only when this is true. */
  readonly needsYou: boolean;
}

/** The one action of a line: open the device, show the row in the list, open the route, or read again. */
export type Action =
  | { readonly kind: 'device'; readonly id: string }
  | { readonly kind: 'application'; readonly machine: string; readonly row: string }
  | { readonly kind: 'route'; readonly id: string }
  | { readonly kind: 'read'; readonly section: 'hosting' | 'routes' };

/** One thing that needs the operator: what it is, why, and its one action. */
export interface Concern {
  readonly key: string;
  readonly what: string;
  readonly why: string;
  readonly action: Action;
}

const DASH = '–';

function needWord(count: number): string {
  return count === 1 ? '1 needs you' : `${String(count)} need you`;
}

type Heading = Pick<Figure, 'section' | 'title'>;

const MACHINES: Heading = { section: 'machines', title: 'Machines online' };
const APPLICATIONS: Heading = { section: 'applications', title: 'Applications running' };
const ROUTES: Heading = { section: 'routes', title: 'Routes verified' };

function pending(heading: Heading, status: ReadStatus): Figure {
  return { ...heading, value: DASH, word: status === 'failed' ? 'Not read' : 'Reading', needsYou: status === 'failed' };
}

/** A count of `total`, of which `needing` need the operator. */
function counted(heading: Heading, count: number, total: number, needing: number): Figure {
  return { ...heading, value: String(count), word: needing > 0 ? needWord(needing) : `of ${String(total)}`, needsYou: needing > 0 };
}

const applicationGroups = (places: readonly Place[]) =>
  placeGroups(places, { search: '', machine: '', show: 'all', view: 'applications' });

/** HSE-019: machines up, applications running and routes proven. Models ready waits for the copies of task L1-7 of compute-plan.md. */
export function figures(reads: Reads): readonly Figure[] {
  const { hosting, routes, now } = reads;
  const places = hosting.places;
  const phones = hosting.android?.hosts ?? [];
  // Permission to manage workloads is independent of the hub's device health.
  const available = phones.filter((host) => host.machine.state === 'UP').length;
  const down = places.filter((place) => place.state !== 'UP').length;
  const machines = hosting.status === 'ready' && !hosting.android?.reading ? counted(MACHINES, places.length - down + available, places.length + phones.length, down + phones.length - available) : pending(MACHINES, hosting.status);
  const applications = applicationCount(hosting);
  const proven = routes.routes.filter((route) => route.proof === 'PROVEN').length;
  const needing = routes.routes.filter((route) => needsYou(route, now)).length;
  return [machines, applications, routes.status === 'ready' ? counted(ROUTES, proven, routes.routes.length, needing) : pending(ROUTES, routes.status)];
}

function applicationCount({ status, places, android }: Reads['hosting']): Figure {
  const phones = android?.hosts ?? [];
  const mobile = phones.flatMap((host) => host.apps);
  const active = phones.reduce((count, host) => count + (host.status?.paused ? 0 : host.apps.filter((app) => app.active).length), 0);
  if (status !== 'ready' || android?.reading || places.some((place) => place.status === 'loading')) return pending(APPLICATIONS, status);
  const ready = places.filter((place) => place.status === 'ready');
  if (places.length > 0 && ready.length === 0 && !phones.some((host) => host.status)) return pending(APPLICATIONS, 'failed');
  const rows = applicationGroups(ready).flatMap((group) => group.rows);
  const running = active + rows.filter((row) => row.running).length;
  if (ready.length < places.length) return { ...APPLICATIONS, value: String(running), word: 'Partial', needsYou: true };
  return counted(APPLICATIONS, running, rows.length + mobile.length, rows.filter((row) => row.needsYou).length + phones.filter((host) => host.attention).length);
}

function routeWhy(route: ApplicationRoute, now: Date): string {
  return route.proof === 'PROVEN' ? certificateStatus(route, now).label : proofStatus(route).label;
}

/** HSE-019: each thing that needs the operator, in the order of the numbers, with one action each. */
export function concerns(reads: Reads): readonly Concern[] {
  const { hosting, routes, now } = reads;
  const lines: Concern[] = [];
  if (hosting.status === 'failed' && !hosting.olderHub) lines.push({ key: 'read/hosting', what: 'The machines', why: hosting.problem, action: { kind: 'read', section: 'hosting' } });
  const places = hosting.status === 'ready' ? hosting.places : [];
  lines.push(...androidConcerns(hosting));
  for (const place of places) {
    if (place.state !== 'UP') lines.push({ key: `machine/${place.id}`, what: place.name, why: statusLabel(place.state), action: { kind: 'device', id: place.id } });
    else if (place.status === 'failed' && !place.olderHub) lines.push({ key: `containers/${place.id}`, what: place.name, why: place.problem, action: { kind: 'read', section: 'hosting' } });
  }
  lines.push(...applicationGroups(places.filter((place) => place.status === 'ready')).flatMap(applicationConcerns));
  if (routes.status === 'failed' && !routes.olderHub) lines.push({ key: 'read/routes', what: 'The routes', why: routes.problem, action: { kind: 'read', section: 'routes' } });
  for (const route of routes.routes.filter((each) => routes.status === 'ready' && needsYou(each, now))) {
    lines.push({ key: `route/${route.id}`, what: route.name, why: routeWhy(route, now), action: { kind: 'route', id: route.id } });
  }
  return lines;
}

function androidConcerns(hosting: Reads['hosting']): Concern[] {
  const lines: Concern[] = [];
  for (const host of hosting.status === 'ready' ? hosting.android?.hosts ?? [] : []) {
    if (host.machine.state !== 'UP') lines.push({
      key: `machine/${host.machine.id}`, what: host.machine.name, why: statusLabel(host.machine.state),
      action: { kind: 'device', id: host.machine.id },
    });
    if (!hosting.android?.reading && host.attention) lines.push({
      key: `android/${host.machine.id}`, what: host.machine.name,
      why: host.status ? 'Paused for device resources' : host.machine.iosNode ? 'Enable foreground jobs on this device.' : 'Check Remote deployments on the phone.',
      action: { kind: 'read', section: 'hosting' },
    });
  }
  return lines;
}

function applicationConcerns(machine: PlaceGroup): Concern[] {
  const names = new Map<string, ApplicationRow[]>();
  for (const row of machine.rows) {
    const namesakes = names.get(row.name) ?? [];
    namesakes.push(row);
    names.set(row.name, namesakes);
  }
  return machine.rows.filter((row) => row.needsYou).map((row) => ({
    key: `row/${row.key}`,
    what: `${row.name} on ${machine.name}${discriminator(row, names.get(row.name) ?? [])}`,
    why: row.state,
    action: { kind: 'application', machine: machine.id, row: row.key },
  }));
}

function discriminator(row: ApplicationRow, namesakes: readonly ApplicationRow[]): string {
  if (namesakes.length < 2) return '';
  if (!row.grouped) return ' · Container';
  if (row.managedApplicationId === null) return ' · Compose project';
  const suffix = row.managedApplicationId.slice(-8);
  const collision = namesakes.some((other) => other.key !== row.key && other.managedApplicationId?.endsWith(suffix));
  return ` · Managed ${collision ? row.managedApplicationId : `…${suffix}`}`;
}
