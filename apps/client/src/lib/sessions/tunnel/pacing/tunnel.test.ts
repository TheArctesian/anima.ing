// @vitest-environment jsdom
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installBlankCanvas } from '../fake/canvas.fixture';
import { FAKE_TUNNEL_SOCKET, FakeTunnelSocket } from '../fake/socket.fixture';
import { openTunnel, type SessionTunnel } from '../guacamole/tunnel';
import Guacamole from '../vendor/guacamole.js';
import { DRAIN_CHECK_MS } from './moves';

let restoreCanvas: () => void = () => undefined;
const tunnels: SessionTunnel[] = [];

beforeEach(() => {
  vi.useFakeTimers();
  FakeTunnelSocket.reset();
  restoreCanvas = installBlankCanvas();
});

afterEach(() => {
  for (const tunnel of tunnels.splice(0)) tunnel.close();
  restoreCanvas();
  vi.useRealTimers();
});

function opened() {
  const opening = openTunnel({
    waking: false,
    origin: 'https://hub.anima.ing',
    ticket: { tunnelPath: '/tunnel', token: 'TOKEN' },
    onchange: () => undefined,
    onend: () => undefined,
    WebSocket: FAKE_TUNNEL_SOCKET,
  });
  if (!opening.ok) throw new Error(opening.error.message);
  tunnels.push(opening.value);
  const socket = FakeTunnelSocket.latest();
  socket.open();
  socket.sync();
  return { client: opening.value.client, socket };
}

const mouseState = (x: number, y: number, left: boolean) => new Guacamole.Mouse.State({ x, y, left });
const mouse = (socket: FakeTunnelSocket) => socket.sentInstructions().filter(([opcode]) => opcode === 'mouse');

it('TRL-007: on the real tunnel, the moves wait for the socket to empty, and a click goes at once after the newest move', async () => {
  const { client, socket } = opened();
  socket.bufferedAmount = 64_000;
  for (let x = 1; x <= 20; x += 1) client.sendMouseState(mouseState(x, 5, false), true);
  expect(mouse(socket)).toEqual([]);
  client.sendMouseState(mouseState(20, 5, true), true);
  expect(mouse(socket)).toEqual([
    ['mouse', '20', '5', '0'],
    ['mouse', '20', '5', '1'],
  ]);
  socket.bufferedAmount = 0;
  await vi.advanceTimersByTimeAsync(DRAIN_CHECK_MS * 4);
  expect(mouse(socket)).toHaveLength(2);
});
