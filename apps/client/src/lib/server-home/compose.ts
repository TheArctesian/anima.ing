import type { Container } from '$lib/containers/api';
import { shownStatus } from '$lib/devices/status/precedence';
import type { CardDevice } from '$lib/devices/api';
import type { MachineWork } from '$lib/devices/work/api';
import type { DaemonStatusView, DeviceMetricsView } from '$lib/metrics/api';
import { health } from './health';
import { HOME_SCHEMA, type Home, type Part, type Parts } from './home';
import { needsYou, type Presence } from './needs-you';
import { aged, keepLast, partOf, sampled, secondsOf, valueOf, type Read } from './part';
import { agents, type ThreadList } from './sections/agents';
import { apps } from './sections/apps';
import { drives } from './sections/drives';
import { jobsPart, type JobReads } from './sections/jobs';
import { readingsPart } from './sections/readings';
import { updates } from './sections/updates';

export type ServerDevice = Pick<CardDevice, 'id' | 'name' | 'status' | 'expectedOfflineUntil'>;

/** What the hub answered about one server. Each member is a call that the client has today. */
export interface HubReads extends JobReads {
  readonly device: ServerDevice;
  readonly metrics: Read<DeviceMetricsView | null>;
  readonly daemon: Read<DaemonStatusView | null>;
  readonly containers: Read<readonly Container[]>;
  readonly threads: Read<ThreadList>;
  readonly work: Read<MachineWork | null>;
}

/** The home of one server from the hub. `last` is the home shown before: its values stay, marked as old, where a read failed. */
export function composeHome(reads: HubReads, now: Date, last: Home | null = null): Home {
  const seconds = Math.floor(now.getTime() / 1000);
  const presence = presenceOf(reads, now);
  const parts = kept(partsNow(reads, seconds, presence), last);
  const until = secondsOf(valueOf(partOf(reads.work, (work) => work))?.heldOffUntil);
  const facts = { presence, workHeld: reads.work?.result.ok === true ? until !== null && until > seconds : null };
  const needs = needsYou(parts, facts, seconds);
  return { schema: HOME_SCHEMA, sampledAt: seconds, host: reads.device.name, health: health(parts, needs, seconds), needsYou: needs, ...parts };
}

function partsNow(reads: HubReads, now: number, presence: Presence): Parts {
  const readings = readingsPart(reads.metrics, now);
  const seen = sampled(readings) ? readings.at : null;
  const live = <T>(part: Part<T>): Part<T> => (presence === 'here' ? part : aged(part, seen));
  return {
    readings: live(readings),
    apps: live(partOf(reads.containers, apps)),
    drives: live(partOf(reads.metrics, (view) => (view === null ? null : drives(view.drives)))),
    agents: live(partOf(reads.threads, (list) => agents(list, reads.device.id))),
    jobs: jobsPart(reads, reads.device.id, now),
    updates: live(partOf(reads.osUpdate, updates)),
    work: { state: 'unsupported' },
    backups: { state: 'unsupported' },
  };
}

/** The hub serves the last report of a machine that went quiet, so without this answer no part of it counts as now. */
function presenceOf(reads: HubReads, now: Date): Presence {
  const shown = shownStatus(reads.device, now.getTime());
  if (shown === 'EXPECTED_OFFLINE') return 'restarting';
  if (shown === 'DOWN') return 'down';
  const daemon = valueOf(partOf(reads.daemon, (status) => status));
  if (daemon === null || daemon.metricsSource === 'NONE') return 'unknown';
  return daemon.metricsStale ? 'quiet' : 'here';
}

function kept(next: Parts, last: Home | null): Parts {
  if (last === null) return next;
  return {
    ...next,
    readings: keepLast(last.readings, next.readings),
    apps: keepLast(last.apps, next.apps),
    drives: keepLast(last.drives, next.drives),
    agents: keepLast(last.agents, next.agents),
    jobs: keepLast(last.jobs, next.jobs),
    updates: keepLast(last.updates, next.updates),
  };
}
