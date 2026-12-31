// The real session tunnel on the newest fake socket, which the hub has opened.
import { openTunnel, type SessionTunnel, type TunnelOptions } from '../guacamole/tunnel';
import { FAKE_TUNNEL_SOCKET, FakeTunnelSocket } from './socket.fixture';

const opened: SessionTunnel[] = [];

export function openedTunnel(options: Partial<TunnelOptions> = {}) {
  const opening = openTunnel({
    waking: false,
    origin: 'https://hub.anima.ing',
    ticket: { tunnelPath: '/tunnel', token: 'token' },
    WebSocket: FAKE_TUNNEL_SOCKET,
    ...options,
  });
  if (!opening.ok) throw new Error(opening.error.message);
  opened.push(opening.value);
  const socket = FakeTunnelSocket.latest();
  socket.open();
  return { tunnel: opening.value, socket };
}

export function closeOpenedTunnels(): void {
  for (const tunnel of opened.splice(0)) tunnel.close();
}
