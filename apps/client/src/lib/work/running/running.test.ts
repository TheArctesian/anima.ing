import { expect, it } from 'vitest';
import type { RunningJob } from './api';
import { MOST_ROWS, runningWork } from './running';

const NOW = new Date('2026-12-05T12:00:00Z');

function job(overrides: Partial<RunningJob>): RunningJob {
  return {
    id: 'j1',
    type: 'build',
    kind: 'native',
    projectId: 'p1',
    repository: 'owner/anima-site',
    state: 'RUNNING',
    deviceId: 'd1',
    createdAt: '2026-12-05T11:50:00Z',
    claimedAt: '2026-12-05T11:58:00Z',
    placement: null,
    ...overrides,
  };
}

it('PRO-026: a running build names its repository, says Building with its time, and opens its machine', () => {
  const [row] = runningWork([job({})], NOW).rows;
  expect(row).toMatchObject({ label: 'anima-site', detail: 'Building · 2 min', icon: 'carbon:tool-kit', live: true, href: '/devices/d1' });
});

it('PRO-052: work that waits has no live mark, counts from the queue, and shows the placement line as its tooltip', () => {
  const placement = 'studio: has cargo 1.83 and 22 GB free; laptop refused: 2 GB free';
  const [row] = runningWork([job({ state: 'QUEUED', deviceId: null, claimedAt: null, placement })], NOW).rows;
  expect(row).toMatchObject({ detail: 'Waiting · 10 min', icon: 'carbon:time', live: false, href: '/projects', placement });
});

it('PRO-052: work with no repository is named by its type', () => {
  const rows = runningWork([job({ id: 'a', type: 'model_pull', kind: 'model', repository: null, state: 'PREPARING', claimedAt: '2026-12-05T11:59:30Z' })], NOW).rows;
  expect(rows[0]).toMatchObject({ label: 'Model pull', detail: 'Starting', icon: 'carbon:chip' });
});

it('PRO-026: held work comes before waiting work, each oldest first', () => {
  const rows = runningWork(
    [
      job({ id: 'wait', state: 'QUEUED', createdAt: '2026-12-05T11:00:00Z', claimedAt: null }),
      job({ id: 'late', claimedAt: '2026-12-05T11:59:00Z' }),
      job({ id: 'early', state: 'FINISHING', claimedAt: '2026-12-05T10:30:00Z' }),
    ],
    NOW,
  ).rows;
  expect(rows.map((row) => [row.id, row.detail])).toEqual([
    ['early', 'Finishing · 1 h 30 min'],
    ['late', 'Building · 1 min'],
    ['wait', 'Waiting · 1 h'],
  ]);
});

it('PRO-026: nothing that waits or runs gives no rows', () => {
  expect(runningWork([], NOW)).toEqual({ rows: [], more: 0 });
});

it('PRO-026: past the most rows, the rest is a count', () => {
  const many = Array.from({ length: MOST_ROWS + 3 }, (_, at) => job({ id: String(at) }));
  const shown = runningWork(many, NOW);
  expect(shown.rows).toHaveLength(MOST_ROWS);
  expect(shown.more).toBe(3);
});
