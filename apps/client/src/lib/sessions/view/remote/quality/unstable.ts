// The "connection unstable" notice of RA-070, from the seconds of RA-067. The numbers are TailRemote's (an idea only,
// AGPL-3.0): a warm-up of 5 seconds, then 4 bad seconds in a row. TCP hides the loss of packets, so no loss is read.
import type { SecondReport } from '../../../tunnel/quality/meter';

export const WARM_UP_SECONDS = 5;
export const BAD_SECONDS_IN_A_ROW = 4;
/** A second is bad from this round trip to the hub. */
export const BAD_ROUND_TRIP_MS = 220;
/** A second is bad from this many dropped frames. */
export const BAD_DROPPED_FRAMES = 5;

export function isBad(second: SecondReport): boolean {
  return (second.hubRoundTripMs ?? 0) >= BAD_ROUND_TRIP_MS || second.dropped >= BAD_DROPPED_FRAMES;
}

/** Says yes once in its life: one watch for each session, so the notice comes at most once in a session. */
export class UnstableWatch {
  #seconds = 0;
  #inARow = 0;
  #said = false;

  /** One closed second; true only at the second that makes the connection unstable, and never again. */
  heard(second: SecondReport): boolean {
    this.#seconds += 1;
    if (this.#said || this.#seconds <= WARM_UP_SECONDS) return false;
    this.#inARow = isBad(second) ? this.#inARow + 1 : 0;
    if (this.#inARow < BAD_SECONDS_IN_A_ROW) return false;
    this.#said = true;
    return true;
  }
}
