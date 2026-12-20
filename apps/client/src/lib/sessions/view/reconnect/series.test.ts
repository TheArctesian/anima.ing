import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { SessionEnding, SessionEndReason } from '../../ending';
import { MOST_TRIES, RECONNECT_BACKOFF, SETTLE_MS, canRetry, type StartRefusal } from './retry';
import { GATE_POLL_MS, ReconnectSeries, triesNote, type SeenStage, type Tries } from './series';

const LOST: SessionEnding = { reason: undefined, opened: true, text: 'Connection to the hub lost.' };
const ended = (reason: SessionEndReason | undefined, refusal?: StartRefusal): SeenStage => ({
  kind: 'ended',
  ending: { reason, opened: refusal === undefined, text: 'fixed' },
  refusal,
});

function series(options: { gate?: () => boolean | Promise<boolean>; random?: number } = {}) {
  const tries: number[] = [];
  const told: Tries[] = [];
  const started = Date.now();
  const under = new ReconnectSeries({
    timer: { set: (callback, ms) => setTimeout(callback, ms), clear: (handle) => clearTimeout(handle as number) },
    now: () => Date.now(),
    random: () => options.random ?? 0.5,
    gate: options.gate ?? (() => true),
    retry: () => tries.push(Date.now() - started),
    onchange: (next) => told.push(next),
  });
  return { under, tries, last: () => told.at(-1) };
}

/** A session that was ready and then dropped with `end`. */
function dropped(under: ReconnectSeries, end: SeenStage = { kind: 'ended', ending: LOST }): void {
  under.see({ kind: 'starting' });
  under.see({ kind: 'open', connected: true });
  under.see({ kind: 'ending' });
  under.see(end);
}

/** The try that `retry` asked for starts, and ends with `end`. */
function tryEnds(under: ReconnectSeries, end: SeenStage): void {
  under.see({ kind: 'starting' });
  under.see(end);
}

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(() => {
  vi.useRealTimers();
});

describe('RA-054: what can be tried again', () => {
  it.each([
    [undefined, undefined, true],
    ['TIMEOUT', undefined, true],
    ['HUB_SHUTDOWN', undefined, true],
    ['GATEWAY_ERROR', undefined, true],
    ['OPERATOR', undefined, false],
    ['REMOTE_CLOSED', undefined, false],
    ['AUTH_FAILED', undefined, false],
    ['HOST_KEY_MISMATCH', undefined, false],
    ['SERVER_CERTIFICATE_MISMATCH', undefined, false],
    ['PROTOCOL_ERROR', undefined, false],
    ['VNC_USER_NAME_NOT_USED', undefined, false],
    [undefined, 'unreachable', true],
    [undefined, 'UNAVAILABLE', true],
    [undefined, 'SESSION_LIMIT', true],
    [undefined, 'CONFLICT', false],
    [undefined, 'UNAUTHENTICATED', false],
    [undefined, 'FORBIDDEN', false],
    [undefined, 'NOT_FOUND', false],
    [undefined, 'bad-address', false],
  ] as const)('an end with reason %s and refusal %s can be retried: %s', (reason, refusal, retry) => {
    expect(canRetry({ reason, opened: true, text: 'fixed' }, refusal)).toBe(retry);
  });
});

describe('RA-054: the back-off of the tries', () => {
  it('waits 1.5 s after the drop, then each step of TailRemote, then each 5 s, and stops after 10 tries', async () => {
    const { under, tries, last } = series();
    dropped(under);
    expect(last()).toEqual({ reconnecting: true, attempt: 1, gaveUp: false });
    const steps = [...RECONNECT_BACKOFF.steps, ...Array.from({ length: MOST_TRIES - RECONNECT_BACKOFF.steps.length }, () => RECONNECT_BACKOFF.steady)];
    let at = SETTLE_MS;
    const expected: number[] = [];
    for (const step of steps) {
      at += step;
      expected.push(at);
      await vi.advanceTimersByTimeAsync(step + (expected.length === 1 ? SETTLE_MS : 0));
      tryEnds(under, { kind: 'ended', ending: LOST });
    }
    expect(tries).toEqual(expected);
    expect(last()).toEqual({ reconnecting: false, attempt: 0, gaveUp: true });
    await vi.advanceTimersByTimeAsync(60_000);
    expect(tries).toHaveLength(MOST_TRIES);
  });

  it('spreads each wait by 20 % to each side', async () => {
    const early = series({ random: 0 });
    dropped(early.under);
    await vi.advanceTimersByTimeAsync(SETTLE_MS + 199);
    expect(early.tries).toEqual([]);
    await vi.advanceTimersByTimeAsync(1);
    expect(early.tries).toEqual([SETTLE_MS + 200]);
    const late = series({ random: 0.999 });
    dropped(late.under);
    await vi.advanceTimersByTimeAsync(SETTLE_MS + 299);
    expect(late.tries).toEqual([]);
    await vi.advanceTimersByTimeAsync(1);
    expect(late.tries).toEqual([SETTLE_MS + 300]);
  });

  it('counts the 1.5 s from the drop, so a slow end of the session waits only the step', async () => {
    const { under, tries } = series();
    under.see({ kind: 'starting' });
    under.see({ kind: 'open', connected: true });
    under.see({ kind: 'ending' });
    await vi.advanceTimersByTimeAsync(5000);
    under.see({ kind: 'ended', ending: LOST });
    await vi.advanceTimersByTimeAsync(250);
    expect(tries).toEqual([5250]);
  });

  it('starts again from the first step after a try that reached the picture', async () => {
    const { under, tries } = series();
    dropped(under);
    await vi.advanceTimersByTimeAsync(SETTLE_MS + 250);
    tryEnds(under, { kind: 'ended', ending: LOST });
    await vi.advanceTimersByTimeAsync(500);
    expect(tries).toHaveLength(2);
    under.see({ kind: 'starting' });
    under.see({ kind: 'open', connected: true });
    under.see({ kind: 'ending' });
    under.see({ kind: 'ended', ending: LOST });
    await vi.advanceTimersByTimeAsync(SETTLE_MS + 250);
    expect(tries).toHaveLength(3);
  });
});

describe('RA-054: the ends that start no tries or stop them', () => {
  it('never tries after an end that cannot be retried, and shows Reconnect with no "gave up"', async () => {
    const { under, tries, last } = series();
    dropped(under, ended('AUTH_FAILED'));
    await vi.advanceTimersByTimeAsync(120_000);
    expect(tries).toEqual([]);
    expect(last()).toEqual({ reconnecting: false, attempt: 0, gaveUp: false });
  });

  it('never tries after a session that did not reach its picture', async () => {
    const { under, tries } = series();
    under.see({ kind: 'starting' });
    under.see({ kind: 'open', connected: false });
    under.see({ kind: 'ending' });
    under.see(ended('GATEWAY_ERROR'));
    await vi.advanceTimersByTimeAsync(120_000);
    expect(tries).toEqual([]);
  });

  it('tries again after the session limit, and stops at a refused token', async () => {
    const { under, tries, last } = series();
    dropped(under, ended('TIMEOUT'));
    await vi.advanceTimersByTimeAsync(SETTLE_MS + 250);
    tryEnds(under, ended(undefined, 'SESSION_LIMIT'));
    await vi.advanceTimersByTimeAsync(500);
    expect(tries).toHaveLength(2);
    tryEnds(under, ended(undefined, 'UNAUTHENTICATED'));
    await vi.advanceTimersByTimeAsync(60_000);
    expect(tries).toHaveLength(2);
    expect(last()?.reconnecting).toBe(false);
  });
  it('stops at once at a certificate or a host key that is not accepted (a CONFLICT with no reason)', async () => {
    const { under, tries, last } = series();
    dropped(under, ended('TIMEOUT'));
    await vi.advanceTimersByTimeAsync(SETTLE_MS + 250);
    tryEnds(under, ended(undefined, 'CONFLICT'));
    await vi.advanceTimersByTimeAsync(60_000);
    expect(tries).toHaveLength(1);
    expect(last()?.reconnecting).toBe(false);
  });
  it('an end that changes while a try waits (a newer window took the session) stops the wait', async () => {
    const { under, tries, last } = series();
    dropped(under, ended('TIMEOUT'));
    under.see(ended('OPERATOR'));
    await vi.advanceTimersByTimeAsync(60_000);
    expect(tries).toEqual([]);
    expect(last()).toEqual({ reconnecting: false, attempt: 0, gaveUp: false });
  });
});

describe('RA-060: the triggers and the wait while the tab is hidden', () => {
  it('a trigger starts the due try at once, and the count goes on from it', async () => {
    const { under, tries } = series();
    dropped(under);
    under.trigger();
    await vi.advanceTimersByTimeAsync(0);
    expect(tries).toEqual([0]);
    tryEnds(under, { kind: 'ended', ending: LOST });
    await vi.advanceTimersByTimeAsync(499);
    expect(tries).toHaveLength(1);
    await vi.advanceTimersByTimeAsync(1);
    expect(tries).toHaveLength(2);
  });

  it('a trigger while no try is due starts nothing', async () => {
    const { under, tries } = series();
    under.trigger();
    dropped(under, ended('REMOTE_CLOSED'));
    under.trigger();
    await vi.advanceTimersByTimeAsync(10_000);
    expect(tries).toEqual([]);
  });

  it('a due try waits while the gate is shut (a hidden tab), and starts at the trigger once it opens', async () => {
    let open = false;
    const { under, tries, last } = series({ gate: () => open });
    dropped(under);
    await vi.advanceTimersByTimeAsync(60_000);
    expect(tries).toEqual([]);
    expect(last()).toEqual({ reconnecting: true, attempt: 1, gaveUp: false });
    open = true;
    under.trigger();
    await vi.advanceTimersByTimeAsync(0);
    expect(tries).toEqual([60_000]);
  });

  it('a gate that opens with no event (the link of a phone coming Up) is read again each second', async () => {
    let open = false;
    const { under, tries } = series({ gate: () => Promise.resolve(open) });
    dropped(under);
    await vi.advanceTimersByTimeAsync(SETTLE_MS + 250 + 3 * GATE_POLL_MS);
    expect(tries).toEqual([]);
    open = true;
    await vi.advanceTimersByTimeAsync(GATE_POLL_MS);
    expect(tries).toEqual([SETTLE_MS + 250 + 4 * GATE_POLL_MS]);
  });

  it('after stop, no try starts', async () => {
    const { under, tries } = series();
    dropped(under);
    under.stop();
    under.trigger();
    await vi.advanceTimersByTimeAsync(60_000);
    expect(tries).toEqual([]);
  });
});

describe('RA-054: the line of the tries', () => {
  it('names the try and the limit, and says when the tries stopped', () => {
    expect(triesNote({ reconnecting: true, attempt: 3, gaveUp: false })).toBe('Reconnecting: try 3 of 10');
    expect(triesNote({ reconnecting: false, attempt: 0, gaveUp: true })).toBe('Not connected after 10 tries');
    expect(triesNote({ reconnecting: false, attempt: 0, gaveUp: false })).toBeUndefined();
  });
});
