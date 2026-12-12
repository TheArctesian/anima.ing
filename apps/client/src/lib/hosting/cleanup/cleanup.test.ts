import { describe, expect, it } from 'vitest';
import type { PruneStatus } from './api';
import { CHOICES, type Choice, ended, freeable, pruneMessage, removedLines } from './cleanup';

const base: PruneStatus = { id: 'p1', deviceId: 'd1', state: 'queued', reason: null, what: ['CONTAINERS'], removed: null };

function choice(member: Choice['member']): Choice {
  const found = CHOICES.find((entry) => entry.member === member);
  if (found === undefined) throw new Error(member);
  return found;
}

describe('clean-up text', () => {
  it('offers no volume', () => {
    expect(CHOICES.map((choice) => choice.member)).toEqual(['CONTAINERS', 'NETWORKS', 'IMAGES']);
  });

  it('reads what Docker says it can free', () => {
    const storage = { usage: [{ type: 'Images', totalCount: 3, activeCount: 1, size: '2GB', reclaimable: '1.2GB' }, { type: 'Containers', totalCount: 3, activeCount: 3, size: '1MB', reclaimable: 'N/A' }] } as never;
    expect(freeable(storage, choice('IMAGES'))).toBe('1.2GB');
    expect(freeable(storage, choice('NETWORKS'))).toBeNull();
    expect(freeable(storage, choice('CONTAINERS'))).toBeNull();
    expect(freeable(null, choice('IMAGES'))).toBeNull();
  });

  it('says why a clean-up failed', () => {
    expect(pruneMessage({ ...base, state: 'failed', reason: 'busy' })).toContain('busy');
    expect(pruneMessage({ ...base, state: 'failed', reason: 'docker_unreachable' })).toBe('The clean-up failed (docker unreachable).');
    expect(ended({ ...base, state: 'done' })).toBe(true);
    expect(ended(base)).toBe(false);
  });

  it('lists only the kinds that were counted', () => {
    const removed = { containers: { count: 2 }, networks: null, images: { count: 0 } };
    expect(removedLines({ ...base, state: 'done', removed } as never)).toEqual(['2 containers removed', '0 images removed']);
  });
});
