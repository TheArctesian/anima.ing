// @vitest-environment jsdom
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installBlankCanvas } from '../fake/canvas.fixture';
import { closeOpenedTunnels, openedTunnel } from '../fake/open.fixture';
import { FakeTunnelSocket } from '../fake/socket.fixture';
import Guacamole from '../vendor/guacamole.js';
import { DRAIN_CHECK_MS } from './moves';

let restoreCanvas: () => void = () => undefined;

beforeEach(() => {
  vi.useFakeTimers();
  FakeTunnelSocket.reset();
  restoreCanvas = installBlankCanvas();
});

afterEach(() => {
  closeOpenedTunnels();
  restoreCanvas();
  vi.useRealTimers();
});

function opened() {
  const { tunnel, socket } = openedTunnel();
  socket.sync();
  return { client: tunnel.client, socket };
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
