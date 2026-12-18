import { describe, expect, it } from 'vitest';
import { RESTART_FAILED_LINE, type Repeat } from '../../schedule';
import { recordingLog } from '../../tests/updates.fixture';
import { IDLE_AFTER_MS, type IdleFacts } from '../idle';
import { createIdleRestart, IDLE_LOOK_MS } from '../idle-restart';

const NOW = 50_000_000;
const IDLE: IdleFacts = { lastInputAt: NOW - IDLE_AFTER_MS, hidden: false, unsavedText: false, stops: [], hubHere: false };
const BUSY: IdleFacts = { ...IDLE, stops: [{ kind: 'build-step' }] };

/** A promise that the test settles by hand, to put a step of the person between the read and the decision. */
function pending<T>() {
  let settle: (value: T) => void = () => undefined;
  const promise = new Promise<T>((resolve) => {
    settle = resolve;
  });
  return { promise, settle };
}

const drain = async (): Promise<void> => {
  for (let round = 0; round < 5; round += 1) await Promise.resolve();
};

function harness() {
  let ready = true;
  let clock = NOW;
  let next: () => Promise<IdleFacts | null> = () => Promise.resolve(IDLE);
  const seen: (IdleFacts | null)[] = [];
  const timers: { run: () => void; ms: number; cancelled: boolean }[] = [];
  const counts = { facts: 0, restarts: 0 };
  let restart: () => Promise<void> = () => Promise.resolve();
  const log = recordingLog();
  const repeat: Repeat = (run, ms) => {
    const timer = { run, ms, cancelled: false };
    timers.push(timer);
    return () => {
      timer.cancelled = true;
    };
  };
  const idle = createIdleRestart({
    ready: () => ready,
    facts: () => {
      counts.facts += 1;
      return next();
    },
    onFacts: (facts) => seen.push(facts),
    restart: () => {
      counts.restarts += 1;
      return restart();
    },
    repeat,
    now: () => clock,
    log,
  });
  const tick = async (): Promise<void> => {
    clock += IDLE_LOOK_MS;
    for (const timer of timers.filter((t) => !t.cancelled)) timer.run();
    await drain();
  };
  return {
    idle,
    log,
    timers,
    counts,
    seen,
    tick,
    setReady: (value: boolean) => {
      ready = value;
    },
    setFacts: (make: () => Promise<IdleFacts | null>) => {
      next = make;
    },
    setRestart: (make: () => Promise<void>) => {
      restart = make;
    },
  };
}

describe('the restart by itself (UPD-003)', () => {
  it('UPD-003: an idle app with an update ready restarts at the first look, and the look runs each minute', async () => {
    const h = harness();
    h.idle.start();
    await drain();
    expect(h.counts.restarts).toBe(1);
    expect(h.timers.map((t) => t.ms)).toEqual([IDLE_LOOK_MS]);
  });

  it('UPD-003: with no update ready nothing is read and nothing restarts', async () => {
    const h = harness();
    h.setReady(false);
    h.idle.start();
    await h.tick();
    expect(h.counts).toEqual({ facts: 0, restarts: 0 });
  });

  it('UPD-013: a busy app waits, and restarts at the look after the work ended', async () => {
    const h = harness();
    h.setFacts(() => Promise.resolve(BUSY));
    h.idle.start();
    await drain();
    expect(h.counts.restarts).toBe(0);
    expect(h.seen).toEqual([BUSY]);
    h.setFacts(() => Promise.resolve(IDLE));
    await h.tick();
    expect(h.counts.restarts).toBe(1);
  });

  it('UPD-003: a fact that could not be read, or a read that threw, is never idle', async () => {
    const h = harness();
    h.setFacts(() => Promise.resolve(null));
    h.idle.start();
    await drain();
    h.setFacts(() => Promise.reject(new Error('the shell did not answer')));
    await h.tick();
    expect(h.counts.restarts).toBe(0);
    expect(h.seen).toEqual([null, null]);
  });

  it('UPD-003: a restart that fails is logged once with fixed text and the app does not try again by itself', async () => {
    const h = harness();
    h.setRestart(() => Promise.reject(new Error('relaunch refused at https://user:pw@feed')));
    h.idle.start();
    await drain();
    await h.tick();
    await h.tick();
    expect(h.counts.restarts).toBe(1);
    expect(h.log.lines).toEqual([RESTART_FAILED_LINE]);
    expect(h.timers[0]?.cancelled).toBe(true);
  });
});

describe('races of the restart by itself', () => {
  it('UPD-003: a look that still waits for its facts starts no second read when the timer fires', async () => {
    const h = harness();
    const slow = pending<IdleFacts | null>();
    h.setFacts(() => slow.promise);
    h.idle.start();
    await h.tick();
    await h.tick();
    expect(h.counts.facts).toBe(1);
    slow.settle(IDLE);
    await drain();
    expect(h.counts.restarts).toBe(1);
  });

  it('UPD-003: a stop while the facts are read means no restart when they come back idle', async () => {
    const h = harness();
    const slow = pending<IdleFacts | null>();
    h.setFacts(() => slow.promise);
    h.idle.start();
    await drain();
    h.idle.stop();
    slow.settle(IDLE);
    await drain();
    expect(h.counts.restarts).toBe(0);
    expect(h.seen).toEqual([]);
  });

  it('UPD-003: a stop then a start reads afresh, and the old read that comes back late does nothing', async () => {
    const h = harness();
    const old = pending<IdleFacts | null>();
    h.setFacts(() => old.promise);
    h.idle.start();
    await drain();
    h.idle.stop();
    h.idle.start();
    old.settle(IDLE);
    await drain();
    expect(h.counts.restarts).toBe(0);
    h.setFacts(() => Promise.resolve(IDLE));
    await h.tick();
    expect(h.counts.restarts).toBe(1);
  });

});

describe('races between a look and a restart', () => {
  it('UPD-003: a restart in flight is not asked for a second time by the next look', async () => {
    const h = harness();
    const ending = pending<undefined>();
    h.setRestart(() => ending.promise);
    h.idle.start();
    await drain();
    await h.tick();
    await h.idle.look();
    expect(h.counts.restarts).toBe(1);
  });

  it('UPD-003: the update that stopped being ready while the facts were read is not restarted into', async () => {
    const h = harness();
    const slow = pending<IdleFacts | null>();
    h.setFacts(() => slow.promise);
    h.idle.start();
    await drain();
    h.setReady(false);
    slow.settle(IDLE);
    await drain();
    expect(h.counts.restarts).toBe(0);
  });

  it('UPD-003: starting twice runs one cadence', async () => {
    const h = harness();
    h.setFacts(() => Promise.resolve(BUSY));
    h.idle.start();
    h.idle.start();
    await drain();
    expect(h.timers).toHaveLength(1);
    expect(h.counts.facts).toBe(1);
  });
});
