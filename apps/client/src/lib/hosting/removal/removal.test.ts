import { describe, expect, it } from 'vitest';
import type { RemovalStatus } from './api';
import { confirmed, ended, losses, projectVolumes, removalMessage } from './removal';

const status = (over: Partial<RemovalStatus>): RemovalStatus => ({
  id: 'r', applicationId: 'a', deviceId: 'd', state: 'queued', reason: null, volumes: false, images: false, removed: null, ...over,
});

describe('HSE-026: a removal says what it loses', () => {
  it('names only the volumes that Compose made for the project', () => {
    expect(projectVolumes('tracks', [{ name: 'tracks_media' }, { name: 'tracksplus_db' }, { name: 'tracks_db' }, { name: 'other' }]))
      .toEqual(['tracks_db', 'tracks_media']);
  });

  it('says that the volumes and their data stay unless the operator asks', () => {
    const kept = losses(['tracks-app'], ['tracks_db'], { volumes: false, images: false });
    expect(kept.map((line) => line.label)).toEqual(['Goes', 'Stays', 'Stays']);
    expect(kept[1]?.text).toBe('Volumes: tracks_db, with their data.');
    const gone = losses(['tracks-app', 'tracks-db'], ['tracks_db'], { volumes: true, images: true });
    expect(gone[0]?.text).toBe('2 containers: tracks-app, tracks-db. The networks of the project.');
    expect(gone[1]).toEqual({ label: 'Goes', text: 'Volumes: tracks_db, with their data. The bind folders of the application.', gone: true });
    expect(gone[2]?.label).toBe('Goes');
  });

  it('does not name volumes before the machine answered', () => {
    expect(losses(['a'], null, { volumes: true, images: false })[1]?.text).toMatch(/^The volumes of the project, with their data/);
  });

  it('turns Remove on only for the exact name', () => {
    expect(confirmed(' Tracks ', 'Tracks')).toBe(true);
    expect(confirmed('tracks', 'Tracks')).toBe(false);
  });

  it('reports what the machine removed and each reason in words', () => {
    const removed = { containers: { count: 2 }, networks: { count: 1 }, volumes: { count: 2 }, images: null };
    expect(removalMessage(status({ state: 'done', removed }))).toBe('Removed 2 containers, 1 network, 2 volumes.');
    expect(removalMessage(status({ state: 'refused', reason: 'not_at_machine' }))).toMatch(/The hub may delete volumes/);
    expect(ended(status({ state: 'refused' }))).toBe(true);
    expect(ended(status({ state: 'running' }))).toBe(false);
  });
});
