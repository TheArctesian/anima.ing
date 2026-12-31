import type { SessionsApi } from '../../api';
import { startWith, type RemoteTarget, type Started, type StartResult } from '../start';
import { videoDecoder } from '../video/support';
import { openTunnel, type SessionTunnel, type TunnelOptions } from './tunnel';

export type StartedTunnel = Started<SessionTunnel>;

export type TunnelSetup = Omit<TunnelOptions, 'ticket' | 'waking' | 'videoDecoder'>;

/** RDP and VNC only; no SSH session uses it (R-062). */
export async function startTunnel(
  api: Pick<SessionsApi, 'startSession' | 'endSession'>,
  target: RemoteTarget,
  setup: TunnelSetup,
): Promise<StartResult<SessionTunnel>> {
  // Before the ticket, which is good for a short time only.
  const decoder = await videoDecoder();
  return startWith(api, target, (ticket) => openTunnel({ ...setup, ticket, waking: ticket.wakeSent, videoDecoder: decoder }));
}
