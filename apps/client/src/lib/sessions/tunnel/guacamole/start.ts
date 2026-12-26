import type { SessionsApi } from '../../api';
import type { SessionHub } from '../../direct/way';
import { startWith, type RemoteTarget, type Started, type StartResult } from '../start';
import { videoDecoder } from '../video/support';
import { openTunnel, type SessionTunnel, type TunnelOptions } from './tunnel';

export type StartedTunnel = Started<SessionTunnel>;

export type TunnelSetup = Omit<TunnelOptions, 'ticket' | 'waking' | 'videoDecoder' | 'origin' | 'way'>;

/** RDP and VNC only; no SSH session uses it (R-062). Each start finds its own way to the device (DRS-008). */
export async function startTunnel(
  api: Pick<SessionsApi, 'startSession' | 'endSession'>,
  target: RemoteTarget,
  setup: TunnelSetup & SessionHub,
): Promise<StartResult<SessionTunnel>> {
  // Before the ticket, which is good for a short time only.
  const decoder = await videoDecoder();
  const { findRoute, ...options } = setup;
  return startWith(api, target, async (ticket) => {
    const route = await findRoute?.(target.deviceId, ticket.sessionId);
    return openTunnel({ ...options, ...route, ticket, waking: ticket.wakeSent, videoDecoder: decoder });
  });
}
