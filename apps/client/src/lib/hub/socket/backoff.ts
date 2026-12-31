/** The waits of a back-off, in ms: retry n waits `steps[n]`, and each retry after the steps waits `steady`. */
export interface Backoff {
  readonly steps: readonly number[];
  readonly steady: number;
  /** The part of each wait that is random, to each side: 0.2 waits from 80 % to 120 % of the step. */
  readonly jitter: number;
}

/**
 * The one back-off of the client: the hub socket and the reconnect of a session use it (RA-054). `retry` counts
 * from 0, and `random` is in [0, 1), so 0.5 gives the step itself.
 */
export function backoffDelay(backoff: Backoff, retry: number, random: number): number {
  const step = backoff.steps[Math.max(0, retry)] ?? backoff.steady;
  return Math.round(step * (1 - backoff.jitter + 2 * backoff.jitter * random));
}
