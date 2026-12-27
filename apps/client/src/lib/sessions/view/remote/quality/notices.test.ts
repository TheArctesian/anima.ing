import { describe, expect, it } from 'vitest';
import type { QualityNumbers, SecondReport } from '../../../tunnel/quality/meter';
import type { QualityFeed } from '../../../tunnel/quality/watch';
import { relayedChecks, UNSTABLE, UNSTABLE_AT_LOW, UNSTABLE_AT_LOW_RELAYED } from './notices';
import { SessionQuality, type QualityTimer } from './quality.svelte';
import type { QualityPreset } from '$lib/hub/generated/graphql';
import type { QualityPort, SessionRoute } from '../../../quality/api';
import { BAD_SECONDS_IN_A_ROW, UnstableWatch, WARM_UP_SECONDS } from './unstable';

const CALM: SecondReport = { hubRoundTripMs: 30, frames: 30, dropped: 0, bytes: 1000 };
const SLOW: SecondReport = { ...CALM, hubRoundTripMs: 220 };
const NUMBERS = { hubRoundTripMs: 30, gatewayRoundTripMs: 32 } as QualityNumbers;
const RELAYED: SessionRoute = { deviceId: 'd-1', path: 'RELAYED', network: 'VPN', relay: 'ams', deviceRoundTripMs: undefined };

function seconds(watch: UnstableWatch, list: readonly SecondReport[]): boolean[] {
  return list.map((second) => watch.heard(second));
}

describe('connection unstable (RA-070)', () => {
  it('RA-070: the warm-up seconds never count', () => {
    expect(seconds(new UnstableWatch(), Array<SecondReport>(WARM_UP_SECONDS).fill(SLOW))).not.toContain(true);
  });

  it('RA-070: four bad seconds in a row after the warm-up make it unstable once', () => {
    const watch = new UnstableWatch();
    seconds(watch, Array<SecondReport>(WARM_UP_SECONDS).fill(CALM));
    const said = seconds(watch, Array<SecondReport>(BAD_SECONDS_IN_A_ROW + 6).fill(SLOW));
    expect(said.indexOf(true)).toBe(BAD_SECONDS_IN_A_ROW - 1);
    expect(said.filter(Boolean)).toHaveLength(1);
  });

  it('RA-070: a good second starts the count again, and five dropped frames make a second bad', () => {
    const watch = new UnstableWatch();
    seconds(watch, Array<SecondReport>(WARM_UP_SECONDS).fill(CALM));
    expect(seconds(watch, [SLOW, SLOW, SLOW, CALM, SLOW, SLOW, SLOW])).not.toContain(true);
    expect(watch.heard({ ...CALM, dropped: 5 })).toBe(true);
  });
});

/** A feed that the test closes a second at a time. */
function feed(numbers: QualityNumbers = NUMBERS): { feed: QualityFeed; presets: string[]; second(report: SecondReport): void } {
  const listeners = new Set<(numbers: QualityNumbers, second: SecondReport) => void>();
  const presets: string[] = [];
  return {
    feed: {
      numbers: () => numbers,
      listen: (listener) => {
        listeners.add(listener);
        return () => listeners.delete(listener);
      },
      preset: (preset) => presets.push(preset),
    },
    presets,
    second: (report) => {
      for (const listener of listeners) listener(numbers, report);
    },
  };
}

const NO_TIMER: QualityTimer = { every: () => () => undefined };

function port(route: SessionRoute | undefined, preset: QualityPreset = 'BALANCED'): QualityPort {
  return { route: () => Promise.resolve(route), preset: () => Promise.resolve(preset) };
}

async function settled(): Promise<void> {
  for (let turn = 0; turn < 4; turn += 1) await Promise.resolve();
}

async function opened(route: SessionRoute | undefined, numbers: QualityNumbers = NUMBERS, preset: QualityPreset = 'BALANCED') {
  const quality = new SessionQuality();
  const source = feed(numbers);
  const stop = quality.follow({ sessionId: 's-1', tunnel: { quality: source.feed } }, port(route, preset), NO_TIMER);
  await settled();
  return { quality, source, stop };
}

function unstable(source: ReturnType<typeof feed>): void {
  for (let second = 0; second < WARM_UP_SECONDS; second += 1) source.second(CALM);
  for (let second = 0; second < BAD_SECONDS_IN_A_ROW; second += 1) source.second(SLOW);
}

const DIRECT: SessionRoute = { ...RELAYED, path: 'DIRECT' };

describe('the notices of a session (RA-070, TRL-005)', () => {
  it('RA-070: the unstable notice offers Low, and once closed it does not come again in the session', async () => {
    const { quality, source } = await opened(DIRECT);
    unstable(source);
    expect(quality.notice).toEqual({ kind: 'unstable', text: UNSTABLE, offerLow: true, offerChecks: false });
    quality.close();
    unstable(source);
    expect(quality.notice).toBeUndefined();
  });

  it('RA-069: Low switches the open session and is not offered again', async () => {
    const { quality, source } = await opened(DIRECT);
    unstable(source);
    quality.useLow();
    quality.close();
    expect(source.presets).toEqual(['low']);
    expect(quality.atLow).toBe(true);
  });

  it("RA-069: Low is not offered by a hub that gave no route, nor on guacd, which reports no lag", async () => {
    const older = await opened(undefined);
    unstable(older.source);
    expect(older.quality.notice).toMatchObject({ offerLow: false });
    const guacd = await opened(DIRECT, { hubRoundTripMs: 30 } as QualityNumbers);
    unstable(guacd.source);
    expect(guacd.quality.notice).toMatchObject({ offerLow: false });
  });

  it("RA-069: a device whose own preset is Low starts the session at Low", async () => {
    const { quality, source } = await opened(DIRECT, NUMBERS, 'LOW');
    unstable(source);
    expect(quality.notice).toMatchObject({ text: UNSTABLE_AT_LOW, offerLow: false });
  });

  it('RA-070: at Low the notice offers Low no more and sends the person to the path', async () => {
    const direct = await opened({ ...RELAYED, path: 'DIRECT' });
    direct.quality.atLow = true;
    unstable(direct.source);
    expect(direct.quality.notice).toMatchObject({ text: UNSTABLE_AT_LOW, offerLow: false, offerChecks: false });
    const relayed = await opened(RELAYED);
    relayed.quality.atLow = true;
    unstable(relayed.source);
    expect(relayed.quality.notice).toMatchObject({ text: UNSTABLE_AT_LOW_RELAYED, offerLow: false, offerChecks: true });
  });

  it('TRL-005: a relayed path shows its notice with the relay name until the person closes it for the session', async () => {
    const { quality } = await opened(RELAYED);
    expect(quality.notice).toEqual({ kind: 'relayed', text: 'This session goes through the relay ams and can be slow.' });
    quality.close();
    expect(quality.notice).toBeUndefined();
  });

  it('TRL-005: a new session (a reconnect) shows the relayed notice again', async () => {
    const { quality, stop } = await opened(RELAYED);
    quality.close();
    stop();
    quality.follow({ sessionId: 's-2', tunnel: {} }, port(RELAYED), NO_TIMER);
    await settled();
    expect(quality.notice?.kind).toBe('relayed');
  });

  it('TRL-005: the checks name the ranges of the network that carries the session', () => {
    expect(relayedChecks(RELAYED)[0]).toBe('A different VPN or proxy program that takes 100.64.0.0/10 or fd7a:115c:a1e0::/48.');
    expect(relayedChecks({ ...RELAYED, network: 'LINK' })[0]).toBe('A different VPN or proxy program that takes fd41:4e49:4d41::/48, or the UDP traffic of the link.');
    expect(relayedChecks(RELAYED).slice(1)).toEqual(['A firewall that blocks UDP.', 'A network with no IPv6.', 'Two computers that are both behind a strict NAT.']);
  });
});

it('DRS-011: a direct session does not use the relay between the hub and the device, so it has no notice of it', async () => {
  const quality = new SessionQuality();
  quality.follow({ sessionId: 's-1', tunnel: { quality: feed().feed, way: { kind: 'direct' } } }, port(RELAYED), NO_TIMER);
  await settled();
  expect(quality.notice).toBeUndefined();
  expect(quality.lines[0]?.value).toBe('Direct');
});
