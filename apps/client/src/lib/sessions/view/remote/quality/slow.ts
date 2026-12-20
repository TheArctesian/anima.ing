// The one line that names the slow part of a session from its numbers (RA-067). Pure; the limits are Anima's own.
import type { QualityNumbers } from '../../../tunnel/quality/meter';
import type { SessionRoute } from '../../../quality/api';

/** A round trip from this limit is slow: TailRemote's warning limit for a remote display. */
export const SLOW_ROUND_TRIP_MS = 120;
/** The part of the frames' round trip that is not the hub's: the leg between the hub and its gateway. */
export const SLOW_GATEWAY_LEG_MS = 100;
export const SLOW_DRAWING_MS = 100;
export const MANY_DROPPED_FRAMES = 5;

export const NOT_MEASURED = 'Not measured yet';
export const NOTHING_SLOW = 'No part is slow';

const at = (value: number | undefined, limit: number): boolean => value !== undefined && value >= limit;

/** The first slow part from this computer to the device; one fixed line. */
export function slowPart(numbers: QualityNumbers, route: SessionRoute | undefined): string {
  const { hubRoundTripMs: hub, gatewayRoundTripMs: gateway } = numbers;
  if (hub === undefined && gateway === undefined && numbers.framesPerSecond === undefined) return NOT_MEASURED;
  if (at(hub, SLOW_ROUND_TRIP_MS)) return 'Slow network to the hub';
  if (at(route?.deviceRoundTripMs, SLOW_ROUND_TRIP_MS)) {
    return route?.path === 'RELAYED' ? 'Slow network from the hub to the device, through a relay' : 'Slow network from the hub to the device';
  }
  if (hub !== undefined && gateway !== undefined && gateway - hub >= SLOW_GATEWAY_LEG_MS) return 'Slow connection between the hub and its gateway';
  if (at(numbers.processingLagMs, SLOW_DRAWING_MS) || at(numbers.droppedFramesPerSecond, MANY_DROPPED_FRAMES)) return 'Slow drawing on this computer';
  return NOTHING_SLOW;
}
