import { describe, expect, it } from 'vitest';
import { IDLE_AFTER_MS, isIdle, type IdleFacts } from '../idle';

const NOW = 10_000_000;

function facts(change: Partial<IdleFacts> = {}): IdleFacts {
  return { lastInputAt: NOW - IDLE_AFTER_MS, hidden: false, unsavedText: false, stops: [], hubHere: false, ...change };
}

describe('the idle rule (UPD-003)', () => {
  it('UPD-003: 15 minutes with no input and nothing to stop is idle', () => {
    expect(isIdle(facts(), NOW)).toBe(true);
  });

  it('UPD-003: input a moment under 15 minutes ago is not idle', () => {
    expect(isIdle(facts({ lastInputAt: NOW - IDLE_AFTER_MS + 1 }), NOW)).toBe(false);
  });

  it('UPD-003: a hidden or minimised window is idle at once, with no wait for the 15 minutes', () => {
    expect(isIdle(facts({ lastInputAt: NOW, hidden: true }), NOW)).toBe(true);
  });

  it('UPD-003: typed text that is not saved is never idle, also with the window hidden', () => {
    expect(isIdle(facts({ unsavedText: true }), NOW)).toBe(false);
    expect(isIdle(facts({ unsavedText: true, hidden: true }), NOW)).toBe(false);
  });

  it('UPD-013: when the restart would stop something, the app does not restart by itself', () => {
    for (const stop of [
      { kind: 'live-sessions', count: 1, everyOperator: false },
      { kind: 'hub-builds', count: 1 },
      { kind: 'build-step' },
      { kind: 'device-link' },
      { kind: 'remote-desktop' },
    ] as const) {
      expect(isIdle(facts({ hidden: true, stops: [stop] }), NOW)).toBe(false);
    }
  });

  it('UPD-003: the hub on this computer stops for the restart but does not by itself block it', () => {
    expect(isIdle(facts({ hubHere: true }), NOW)).toBe(true);
  });

  it('UPD-003: a clock that went back is not time away', () => {
    expect(isIdle(facts({ lastInputAt: NOW + IDLE_AFTER_MS }), NOW)).toBe(false);
  });
});
