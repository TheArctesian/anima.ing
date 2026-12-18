import type { Stop } from './stops';

/** No keyboard or pointer input for this long makes the window idle (UPD-003, R-895). */
export const IDLE_AFTER_MS = 15 * 60 * 1000;

/** What the idle rule reads, at one moment. */
export interface IdleFacts {
  /** The time of the last keyboard or pointer input in the window. */
  readonly lastInputAt: number;
  /** The window is hidden or minimised. */
  readonly hidden: boolean;
  /** A text field of the client holds text that the person typed and did not save. */
  readonly unsavedText: boolean;
  /** What the restart stops (UPD-013). */
  readonly stops: readonly Stop[];
  /** This computer runs the hub, which stops for the restart (ROL-020); it does not block the restart. */
  readonly hubHere: boolean;
}

/**
 * Whether the app may restart by itself into a downloaded update (UPD-003): the person is away (no input for
 * {@link IDLE_AFTER_MS}, or the window is out of sight), the restart stops nothing (UPD-013) and no typed text is
 * lost. A clock that went back is not time away.
 */
export function isIdle(facts: IdleFacts, now: number): boolean {
  const away = facts.hidden || now - facts.lastInputAt >= IDLE_AFTER_MS;
  return away && facts.stops.length === 0 && !facts.unsavedText;
}
