import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { SessionEnding, SessionEndReason } from '../../ending';
import { RECONNECT_BACKOFF, SETTLE_MS, TRY_WINDOW_MS, canRetry, type StartRefusal } from './retry';
import { GATE_POLL_MS, ReconnectSeries, triesNote, type SeenStage, type Tries } from './series';

const LOST: SessionEnding = { reason: undefined, opened: true, text: 'Connection to the hub lost.' };
const ended = (reason: SessionEndReason | undefined, refusal?: StartRefusal): SeenStage => ({
  kind: 'ended',
  ending: { reason, opened: refusal === undefined, text: 'fixed' },
  refusal,
});

/** With `fails`, each try ends at once, as a device that does not answer yet. */
function series(options: { gate?: () => boolean | Promise<boolean>; random?: number; fails?: boolean } = {}) {
  const tries: number[] = [];
  const told: Tries[] = [];
  const started = Date.now();
  const under: ReconnectSeries = new ReconnectSeries({
    timer: { set: (callback, ms) => setTimeout(callback, ms), clear: (handle) => clearTimeout(handle as number) },
    now: () => Date.now(),
    random: () => options.random ?? 0.5,
    gate: options.gate ?? (() => true),
    retry: () => {
      tries.push(Date.now() - started);
      if (options.fails === true) tryEnds(under, { kind: 'ended', ending: LOST });
    },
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

describe('RA-054, RA-060: the window of the tries', () => {
  it('waits 1.5 s after the drop, then each step of TailRemote, then each 5 s, until 120 s; the last try starts at 120 s', async () => {
    const { under, tries, last } = series({ fails: true });
    dropped(under);
    expect(last()).toEqual({ reconnecting: true, secondsLeft: 120, gaveUp: false });
    const expected: number[] = [];
    for (let at = SETTLE_MS, step = 0; at < TRY_WINDOW_MS; step += 1) {
      at = Math.min(TRY_WINDOW_MS, at + (RECONNECT_BACKOFF.steps[step] ?? RECONNECT_BACKOFF.steady));
      expected.push(at);
    }
    await vi.advanceTimersByTimeAsync(10_000);
    expect(last()).toEqual({ reconnecting: true, secondsLeft: 110, gaveUp: false });
    await vi.advanceTimersByTimeAsync(TRY_WINDOW_MS - 10_000);
    expect(tries).toEqual(expected);
    expect(tries.at(-1)).toBe(TRY_WINDOW_MS);
    expect(last()).toEqual({ reconnecting: false, secondsLeft: 0, gaveUp: true });
    under.trigger();
    await vi.advanceTimersByTimeAsync(60_000);
    expect(tries).toEqual(expected);
  });

  it('a try that runs at the end of the window may still reach the picture', async () => {
    const { under, tries, last } = series();
    dropped(under);
    await vi.advanceTimersByTimeAsync(SETTLE_MS + 250);
    under.see({ kind: 'starting' });
    await vi.advanceTimersByTimeAsync(TRY_WINDOW_MS);
    expect(last()).toEqual({ reconnecting: true, secondsLeft: 0, gaveUp: false });
    under.see({ kind: 'open', connected: true });
    expect(last()).toEqual({ reconnecting: false, secondsLeft: 0, gaveUp: false });
    expect(tries).toHaveLength(1);
  });

  it('offline for 5 minutes, then online: a try starts at once, and the window keeps the time it had left', async () => {
    let online = true;
    const { under, tries, last } = series({ gate: () => online, fails: true });
    dropped(under);
    await vi.advanceTimersByTimeAsync(SETTLE_MS + 250);
    online = false;
    await vi.advanceTimersByTimeAsync(5 * 60_000);
    expect(tries).toEqual([SETTLE_MS + 250]);
    const waited = SETTLE_MS + 250 + 500;
    expect(last()).toEqual({ reconnecting: true, secondsLeft: Math.ceil((TRY_WINDOW_MS - waited) / 1000), gaveUp: false });
    online = true;
    under.trigger();
    await vi.advanceTimersByTimeAsync(0);
    expect(tries).toEqual([SETTLE_MS + 250, SETTLE_MS + 250 + 5 * 60_000]);
    await vi.advanceTimersByTimeAsync(TRY_WINDOW_MS - waited - 1);
    expect(last()?.reconnecting).toBe(true);
    await vi.advanceTimersByTimeAsync(1);
    expect(last()).toEqual({ reconnecting: false, secondsLeft: 0, gaveUp: true });
  });
});

describe('RA-054: the back-off of the tries', () => {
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
    expect(last()).toEqual({ reconnecting: false, secondsLeft: 0, gaveUp: false });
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
    expect(last()).toEqual({ reconnecting: false, secondsLeft: 0, gaveUp: false });
  });
});

describe('RA-060: the triggers and the wait while the tab is hidden', () => {
  it('a trigger starts the due try at once, and the steps go on from it', async () => {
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
    expect(last()).toEqual({ reconnecting: true, secondsLeft: 119, gaveUp: false });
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
  it('names the seconds left of the window, and says when the tries stopped', () => {
    expect(triesNote({ reconnecting: true, secondsLeft: 95, gaveUp: false })).toBe('Reconnecting: 95 s left');
    expect(triesNote({ reconnecting: false, secondsLeft: 0, gaveUp: true })).toBe('Not connected after 2 minutes of tries');
    expect(triesNote({ reconnecting: false, secondsLeft: 0, gaveUp: false })).toBeUndefined();
  });
});
