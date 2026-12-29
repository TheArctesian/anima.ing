// The numbers of RA-067 that this client measures of its open Guacamole tunnel, one second at a time. Pure: the
// caller gives each time. The numbers hold no session content (RA-008).

/** The numbers of RA-067 that the client knows; `undefined` is Unknown. A copy of them can go in "Copy details". */
export interface QualityNumbers {
  /** From this client: the mean round trip of the tunnel's `ping` to the hub in the last whole second. */
  readonly hubRoundTripMs: number | undefined;
  /** From Anima's gateway (`lag`, K4 Section 4): its frames to this client and back; guacd gives none. */
  readonly gatewayRoundTripMs: number | undefined;
  /** From Anima's gateway: how long this client takes to draw a frame, over the round trip. */
  readonly processingLagMs: number | undefined;
  /** From this client: the frames it drew in the last whole second. */
  readonly framesPerSecond: number | undefined;
  /** From this client: the frames of that second that a newer frame replaced before the screen showed them. */
  readonly droppedFramesPerSecond: number | undefined;
  /** From this client: the characters of the hub's messages in that second (bytes, for the ASCII of the protocol). */
  readonly bytesPerSecond: number | undefined;
}

export const UNKNOWN_QUALITY: QualityNumbers = {
  hubRoundTripMs: undefined,
  gatewayRoundTripMs: undefined,
  processingLagMs: undefined,
  framesPerSecond: undefined,
  droppedFramesPerSecond: undefined,
  bytesPerSecond: undefined,
};

/** One closed second, as the internal `quality` instruction gives it to the hub (K4 Section 4). */
export interface SecondReport {
  readonly hubRoundTripMs: number | undefined;
  readonly frames: number;
  readonly dropped: number;
  readonly bytes: number;
}

/** The largest number that K4 lets one argument of the report hold (9 digits). */
const LARGEST = 999_999_999;
/** A ping answer older than this is not a round trip of this tunnel. */
const LONGEST_ROUND_TRIP_MS = 600_000;
const PING_ANSWER = /^0\.,4\.ping,(\d{1,15})\.(\d{1,15});$/u;
const LAG_NUMBER = /^\d{1,9}$/u;

/** The time in the hub's answer to the library's internal `0.,4.ping,<ms>;`; `undefined` for any other message. */
export function pingSentAt(message: string): number | undefined {
  const match = PING_ANSWER.exec(message);
  if (match === null) return undefined;
  const [, length, digits] = match;
  return Number(length) === digits?.length ? Number(digits) : undefined;
}

/** The round trip and the processing lag of a well-formed `lag`; `undefined` for any other arguments. */
export function gatewayLag(args: readonly string[]): readonly [number, number] | undefined {
  const [roundTrip, processing, ...more] = args;
  if (roundTrip === undefined || processing === undefined || more.length > 0) return undefined;
  if (!LAG_NUMBER.test(roundTrip) || !LAG_NUMBER.test(processing)) return undefined;
  return [Number(roundTrip), Number(processing)];
}

function capped(value: number): number {
  return Math.min(LARGEST, Math.max(0, Math.round(value)));
}

export class QualityMeter {
  #roundTrips: number[] = [];
  #frames = 0;
  #dropped = 0;
  #bytes = 0;
  /** Frames drawn since the screen last showed one. */
  #unshown = 0;
  #painted = false;
  #numbers: QualityNumbers = UNKNOWN_QUALITY;

  get numbers(): QualityNumbers {
    return this.#numbers;
  }

  /** The hub answered the ping sent at `sentAt`; `now` is on the same clock. */
  answered(sentAt: number, now: number): void {
    const roundTrip = now - sentAt;
    if (roundTrip >= 0 && roundTrip <= LONGEST_ROUND_TRIP_MS) this.#roundTrips.push(roundTrip);
  }

  received(characters: number): void {
    this.#bytes += characters;
  }

  /** Anima's gateway gave its `lag`; it shows at once. */
  lagged(roundTripMs: number, processingMs: number): void {
    this.#numbers = { ...this.#numbers, gatewayRoundTripMs: roundTripMs, processingLagMs: processingMs };
  }

  drew(): void {
    this.#frames += 1;
    this.#unshown += 1;
  }

  /** The screen showed a picture: each frame drawn since the last one but the newest was not seen. */
  painted(): void {
    if (this.#unshown > 1) this.#dropped += this.#unshown - 1;
    this.#unshown = 0;
    this.#painted = true;
  }

  /** Ends the second. A second with no picture on screen (a hidden tab) counts no frame as dropped. */
  close(): SecondReport {
    if (!this.#painted) this.#unshown = 0;
    const trips = this.#roundTrips;
    const report: SecondReport = {
      hubRoundTripMs: trips.length === 0 ? undefined : capped(trips.reduce((sum, trip) => sum + trip, 0) / trips.length),
      frames: capped(this.#frames),
      dropped: capped(this.#dropped),
      bytes: capped(this.#bytes),
    };
    this.#numbers = {
      ...this.#numbers,
      hubRoundTripMs: report.hubRoundTripMs ?? this.#numbers.hubRoundTripMs,
      framesPerSecond: report.frames,
      droppedFramesPerSecond: report.dropped,
      bytesPerSecond: report.bytes,
    };
    this.#roundTrips = [];
    this.#frames = 0;
    this.#dropped = 0;
    this.#bytes = 0;
    this.#painted = false;
    return report;
  }
}
