import type { ApplyStatus } from '$lib/hosting/compose/api';
import type { PhoneFailedJobsQuery } from '$lib/hub/generated/graphql';
import { updateStatus } from '$lib/os-updates/status';
import type { RunningJob } from '$lib/work/running/api';
import { MOST, type Job, type Jobs, type JobState, type Part } from '../home';
import { partOf, secondsOf, valueOf, type Read } from '../part';

export type FailedJobs = PhoneFailedJobsQuery['jobs'];

/** The reads that together hold the work of one machine that the hub knows. */
export interface JobReads {
  readonly running: Read<readonly RunningJob[]>;
  readonly failed: Read<FailedJobs>;
  readonly applies: Read<readonly ApplyStatus[]>;
  readonly osUpdate: Read<unknown>;
}

/** The hub has no way to dismiss a failure, so an old one leaves this list; its page keeps it. */
export const FAILED_SECONDS = 7 * 24 * 60 * 60;

/** `runningWorkApi` asks for this many of each state, so a full state can hide more work. */
const EACH_STATE = 20;

const STEPS: Readonly<Partial<Record<string, readonly [JobState, string | null]>>> = {
  queued: ['queued', null],
  claimed: ['running', 'preparing'],
  preparing: ['running', 'preparing'],
  running: ['running', 'running'],
  finishing: ['running', 'finishing'],
  failed: ['failed', null],
};

const ENDED: readonly string[] = ['done', 'stopped'];

export function jobsPart(reads: JobReads, deviceId: string, now: number): Part<Jobs> {
  const lists = [
    partOf(reads.running, (jobs) => ({ jobs: jobs.filter((job) => job.deviceId === deviceId).flatMap(running), whole: !full(jobs) })),
    partOf(reads.failed, (page) => ({ jobs: failures(page, deviceId, now), whole: !page.pageInfo.hasNextPage })),
    partOf(reads.applies, (applies) => ({ jobs: applies.filter((apply) => apply.deviceId === deviceId).flatMap(applying), whole: true })),
    partOf(reads.osUpdate, (status) => ({ jobs: updating(status), whole: true })),
  ] as const;
  const read = lists.flatMap((list) => (list.state === 'known' ? [list] : []));
  if (read.length === 0) return partOf<unknown, Jobs>(reads.running, () => null);
  const ended = new Set(valueOf(partOf(reads.applies, (applies) => applies.filter((apply) => ENDED.includes(apply.state)).map((apply) => apply.id))) ?? []);
  const jobs = merged(read.flatMap((list) => list.value.jobs)).filter((job) => !ended.has(job.id));
  const complete = read.length === lists.length && read.every((list) => list.value.whole);
  return { state: 'known', at: Math.min(...read.map((list) => list.at)), value: listed(jobs, complete) };
}

/** Failures first in the limit, so running work never hides one; each list oldest first. */
function listed(jobs: readonly Job[], complete: boolean): Jobs {
  const ordered = jobs.toSorted((a, b) => (a.since ?? 0) - (b.since ?? 0) || a.id.localeCompare(b.id));
  const active = ordered.filter((job) => job.state === 'queued' || job.state === 'running');
  const attention = ordered.filter((job) => !active.includes(job));
  const shown = attention.slice(0, MOST.jobs);
  const rest = active.slice(0, MOST.jobs - shown.length);
  return { active: rest, attention: shown, more: jobs.length - shown.length - rest.length, scope: 'hub', complete };
}

/** One row for one job: an end wins over a phase, because a job does not come back from its end. */
function merged(jobs: readonly Job[]): readonly Job[] {
  const rows = new Map<string, Job>();
  for (const job of jobs) {
    const other = rows.get(job.id);
    const [main, rest] = other === undefined || job.state === 'failed' ? [job, other] : [other, job];
    rows.set(job.id, { ...main, subject: main.subject ?? rest?.subject ?? null, since: main.since ?? rest?.since ?? null });
  }
  return [...rows.values()];
}

function running(job: RunningJob): readonly Job[] {
  return row({ id: job.id, kind: job.type, subject: job.repository ?? null, state: job.state, since: job.claimedAt ?? job.createdAt });
}

function applying(apply: ApplyStatus): readonly Job[] {
  return row({ id: apply.id, kind: 'application_apply', subject: apply.applicationId, state: apply.state, since: null });
}

function failures(page: FailedJobs, deviceId: string, now: number): readonly Job[] {
  return page.nodes.filter((job) => job.deviceId === deviceId)
    .flatMap((job) => row({ id: job.id, kind: job.type, subject: null, state: 'failed', since: job.endedAt ?? job.changedAt }))
    .filter((job) => job.since === null || now - job.since <= FAILED_SECONDS);
}

interface HubJob {
  readonly id: string;
  readonly kind: string;
  readonly subject: string | null;
  readonly state: string;
  readonly since: string | null;
}

function row(job: HubJob): readonly Job[] {
  const step = STEPS[job.state.toLowerCase()];
  if (step === undefined) return [];
  const [state, name] = step;
  return [{ id: job.id, kind: job.kind, subject: job.subject, state, step: name, percent: null, since: secondsOf(job.since) }];
}

/** The system update runs on the machine, also when a person started it there. */
function updating(value: unknown): readonly Job[] {
  const status = updateStatus(value);
  return status.running ? [{ id: 'os-update', kind: 'os_update', subject: null, state: 'running', step: null, percent: status.progress, since: null }] : [];
}

function full(jobs: readonly RunningJob[]): boolean {
  const counts = new Map<string, number>();
  for (const job of jobs) counts.set(job.state, (counts.get(job.state) ?? 0) + 1);
  return [...counts.values()].some((count) => count >= EACH_STATE);
}
