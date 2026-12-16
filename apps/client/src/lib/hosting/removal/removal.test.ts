import { describe, expect, it } from 'vitest';
import type { RemovalStatus } from './api';
import { observedMembers } from './plan';
import { confirmed, ended, removalMessage, storageMessage, uncertainRemoval } from './removal';

const status = (over: Partial<RemovalStatus>): RemovalStatus => ({
  id: 'r', applicationId: 'a', deviceId: 'd', state: 'queued', reason: null, volumes: false, images: false, removed: null, ...over,
});

describe('HSE-026: a removal says what it loses', () => {
  it('uses exact managed IDs and never copies a suspect path from a label or image field', () => {
    expect(observedMembers([
      { id: 'c'.repeat(64), managedApplicationId: null, name: 'tracks-api', image: 'tracks-api:1' },
      { id: 'a'.repeat(64), managedApplicationId: 'app', name: 'tracks-api', image: 'registry.test:5000/web/tracks-api:1' },
      { id: 'b'.repeat(64), managedApplicationId: 'app', name: '/srv/name-canary', image: '/srv/image-canary' },
    ], 'app')).toEqual([
      { id: 'a'.repeat(64), name: 'tracks-api', observedImage: 'registry.test:5000/web/tracks-api:1' },
      { id: 'b'.repeat(64), name: null, observedImage: null },
    ]);
  });

  it('turns Remove on only for the exact name', () => {
    expect(confirmed(' Tracks ', 'Tracks')).toBe(true);
    expect(confirmed('tracks', 'Tracks')).toBe(false);
  });

  it('distinguishes a rejected submission from an unresolved acknowledgement', () => {
    expect(uncertainRemoval('FORBIDDEN')).toBe(false);
    expect(uncertainRemoval('CONFLICT')).toBe(false);
    for (const code of ['unreachable', 'malformed', 'INTERNAL', 'UNAVAILABLE'] as const) {
      expect(uncertainRemoval(code)).toBe(true);
    }
  });

  it('reports what the machine removed and each reason in words', () => {
    const removed = { containers: { count: 2 }, networks: { count: 1 }, volumes: { count: 2 }, images: null };
    expect(removalMessage(status({ state: 'done' }))).toContain('did not report');
    expect(removalMessage(status({ state: 'done', removed }))).toBe('Removed 2 containers, 1 network.');
    expect(removalMessage(status({ state: 'refused', reason: 'not_at_machine' }))).toMatch(/The hub may delete volumes/);
    expect(ended(status({ state: 'refused' }))).toBe(true);
    expect(ended(status({ state: 'running' }))).toBe(false);
  });

  it('keeps retention and reported deletion counts distinct in a completed receipt', () => {
    expect(storageMessage(status({ state: 'done' }))).toContain('does not preserve private application files');
    expect(storageMessage(status({ state: 'done' }))).toContain('retain-data option for managed volumes, bind data and retained copies');
    expect(storageMessage(status({ state: 'done', volumes: true }))).toContain('returned no volume count');
    const removed = { containers: { count: 2 }, networks: { count: 1 }, volumes: { count: 0 }, images: null };
    expect(storageMessage(status({ state: 'done', volumes: true, removed }))).toContain('reported a volume count of 0');
    expect(storageMessage(status({ state: 'failed', volumes: true, removed }))).toBeNull();
  });
});
