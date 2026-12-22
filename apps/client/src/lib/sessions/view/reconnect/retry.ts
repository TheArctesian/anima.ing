import type { Backoff, HubError } from '$lib/hub/hub';
import type { SessionEnding, SessionEndReason } from '../../ending';
import type { TunnelRefusal } from '../../tunnel/state';

/**
 * Why a start was refused before its tunnel opened: the hub's code, `SESSION_LIMIT` for the CONFLICT of the session
 * limit (K4 Section 1), or the client's own problem.
 */
export type StartRefusal = HubError['code'] | 'SESSION_LIMIT' | TunnelRefusal['problem'];

/** The refusal of a start that the hub gave. */
export function startRefusal(error: HubError): StartRefusal {
  return error.code === 'CONFLICT' && error.reason === 'SESSION_LIMIT' ? 'SESSION_LIMIT' : error.code;
}

/**
 * The tries after one drop go on for this much time in which a try can start; then the Reconnect button of RA-007
 * (RA-054). A restart of Windows or macOS takes longer than the steps of the back-off.
 */
export const TRY_WINDOW_MS = 120_000;

/** The waits between the tries: the steps of TailRemote, then each 5 s, with the jitter of RA-054. */
export const RECONNECT_BACKOFF: Backoff = { steps: [250, 500, 1000, 2000, 3500, 5000], steady: 5000, jitter: 0.2 };

/** The first try waits this long after the drop, as TailRemote waits after its state "disconnected". */
export const SETTLE_MS = 1500;

/** The ends that the hub gives to a session that a new try can open again (RA-054). */
const RETRYABLE_REASONS: ReadonlySet<SessionEndReason> = new Set(['TIMEOUT', 'HUB_SHUTDOWN', 'GATEWAY_ERROR']);

/**
 * Refusals of a try that a later try can pass: no answer, a hub that cannot start a session now, and the session
 * limit of RA-036 while the dropped session is still live. Each other CONFLICT stops the tries, so that a certificate
 * or a host key that is not accepted is asked at once (R-911, OD-TRL1). A refused token (UNAUTHENTICATED, "Sign in
 * again") and each other refusal stop the tries too. An older hub gives the session limit no reason: the person
 * presses Reconnect.
 */
const RETRYABLE_REFUSALS: ReadonlySet<StartRefusal> = new Set(['unreachable', 'UNAVAILABLE', 'SESSION_LIMIT']);

/**
 * Whether a new try may follow this end (RA-054). An end with no reason is a connection to the hub that was lost,
 * or a tunnel that did not open: both can pass on a later try. The reasons and the refusals decide each other end.
 */
export function canRetry(ending: SessionEnding, refusal: StartRefusal | undefined): boolean {
  if (refusal !== undefined) return RETRYABLE_REFUSALS.has(refusal);
  return ending.reason === undefined || RETRYABLE_REASONS.has(ending.reason);
}
