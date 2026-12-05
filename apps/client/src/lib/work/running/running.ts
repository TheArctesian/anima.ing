import type { Pathname } from '$app/types';
import type { IconName } from '$lib/icons/icons';
import type { RunningJob } from './api';

/** The most rows the bar shows; a line under them counts the rest. */
export const MOST_ROWS = 5;

/** One row of Running now (PRO-026): what the bar draws for one work item. */
export interface RunningWorkRow {
  readonly id: string;
  readonly href: Pathname;
  readonly icon: IconName;
  readonly label: string;
  readonly detail: string;
  /** A machine holds the work; a waiting item has no live mark. */
  readonly live: boolean;
  /** The hub's placement line, untrusted text shown as text only (MCP-008). */
  readonly placement: string | undefined;
}

export interface RunningWork {
  readonly rows: readonly RunningWorkRow[];
  /** How many items wait or run beyond the rows. */
  readonly more: number;
}

const MINUTE_MS = 60_000;

/** The rows of Running now: held work first, then waiting work, each oldest first. */
export function runningWork(jobs: readonly RunningJob[], now: Date): RunningWork {
  const ordered = [...jobs].sort((a, b) => Number(a.state === 'QUEUED') - Number(b.state === 'QUEUED') || since(a).localeCompare(since(b)));
  return { rows: ordered.slice(0, MOST_ROWS).map((job) => row(job, now)), more: Math.max(0, ordered.length - MOST_ROWS) };
}

function row(job: RunningJob, now: Date): RunningWorkRow {
  const time = duration(now.getTime() - Date.parse(since(job)));
  return {
    id: job.id,
    href: page(job),
    icon: icon(job),
    label: name(job),
    detail: time === '' ? stateWord(job) : `${stateWord(job)} · ${time}`,
    live: job.state !== 'QUEUED',
    placement: job.placement ?? undefined,
  };
}

/** When the item entered its present phase: claimed by a machine, else put in the queue. */
function since(job: RunningJob): string {
  return job.state === 'QUEUED' ? job.createdAt : (job.claimedAt ?? job.createdAt);
}

/** The repository's own name, else the kind of work in words (`model_pull` is "Model pull"). */
function name(job: RunningJob): string {
  const repository = job.repository?.split('/').filter(Boolean).at(-1);
  if (repository !== undefined) return repository;
  const words = job.type.replaceAll('_', ' ').trim();
  return words === '' ? 'Work' : words.charAt(0).toUpperCase() + words.slice(1);
}

function stateWord(job: RunningJob): string {
  switch (job.state) {
    case 'QUEUED':
      return 'Waiting';
    case 'CLAIMED':
    case 'PREPARING':
      return 'Starting';
    case 'FINISHING':
      return 'Finishing';
    default:
      return job.type === 'build' ? 'Building' : 'Running';
  }
}

function icon(job: RunningJob): IconName {
  if (job.state === 'QUEUED') return 'carbon:time';
  if (job.type === 'build') return 'carbon:tool-kit';
  if (job.kind === 'model') return 'carbon:chip';
  if (job.type.startsWith('application_') || job.type === 'container_action') return 'carbon:data-base';
  return 'carbon:activity';
}

/** The machine that holds the work; waiting work of a project opens Projects, other waiting work opens Devices. */
function page(job: RunningJob): Pathname {
  if (job.deviceId !== null && job.deviceId !== undefined) return `/devices/${encodeURIComponent(job.deviceId)}`;
  return job.projectId === null || job.projectId === undefined ? '/devices' : '/projects';
}

/** Whole minutes, then hours and minutes; under a minute is no time. */
function duration(milliseconds: number): string {
  const minutes = Math.floor(Math.max(0, milliseconds) / MINUTE_MS);
  if (minutes < 1) return '';
  if (minutes < 60) return `${String(minutes)} min`;
  const rest = minutes % 60;
  return rest === 0 ? `${String(Math.floor(minutes / 60))} h` : `${String(Math.floor(minutes / 60))} h ${String(rest)} min`;
}
