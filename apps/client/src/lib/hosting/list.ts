import type { HubCode } from '$lib/hub/hub';
import type { Container, ImageUpdate } from '$lib/containers/api';
import { NO_PROJECT, PROJECT_STATES, projectGroups, type ContainerRow, type Tone } from '$lib/containers/rows';
import { brandMark, type BrandMark } from '$lib/brands/mark';
import { statusLabel } from '$lib/devices/card/card';
import type { Machine } from './api';
import { memberships, observedState, runningMembers, type Membership } from './applications/membership';

/** What the hub has answered for one machine, as the store keeps it. */
export interface Place extends Machine {
  readonly status: 'loading' | 'ready' | 'failed';
  /** Why the containers did not load, in the hub's words; empty when they did. */
  readonly problem: string;
  readonly problemCode?: HubCode;
  readonly olderHub?: boolean;
  readonly containers: readonly Container[];
  /** HOST-021: empty until the operator asked. */
  readonly updates: readonly ImageUpdate[];
}

/** The choice of HSE-002: all rows, the rows that need the operator, or the rows that Anima did not install. */
export type Show = 'all' | 'needs-you' | 'not-managed';

/** HOST-034: the rows are the applications (a Compose project is one row), or each container of each machine. */
export type View = 'applications' | 'containers';

export interface Narrowing {
  /** Text of the field: a part of the name of an application or a container, across all machines. */
  readonly search: string;
  /** The identifier of one machine, or empty for all. */
  readonly machine: string;
  readonly show: Show;
  readonly view: View;
  /** HSE-021: the rows of each machine by name, or the rows that need the operator first. */
  readonly sort?: ApplicationSort;
}

export type ApplicationSort = 'name' | 'state';

export const APPLICATION_SORTS: readonly { readonly value: ApplicationSort; readonly label: string }[] = [
  { value: 'name', label: 'Name' },
  { value: 'state', label: 'State' },
];

/** One row of the list: an application of several containers, or one container (HOST-051). */
export interface ApplicationRow {
  /** Unique in the list: the machine and the project or the container. */
  readonly key: string;
  readonly selectionId: string;
  readonly runningCount: number;
  readonly grouped: boolean;
  readonly projectControls: boolean;
  readonly name: string;
  /** HSE-020: the brand mark of its program, found by its name and its images, else its first letter. */
  readonly mark: BrandMark;
  /** What it is: "Compose project" or the image of the one container. */
  readonly what: string;
  readonly state: string;
  readonly tone: Tone;
  readonly running: boolean;
  readonly needsYou: boolean;
  /** The completed AnimaOS apply associated with the observed container or all project members. */
  readonly managedApplicationId: string | null;
  /** HOST-021: the number of containers with a newer image; null until the operator asked. */
  readonly newer: number | null;
  /** The containers; an application opens to them. */
  readonly containers: readonly ContainerRow[];
  /**
   * HOST-030: the folder from which Compose started a project and its files, as Docker says; null and empty for a
   * container with no project, or when Docker has no such label.
   */
  readonly folder: string | null;
  readonly files: readonly string[];
  /** HOST-031: whether the machine reports the project adopted at the machine; null when it is not known or not a project. */
  readonly adopted: boolean | null;
  /** HOST-031: the folder and the files that the machine recorded at the adoption; null and empty when not adopted. */
  readonly adoptedFolder: string | null;
  readonly adoptedFiles: readonly string[];
}

/** The rows of one machine (HSE-002): its header, then its rows, or one short row when nothing is installed. */
export interface PlaceGroup {
  readonly id: string;
  readonly name: string;
  /** The status of the machine as the Devices page words it, with its colour (MAT-005: the word is always beside it). */
  readonly state: string;
  readonly tone: Tone;
  readonly status: Place['status'];
  readonly problem: string;
  /** "3 of 4 running", over all its containers; empty while the containers load or when they did not. */
  readonly summary: string;
  readonly rows: readonly ApplicationRow[];
  /** The machine was read and has no container at all: "Nothing installed". */
  readonly empty: boolean;
}

/** The colour of the status of a machine, beside its word (MAT-005). */
export const MACHINE_TONES: Readonly<Record<Machine['state'], Tone>> = { UP: 'up', DOWN: 'down', DEGRADED: 'warning', MAINTENANCE: 'warning', UNKNOWN: 'unknown' };

/** HSE-002: the rows of each machine, the machines by name, narrowed by the field, the machine and the choice. */
export function placeGroups(places: readonly Place[], narrowing: Narrowing): readonly PlaceGroup[] {
  const words = narrowing.search.trim().toLowerCase();
  return [...places]
    .filter((place) => narrowing.machine === '' || place.id === narrowing.machine)
    .sort((a, b) => a.name.localeCompare(b.name))
    .map((place) => {
      const rows = applicationRows(place, narrowing.view);
      return {
        id: place.id,
        name: place.name,
        state: statusLabel(place.state),
        tone: MACHINE_TONES[place.state],
        status: place.status,
        problem: place.problem,
        summary: place.status === 'ready' ? running(place.containers) : '',
        rows: sorted(rows.filter((row) => shown(row, narrowing.show) && matches(row, words)), narrowing.sort ?? 'name'),
        empty: place.status === 'ready' && place.containers.length === 0,
      };
    })
    .filter((group) => group.rows.length > 0 || (words === '' && narrowing.show === 'all')
      || (group.status === 'failed' && narrowing.show !== 'not-managed'));
}

/** The rows keep their order by name; State puts the rows that need the operator first. */
function sorted(rows: readonly ApplicationRow[], sort: ApplicationSort): readonly ApplicationRow[] {
  return sort === 'state' ? rows.toSorted((a, b) => Number(b.needsYou) - Number(a.needsYou)) : rows;
}

/** A failed inventory is one actionable row. An empty machine has no application to count. */
export function inventoryCounts(groups: readonly PlaceGroup[], mobile: readonly { rows: number; attention: boolean }[]) {
  const rows = groups.filter((group) => group.status === 'ready').flatMap((group) => group.rows);
  const failed = groups.filter((group) => group.status === 'failed').length;
  const size = (host: typeof mobile[number]) => host.attention ? Math.max(1, host.rows) : host.rows;
  return {
    all: rows.length + failed + mobile.reduce((sum, host) => sum + size(host), 0),
    needs: rows.filter((row) => row.needsYou).length + failed + mobile.reduce((sum, host) => sum + (host.attention ? size(host) : 0), 0),
    unmanaged: rows.filter((row) => row.managedApplicationId === null).length,
  };
}

function applicationRows(place: Place, view: View): readonly ApplicationRow[] {
  if (view === 'containers') return individualRows(place);
  const rows = memberships(place.containers).flatMap((group) => groupedRow(place, group) ?? []);
  return rows.sort((a, b) => Number(b.grouped) - Number(a.grouped) || a.name.localeCompare(b.name) || a.key.localeCompare(b.key));
}

function groupedRow(place: Place, group: Membership): ApplicationRow | undefined {
  const { members, selectionId, key } = group;
  const first = members[0];
  if (first === undefined) return undefined;
  const containers = projectGroups(members, place.updates).flatMap((project) => project.rows)
    .sort((a, b) => a.name.localeCompare(b.name) || a.id.localeCompare(b.id));
  const runningCount = runningMembers(members);
  if (group.kind === 'container' && containers[0] !== undefined) {
    return individualRow(place, containers[0], first, NO_PROJECT);
  }
  const projects = members.flatMap((member) => member.composeProject === null ? [] : [member.composeProject]).sort();
  const name = projects[0] ?? containers[0]?.name ?? first.name;
  const scope = place.containers.filter((container) => container.composeProject === first.composeProject);
  const sameProject = first.composeProject !== null && members.length === scope.length
    && members.every((member) => member.composeProject === first.composeProject);
  const [state, tone] = PROJECT_STATES[sameProject && first.composeProjectState !== null
    ? first.composeProjectState : observedState(members, runningCount)];
  return {
    key: `${place.id}/${key}`, selectionId, runningCount, name, grouped: true, projectControls: sameProject,
    mark: brandMark([name], members.map((member) => member.image)),
    what: projects.length === 0 ? 'Application' : 'Compose project',
    state, tone, running: runningCount === members.length, needsYou: tone !== 'up',
    managedApplicationId: first.managedApplicationId,
    newer: place.updates.length === 0 ? null : containers.filter((row) => row.update?.newer === true).length,
    containers,
    ...projectContext(sameProject ? members : []),
  };
}

function individualRows(place: Place): readonly ApplicationRow[] {
  const containers = new Map(place.containers.map((container) => [container.id, container]));
  return projectGroups(place.containers, place.updates).flatMap((group) => group.rows.map((row) =>
    individualRow(place, row, containers.get(row.id), group.project)));
}

function individualRow(place: Place, row: ContainerRow, container: Container | undefined, project: string): ApplicationRow {
  const running = container?.state === 'RUNNING';
  return {
    key: `${place.id}/container/${row.id}`,
    selectionId: `container:${row.id}`,
    runningCount: Number(running),
    grouped: false, projectControls: false,
    name: row.name,
    mark: brandMark([row.name], [row.image]),
    what: project === NO_PROJECT ? row.image : `${row.image} · Container of ${project}`,
    state: row.state, tone: row.tone, running, needsYou: row.tone !== 'up',
    managedApplicationId: container?.managedApplicationId ?? null,
    newer: place.updates.length === 0 ? null : Number(row.update?.newer === true),
    containers: [row],
    folder: null,
    files: [],
    adopted: null,
    adoptedFolder: null,
    adoptedFiles: [],
  };
}

/** HOST-030 and HOST-031: location and adoption metadata describe the complete Compose project. */
function projectContext(members: readonly Container[]): Pick<ApplicationRow, 'folder' | 'files' | 'adopted' | 'adoptedFolder' | 'adoptedFiles'> {
  const reported = members[0]?.composeAdopted ?? null;
  return {
    folder: members.find((container) => container.composeWorkingDir != null)?.composeWorkingDir ?? null,
    files: members.find((container) => container.composeFiles.length > 0)?.composeFiles ?? [],
    adopted: members.every((container) => container.composeAdopted === reported) ? reported : null,
    adoptedFolder: members.find((container) => container.composeAdoptedWorkingDir != null)?.composeAdoptedWorkingDir ?? null,
    adoptedFiles: members.find((container) => container.composeAdoptedFiles.length > 0)?.composeAdoptedFiles ?? [],
  };
}

function shown(row: ApplicationRow, show: Show): boolean {
  if (show === 'needs-you') return row.needsYou;
  if (show === 'not-managed') return row.managedApplicationId === null;
  return true;
}

function matches(row: ApplicationRow, words: string): boolean {
  if (words === '') return true;
  return row.name.toLowerCase().includes(words) || row.containers.some((container) => container.name.toLowerCase().includes(words));
}

function running(containers: readonly Container[]): string {
  return `${String(containers.filter((container) => container.state === 'RUNNING').length)} of ${String(containers.length)} running`;
}

/** HOST-021: a row says Up to date only when the hub said so of each of its containers; HOST-056: an ignored update is no newer image. */
export function update(row: ApplicationRow): string {
  if (row.newer === null) return '';
  if (row.newer > 0) return 'Newer image';
  if (row.containers.length === 1) return row.containers[0]?.update?.words ?? 'Not known';
  const states = row.containers.map((container) => container.update?.state);
  if (states.every((state) => state === 'UP_TO_DATE')) return 'Up to date';
  return states.every((state) => state === 'UP_TO_DATE' || state === 'SKIPPED') ? 'Update ignored' : 'Not known';
}
