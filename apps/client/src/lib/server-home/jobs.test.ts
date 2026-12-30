import { describe, expect, it } from 'vitest';
import type { ApplyStatus } from '$lib/hosting/compose/api';
import type { Jobs } from './home';
import { valueOf } from './part';
import { answered, DEVICE, NOW, reads, refused, runningJob, SECONDS } from './reads.fixture';
import { jobsPart, type FailedJobs, type JobReads } from './sections/jobs';

const jobs = (change: Partial<JobReads>): Jobs | null => valueOf(jobsPart(reads(change), DEVICE, SECONDS));
const apply = (id: string, state: string): ApplyStatus => ({ id, applicationId: 'app-1', deviceId: DEVICE, state, reason: null, health: null });
const failure = (id: string, changedAt: string, deviceId = DEVICE): FailedJobs['nodes'][number] => ({ id, deviceId, type: 'build', attempt: 1, endedAt: null, changedAt });
const failed = (nodes: FailedJobs['nodes'], hasNextPage = false) => answered({ nodes, pageInfo: { hasNextPage, endCursor: null } });

describe('the job list of a server', () => {
  it('has one row for work that two reads give, and only the work of this machine', () => {
    const made = jobs({ running: answered([runningJob('1'), runningJob('2', { deviceId: 'other' }), runningJob('3', { deviceId: null, state: 'QUEUED' })]), applies: answered([apply('1', 'running')]) });
    expect(made?.active).toEqual([{ id: '1', kind: 'application_apply', subject: 'app-1', state: 'running', step: 'running', percent: null, since: Date.parse('2026-12-29T15:51:00Z') / 1000 }]);
    expect(made).toMatchObject({ attention: [], more: 0, scope: 'hub', complete: true });
  });

  it('drops work that ended well, also while an older read says that it runs', () => {
    expect(jobs({ running: answered([runningJob('1')]), applies: answered([apply('1', 'done')]) })?.active).toEqual([]);
  });

  it('keeps a failure over a phase, for seven days', () => {
    const made = jobs({
      running: answered([runningJob('1')]),
      failed: failed([failure('1', '2026-12-29T15:59:00Z'), failure('old', '2026-12-22T15:59:59Z'), failure('else', '2026-12-29T15:00:00Z', 'other')]),
    });
    expect(made?.active).toEqual([]);
    expect(made?.attention.map((job) => job.id)).toEqual(['1']);
  });

  it('shows the update of the system with its progress, and no percentage for work without a size', () => {
    const osUpdate = answered({ phase: 'idle', remote: { jobs: { download: 'active' } }, operation: { bytes: 25, totalBytes: 100 } });
    expect(jobs({ osUpdate, running: answered([runningJob('1')]) })?.active.map((job) => [job.kind, job.percent])).toEqual([['os_update', 25], ['application_apply', null]]);
  });

  it('is not complete when a read failed, a page is missing or a state is full', () => {
    const many = Array.from({ length: 20 }, (_, index) => runningJob(String(index), { deviceId: 'other' }));
    for (const change of [{ failed: refused('INTERNAL') }, { failed: failed([], true) }, { running: answered(many) }]) {
      expect(jobs(change)?.complete).toBe(false);
    }
    expect(jobs({ running: answered(many.slice(1)) })?.complete).toBe(true);
  });

  it('has no value when no read answered', () => {
    const away = refused('unreachable');
    expect(jobsPart({ running: away, failed: away, applies: away, osUpdate: away }, DEVICE, SECONDS)).toEqual({ state: 'unavailable', reason: 'hub-unreachable' });
  });

  it('has at most 32 rows, and a failure is never the one that is cut', () => {
    const many = Array.from({ length: 40 }, (_, index) => runningJob(`r${String(index)}`));
    const made = jobs({ running: answered(many), failed: failed([failure('bad', NOW.toISOString())]) });
    expect([made?.active.length, made?.attention.length, made?.more]).toEqual([31, 1, 9]);
  });
});
