import { SvelteMap } from 'svelte/reactivity';
import { APPLY_PROGRESS, container, fakeCalls, type FakeCalls } from '$lib/containers/containers.fixture';
import type { Container, ContainerStorage, ContainerVolume, ImageUpdate } from '$lib/containers/api';
import type { HubResult } from '$lib/hub/hub';
import type { HostingCalls, Machine } from './api';
import type { WorkEntry } from './history/api';

// Test support: three machines in the hub's shape, and calls that answer with them and record what the list asked.

const reading = (cpuPercent: number, memoryPercent: number, diskPercent: number) => ({ at: '2026-12-04T09:59:30Z', cpuPercent, memoryPercent, diskPercent, diskMount: '/', otherDrives: 0, vramPercent: null, vramGpu: null });

/** HSE-017: pop-os and nas have readings through the daemon; mini, down, has none. */
export const MACHINES: readonly Machine[] = [
  { id: 'm-pop', name: 'pop-os', os: 'LINUX', state: 'UP', metricsSource: 'DAEMON', metricsStale: false, readings: reading(12, 40, 91) },
  { id: 'm-nas', name: 'nas', state: 'UP', metricsSource: 'DAEMON', metricsStale: true, readings: reading(3, 22, 55) },
  { id: 'm-mini', name: 'mini', state: 'DOWN', metricsSource: 'DAEMON', metricsStale: true, readings: null },
];

export const CONTAINERS: Readonly<Record<string, readonly Container[]>> = {
  'm-pop': [
    container({ id: 'a'.repeat(64), name: 'immich-server', composeProject: 'immich', composeService: 'server', composeWorkingDir: '/srv/immich', composeFiles: ['/srv/immich/compose.yaml', '/srv/immich/compose.override.yaml'], composeProjectState: 'RUNNING' }),
    container({ id: 'b'.repeat(64), name: 'immich-redis', composeProject: 'immich', composeService: 'redis', composeProjectState: 'RUNNING' }),
    container({ id: 'c'.repeat(64), name: 'watchtower', image: 'containrrr/watchtower', composeProject: null, composeService: null, composeProjectState: null }),
  ],
  'm-nas': [container({ id: 'd'.repeat(64), name: 'samba', image: 'example/samba', state: 'EXITED', status: 'Exited (0) 1 hour ago', health: 'NONE', composeProject: null, composeService: null, composeProjectState: null })],
  'm-mini': [],
};

const volume = (name: string, size: string, containers: string[]): ContainerVolume => ({ name, driver: 'local', size, containerCount: containers.length, containers });

/** HSE-015: the volumes of each machine; one of pop-os and the one of nas are used by no container. */
export const VOLUMES: Readonly<Record<string, ContainerVolume[]>> = {
  'm-pop': [volume('immich_pgdata', '1.2GB', ['immich-server', 'immich-redis']), { ...volume('watchtower-cache', '12kB', ['watchtower']), driver: 'nfs' }, volume('old-photos', '38.4GB', [])],
  'm-nas': [volume('samba-shares', '0B', [])],
  'm-mini': [],
};

/** The machine of a device page (HSE-008). */
export const DEVICE: Machine = { id: 'device-1', name: 'nas', state: 'UP' };

/** H176: pop-os, Up with saved SSH setup, whose work switches are `work`. */
export const popWithWork = (work: Machine['work']): Machine => ({ id: 'm-pop', name: 'pop-os', os: 'LINUX', state: 'UP', setup: { enabled: true, credentialStored: true, acceptedHostKey: true }, work });

const actions = {
  queue: () => Promise.resolve(ok({ id: 'action-1', state: 'queued', reason: null })),
  status: () => Promise.resolve(ok({ id: 'action-1', state: 'done', reason: null })),
};

const apply: HostingCalls['apply'] = {
  targets: () => Promise.resolve(ok(MACHINES.map(({ id, name }) => ({ id, name })))),
  queue: (input) => Promise.resolve(ok({ id: 'apply-1', deviceId: input.deviceId, applicationId: 'app-1', state: 'queued', reason: null, health: null, ...APPLY_PROGRESS })),
  status: () => Promise.resolve(ok({ id: 'apply-1', deviceId: 'm-pop', applicationId: 'app-1', state: 'done', reason: null, health: 'healthy', ...APPLY_PROGRESS })),
  repositories: () => Promise.resolve(ok({ choices: [{ id: 'repo-1', fullName: 'acme/tracks' }], next: null })),
  queueFromRepository: (input) => Promise.resolve(ok({ id: 'apply-2', deviceId: input.deviceId, applicationId: 'app-2', state: 'queued', reason: null, health: null, ...APPLY_PROGRESS })),
  check: () => Promise.resolve(ok({ syntaxValid: true, problems: [], cut: false })),
  fromRun: () => Promise.resolve(ok({ composeFile: 'services:\n  web:\n    image: example/web:1\n', refusal: null, refusedAt: null, notes: [], notConverted: [] })),
  applies: () => Promise.resolve(ok([])),
  log: () => Promise.resolve(ok('application_apply step=fetch_files\napplication_apply step=stage\n')),
};

const removal: HostingCalls['removal'] = {
  submissions: new SvelteMap(),
  review: () => Promise.resolve(ok({
    containers: [{ id: 'a'.repeat(64), name: 'immich-server', observedImage: 'ghcr.io/anima-fixture/immich:1' }],
    routeReferences: [{ id: 'route-1', name: 'photos.example.test' }],
    routeRead: 'observed',
  })),
  queue: (input) => Promise.resolve(ok({ id: 'removal-1', applicationId: input.applicationId, deviceId: 'm-pop', state: 'queued', reason: null, volumes: input.volumes ?? false, images: input.images ?? false, removed: null })),
  status: () => Promise.resolve(ok({ id: 'removal-1', applicationId: 'app-1', deviceId: 'm-pop', state: 'done', reason: null, volumes: false, images: false, removed: { containers: { count: 2 }, networks: { count: 1 }, volumes: null, images: null } })),
};

/** Task H20 (HOST-036): an update that failed on a full disk after an install that ended well. The names are examples. */
export const WORK: readonly WorkEntry[] = [
  { id: 'job-2', kind: 'UPDATE', state: 'FAILED', reason: 'limit_disk', queuedAt: '2026-12-04T10:00:00Z', endedAt: '2026-12-04T10:03:00Z', actorName: 'Sam' },
  { id: 'job-1', kind: 'INSTALL', state: 'DONE', reason: null, queuedAt: '2026-12-01T09:00:00Z', endedAt: '2026-12-01T09:05:00Z', actorName: 'Sam' },
];

const history: HostingCalls['history'] = { work: () => Promise.resolve(ok(WORK)) };

const adopted: HostingCalls['adopted'] = {
  queue: (input) => Promise.resolve(ok({ id: 'adopted-1', deviceId: input.deviceId, project: input.project, action: input.action, pull: input.pull ?? false, state: 'queued', reason: null, health: null })),
  status: () => Promise.resolve(ok({ id: 'adopted-1', deviceId: 'm-pop', project: 'immich', action: 'RESTART', pull: false, state: 'done', reason: null, health: 'healthy' })),
};

/** The calls of the device tab over the fake calls of one device: its containers, newer images, log and details. */
export function deviceHosting(calls: FakeCalls): HostingCalls {
  return { actions, apply, removal, history, adopted, machines: () => Promise.resolve(ok([])), containers: () => calls.list(), updates: () => calls.updates(), machine: () => calls, storage: () => calls.storage() };
}

export interface FakeHosting extends HostingCalls {
  readonly containersAsked: string[];
  readonly updatesAsked: string[];
  readonly storageAsked: string[];
  /** A machine whose containers and storage answer with this error. */
  failing: Record<string, string>;
  /** The log and the details of each machine, and the machines they were asked of. */
  readonly logs: FakeCalls;
  readonly logMachines: string[];
}

const ok = <T>(value: T): HubResult<T> => ({ ok: true, value });

export function fakeHosting(updates: readonly ImageUpdate[] = []): FakeHosting {
  const fake: FakeHosting = {
    actions,
    apply,
    removal: { ...removal, submissions: new SvelteMap() },
    history,
    adopted,
    containersAsked: [],
    updatesAsked: [],
    storageAsked: [],
    failing: {},
    logs: fakeCalls(),
    logMachines: [],
    machines: () => Promise.resolve(ok(MACHINES)),
    containers: (id) => {
      fake.containersAsked.push(id);
      const problem = fake.failing[id];
      const result: HubResult<readonly Container[]> = problem === undefined ? ok(CONTAINERS[id] ?? []) : { ok: false, error: { code: 'CONFLICT', message: problem } };
      return Promise.resolve(result);
    },
    machine: (id) => {
      fake.logMachines.push(id);
      return fake.logs;
    },
    updates: (id) => {
      fake.updatesAsked.push(id);
      return Promise.resolve(ok(updates));
    },
    storage: (id) => {
      fake.storageAsked.push(id);
      const problem = fake.failing[id];
      const result: HubResult<ContainerStorage> = problem === undefined ? ok({ images: [], volumes: VOLUMES[id] ?? [], usage: id === 'm-pop' ? [{ type: 'Local Volumes', totalCount: 3, activeCount: 2, size: '39.6GB', reclaimable: '38.4GB (96%)' }] : [] }) : { ok: false, error: { code: 'CONFLICT', message: problem } };
      return Promise.resolve(result);
    },
  };
  return fake;
}
