import { describe, expect, it } from 'vitest';
import { backoffDelay, type Backoff } from './backoff';

const STEPS: Backoff = { steps: [250, 500, 1000], steady: 5000, jitter: 0.2 };

describe('RA-054: the back-off of the client', () => {
  it('waits each step in turn, then the steady wait for each retry after the steps', () => {
    expect([0, 1, 2, 3, 9].map((retry) => backoffDelay(STEPS, retry, 0.5))).toEqual([250, 500, 1000, 5000, 5000]);
  });

  it('spreads each wait by the jitter to each side, and never outside it', () => {
    expect(backoffDelay(STEPS, 2, 0)).toBe(800);
    expect(backoffDelay(STEPS, 2, 0.999_999)).toBe(1200);
    expect(backoffDelay(STEPS, 3, 0.25)).toBe(4500);
  });

  it('with no jitter, each wait is the step, whatever the random number', () => {
    expect(backoffDelay({ ...STEPS, jitter: 0 }, 1, 0.9)).toBe(500);
  });
});
