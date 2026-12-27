// The quality of the open session of one tab (RA-067): its numbers, its path, the slow part, and its notices
// (RA-070, TRL-005). Each notice comes at most once in a session; a new session (a reconnect) starts again.
import { UNKNOWN_QUALITY, type QualityNumbers, type SecondReport } from '../../../tunnel/quality/meter';
import type { SessionWay } from '../../../direct/way';
import type { QualityFeed } from '../../../tunnel/quality/watch';
import { relayedText, unstableNotice, type QualityNotice } from './notices';
import type { QualityPort, SessionRoute } from '../../../quality/api';
import { slowPart } from './slow';
import { UnstableWatch } from './unstable';
import { qualityLines, type QualityLine } from './words';

/** The part of an open session stage that the quality reads. */
export interface QualitySession {
  readonly sessionId: string;
  readonly tunnel: { readonly quality?: QualityFeed | undefined; readonly way?: SessionWay | undefined };
}

/** How often the path is asked again: it can change while the session is open. */
export const ROUTE_EVERY_MS = 10_000;

export interface QualityTimer {
  every(ms: number, run: () => void): () => void;
}

const BROWSER_TIMER: QualityTimer = {
  every: (ms, run) => {
    const handle = setInterval(run, ms);
    return () => {
      clearInterval(handle);
    };
  },
};

/** The path that the hub reports is the hub's own to the device: no part of a direct session, so no notice either. */
function withoutPath(route: SessionRoute | undefined): SessionRoute | undefined {
  return route && { ...route, path: undefined, network: undefined, relay: undefined, deviceRoundTripMs: undefined };
}

export class SessionQuality {
  numbers: QualityNumbers = $state.raw(UNKNOWN_QUALITY);
  route: SessionRoute | undefined = $state.raw();
  /** How this session goes to its device; `undefined` until a session is open. */
  way: SessionWay | undefined = $state.raw();
  /** The session uses the Low preset (RA-069), so the unstable notice offers it no more. */
  atLow = $state(false);
  readonly lines: readonly QualityLine[] = $derived(qualityLines(this.numbers, this.route, this.way));
  readonly slow: string = $derived(slowPart(this.numbers, this.route, this.way));
  #unstable: QualityNotice | undefined = $state.raw();
  #relayedClosed = $state(false);
  #watch = new UnstableWatch();
  #session: string | undefined;
  #feed: QualityFeed | undefined;
  #presetAsked = false;

  /**
   * Low can be taken in the session only from a hub that knows `preset` (it gave the route) on Anima's
   * gateway (it reported its lag): guacd ignores the instruction (RA-069, K4 Section 4).
   */
  get lowOffered(): boolean {
    return this.#feed !== undefined && this.route !== undefined && this.numbers.gatewayRoundTripMs !== undefined;
  }

  /** Switches the open session to Low; the device's own preset does not change. */
  useLow(): void {
    this.#feed?.preset('low');
    this.atLow = true;
  }

  /** The unstable notice first, then the relayed one; none that the person closed in this session. */
  get notice(): QualityNotice | undefined {
    if (this.#unstable !== undefined) return this.#unstable;
    if (this.route?.path !== 'RELAYED' || this.#relayedClosed) return undefined;
    return { kind: 'relayed', text: relayedText(this.route) };
  }

  /** Closes the notice shown; it does not come again in this session. */
  close(): void {
    if (this.#unstable !== undefined) this.#unstable = undefined;
    else this.#relayedClosed = true;
  }

  /** Follows `session` while it is open; the function it returns stops. */
  follow(session: QualitySession, port: QualityPort | undefined, timer: QualityTimer = BROWSER_TIMER): () => void {
    if (session.sessionId !== this.#session) this.#restart(session.sessionId);
    const feed = session.tunnel.quality;
    this.#feed = feed;
    this.way = session.tunnel.way;
    const stopFeed = feed?.listen((numbers, second) => {
      this.#heard(numbers, second);
    });
    let current = true;
    const ask = (asked: QualityPort) => {
      void asked.route(session.sessionId).then((route) => {
        if (!current) return;
        this.route = this.way?.kind === 'direct' ? withoutPath(route) : route;
        if (route?.deviceId !== undefined && !this.#presetAsked) this.#askPreset(asked, route.deviceId);
      });
    };
    let stopAsking: (() => void) | undefined;
    if (port !== undefined) {
      ask(port);
      stopAsking = timer.every(ROUTE_EVERY_MS, () => {
        ask(port);
      });
    }
    return () => {
      current = false;
      this.#feed = undefined;
      stopFeed?.();
      stopAsking?.();
    };
  }

  #askPreset(port: QualityPort, deviceId: string): void {
    this.#presetAsked = true;
    const session = this.#session;
    void port.preset(deviceId).then((preset) => {
      if (session === this.#session && preset === 'LOW') this.atLow = true;
    });
  }

  #restart(sessionId: string): void {
    this.#session = sessionId;
    this.numbers = UNKNOWN_QUALITY;
    this.route = undefined;
    this.way = undefined;
    this.#unstable = undefined;
    this.#relayedClosed = false;
    this.#watch = new UnstableWatch();
    this.atLow = false;
    this.#presetAsked = false;
  }

  #heard(numbers: QualityNumbers, second: SecondReport): void {
    this.numbers = numbers;
    if (this.#watch.heard(second)) this.#unstable = unstableNotice(this.atLow, this.route, this.lowOffered);
  }
}
