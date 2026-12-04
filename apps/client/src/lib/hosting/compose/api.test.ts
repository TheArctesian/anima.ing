import { describe, expect, it } from 'vitest';
import { backEnded, backMessage, type BackStatus } from './api';

const back = (state: string, extra: Partial<BackStatus> = {}): BackStatus => ({
  id: 'b', applicationId: 'a', deviceId: 'd', state, reason: null, health: null, dataNotRestored: null, ...extra,
});

describe('the way back to the earlier images (HOST-032, HOST-033)', () => {
  it('says the health after the wait and that the data of a volume was not brought back', () => {
    const message = backMessage(back('done', { health: 'unhealthy', dataNotRestored: true }));
    expect(message).toContain('unhealthy');
    expect(message).toContain('volumes was not brought back');
  });

  it('says that data does not come back also when the application has no volume', () => {
    expect(backMessage(back('done', { health: 'healthy', dataNotRestored: false }))).toContain('Data was not brought back.');
  });

  it('tells the operator why nothing could be brought back', () => {
    expect(backMessage(back('refused', { reason: 'nothing_kept' }))).toContain('No earlier version is kept');
    expect(backEnded(back('refused'))).toBe(true);
    expect(backEnded(back('finishing'))).toBe(false);
  });
});
