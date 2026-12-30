import type { Container } from '$lib/containers/api';
import type { HubError, HubResult } from '$lib/hub/hub';
import type { DeviceMetricsView, MetricSeries, StorageDrive } from '$lib/metrics/api';
import type { RunningJob } from '$lib/work/running/api';
import type { HubReads } from './compose';
import type { Read } from './part';

export const NOW = new Date('2026-12-29T16:00:00Z');
export const SECONDS = NOW.getTime() / 1000;
export const DEVICE = 'device-1';

export function answered<T>(value: T, at = SECONDS): Read<T> {
  return { at, result: { ok: true, value } };
}

export function refused(code: Exclude<HubError['code'], 'VALIDATION'>): Read<never> {
  const result: HubResult<never> = { ok: false, error: { code, message: '' } };
  return { at: SECONDS, result };
}

export function container(name: string, change: Partial<Container> = {}): Container {
  return {
    id: name, actionsAvailable: false, managedApplicationId: null, name, image: 'example/app:1', state: 'RUNNING', status: 'Up 3 hours', health: 'NONE',
    ports: [], createdAt: '2026-12-01T08:00:00Z', composeProject: null, composeService: null, composeWorkingDir: null, composeFiles: [],
    composeProjectState: null, composeAdopted: null, composeAdoptedWorkingDir: null, composeAdoptedFiles: [], ...change,
  };
}

export function drive(change: Partial<StorageDrive> = {}): StorageDrive {
  return {
    name: 'nvme0n1', kind: 'NVME', sizeBytes: 1000, mounted: true, mounts: [{ path: '/persist', usedBytes: 400, sizeBytes: 1000, percent: 40 }],
    readBps: null, writeBps: null, busyPercent: null, ...change,
  };
}

function series(kind: MetricSeries['kind'], value: number, at: string): MetricSeries {
  return { kind, label: '', gpuIndex: null, points: [{ at, value, min: null, max: null }] };
}

export function metrics(change: Partial<DeviceMetricsView> = {}, at = '2026-12-29T15:59:50Z'): DeviceMetricsView {
  return {
    metricsSource: 'DAEMON', gpus: [], batteries: [], drives: [drive()],
    series: [series('MEMORY_BYTES', 8000, at), series('UPTIME_SECONDS', 90_000, at)],
    readings: { at, cpuPercent: 12.5, memoryPercent: 41, diskPercent: 40, diskMount: '/persist', otherDrives: 0, vramPercent: null, vramGpu: null },
    ...change,
  };
}

export function runningJob(id: string, change: Partial<RunningJob> = {}): RunningJob {
  return {
    id, type: 'application_apply', kind: 'work', projectId: null, repository: null, state: 'RUNNING', deviceId: DEVICE,
    createdAt: '2026-12-29T15:50:00Z', claimedAt: '2026-12-29T15:51:00Z', placement: null, ...change,
  };
}

/** A server that is well, with each call answered. */
export function reads(change: Partial<HubReads> = {}): HubReads {
  return {
    device: { id: DEVICE, name: 'homebox', status: 'UP', expectedOfflineUntil: null },
    metrics: answered(metrics()),
    daemon: answered({ metricsSource: 'DAEMON', metricsStale: false, daemonVersion: null, lastAt: null }),
    containers: answered([container('jellyfin')]),
    threads: answered({ nodes: [], pageInfo: { hasNextPage: false } }),
    work: answered({ onAtMachine: true, onInHub: true, heldOffUntil: null, excluded: false }),
    osUpdate: answered({ phase: 'current', version: '20261217033000', installedVersion: '20261217033000' }),
    running: answered([]),
    failed: answered({ nodes: [], pageInfo: { hasNextPage: false, endCursor: null } }),
    applies: answered([]),
    ...change,
  };
}
