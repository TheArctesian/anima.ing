import { describe, expect, it } from 'vitest';
import { composeHome } from './compose';
import { health, RECENT_COPY_SECONDS } from './health';
import type { Backups, Home, Job, Part } from './home';
import { needsYou } from './needs-you';
import { valueOf } from './part';
import { NOW, reads, SECONDS } from './reads.fixture';

const GOOD: Backups = { state: 'ok', copiedAt: SECONDS - 3600, nextAt: SECONDS + 3600, notCovered: 0 };
const facts = { presence: 'here', workHeld: false } as const;

const known = (change: Partial<Backups> = {}): Part<Backups> => ({ state: 'known', at: SECONDS, value: { ...GOOD, ...change } });

function judged(backups: Part<Backups>, attention: readonly Job[] = []) {
  const home: Home = composeHome(reads(), NOW);
  const jobs = { state: 'known', at: SECONDS, value: { active: [], attention, more: 0, scope: 'machine', complete: true } } as const;
  const parts = { ...home, jobs, backups };
  const needs = needsYou(parts, facts, SECONDS);
  return { needs: valueOf(needs), health: valueOf(health(parts, needs, SECONDS)) };
}

const covered = (backups: Part<Backups>): boolean => judged(backups).health?.notChecked.includes('backups') === false;

describe('the backups of a server', () => {
  it('are covered by a recent good copy', () => {
    expect(covered(known())).toBe(true);
    expect(covered(known({ state: 'running' }))).toBe(true);
    expect(covered(known({ copiedAt: SECONDS - RECENT_COPY_SECONDS }))).toBe(true);
  });

  it.each([0, 2, null])('are covered with %s things that are not backed up yet, which need nobody', (notCovered) => {
    const found = judged(known({ notCovered }));
    expect(found.health).toMatchObject({ level: 'ok', notChecked: ['drive-health', 'data-volumes'] });
    expect(found.needs?.items).toEqual([]);
  });

  it.each<[string, Part<Backups>]>([
    ['old', known({ copiedAt: SECONDS - RECENT_COPY_SECONDS - 1 })],
    ['from the future', known({ copiedAt: SECONDS + 1 })],
    ['absent', known({ copiedAt: null })],
    ['one whose test restore failed', known({ state: 'test_failed' })],
    ['not tested', known({ state: 'not_tested' })],
    ['waiting for its drive', known({ state: 'target_away' })],
    ['not set up', known({ state: 'not_set_up' })],
    ['an old answer', { state: 'stale', at: SECONDS, value: GOOD }],
    ['not read', { state: 'unavailable', reason: 'failed' }],
    ['not on this version', { state: 'unsupported' }],
  ])('are not covered when the copy is %s', (_, backups) => {
    expect(covered(backups)).toBe(false);
  });

  it.each([['late', 'backup-late'], ['failed', 'backup-failed'], ['incomplete', 'backup-incomplete'], ['needs_person', 'backup-needs-person'], ['test_failed', 'backup-test-failed']] as const)(
    'need the person once when they are %s, also with the failed job of the same copy', (state, id) => {
      const job: Job = { id: '1', kind: 'backup', subject: null, state: 'failed', step: null, percent: null, since: null };
      const found = judged(known({ state }), [job]);
      expect(found.needs?.items).toEqual([{ id, severity: 'warning', page: 'backups', count: 1 }]);
      expect(found.health?.level).toBe('attention');
      expect(judged(known({ state }), [{ ...job, kind: 'drive_check' }]).needs?.items.map((need) => need.id)).toEqual([id, 'job-attention']);
    },
  );

  it.each([['backup', []], ['backup-test', []], ['backup-cleanup', []], ['backup-restore', ['job-attention']]])('beside their need, a failed %s job adds %j', (kind, added) => {
    const job: Job = { id: '1', kind, subject: null, state: 'failed', step: null, percent: null, since: null };
    expect(judged(known({ state: 'late' }), [job]).needs?.items.map((need) => need.id)).toEqual(['backup-late', ...added]);
  });

  it('do not hide a failed backup job while they are otherwise good', () => {
    const job: Job = { id: '1', kind: 'backup', subject: null, state: 'failed', step: null, percent: null, since: null };
    expect(judged(known(), [job]).needs?.items.map((need) => need.id)).toEqual(['job-attention']);
  });

  it('leave the list open when they were not read, not when the version has none', () => {
    expect(judged({ state: 'unavailable', reason: 'failed' }).needs?.complete).toBe(false);
    expect(judged({ state: 'unsupported' }).needs?.complete).toBe(true);
  });
});
