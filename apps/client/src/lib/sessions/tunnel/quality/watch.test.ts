// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { installBlankCanvas } from '../fake/canvas.fixture';
import { decodeInstructions, encodeInstruction, FAKE_TUNNEL_SOCKET, FakeTunnelSocket } from '../fake/socket.fixture';
import { openTunnel, type SessionTunnel } from '../guacamole/tunnel';

const tunnels: SessionTunnel[] = [];
let restoreCanvas: () => void = () => undefined;

beforeEach(() => {
  vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout', 'setInterval', 'clearInterval', 'Date'] });
  vi.setSystemTime(1_730_700_000_000);
  FakeTunnelSocket.reset();
  restoreCanvas = installBlankCanvas();
});

afterEach(() => {
  for (const tunnel of tunnels.splice(0)) tunnel.close();
  restoreCanvas();
  vi.useRealTimers();
});

function open(): { tunnel: SessionTunnel; socket: FakeTunnelSocket } {
  const opening = openTunnel({ waking: false, origin: 'https://hub.anima.ing', ticket: { tunnelPath: '/tunnel', token: 'token' }, WebSocket: FAKE_TUNNEL_SOCKET });
  if (!opening.ok) throw new Error(opening.error.message);
  tunnels.push(opening.value);
  const socket = FakeTunnelSocket.latest();
  socket.open();
  return { tunnel: opening.value, socket };
}

/** The internal `quality` reports that the client sent, without their empty opcode. */
function reports(socket: FakeTunnelSocket): string[][] {
  return socket.sent.flatMap(decodeInstructions).filter(([opcode, name]) => opcode === '' && name === 'quality').map(([, ...rest]) => rest);
}

/** The pings that the client sent, as the hub answers them: the same instruction. */
function pings(socket: FakeTunnelSocket): string[] {
  return socket.sent.filter((frame) => decodeInstructions(frame).some(([opcode, name]) => opcode === '' && name === 'ping'));
}

describe('the quality report of the client (RA-067, K4 Section 4)', () => {
  it('K4 §4: once each second the client reports its round trip, frames, dropped frames and bytes to the hub', () => {
    const { tunnel, socket } = open();
    vi.advanceTimersByTime(500);
    const ping = pings(socket).at(-1);
    if (ping === undefined) throw new Error('the library pings each 500 ms');
    vi.advanceTimersByTime(40);
    socket.receive(ping);
    socket.sync(1);
    vi.advanceTimersByTime(460);
    const [report] = reports(socket);
    expect(report?.slice(0, 4)).toEqual(['quality', '40', '1', '0']);
    expect(Number(report?.[4])).toBeGreaterThan(ping.length);
    expect(tunnel.quality?.numbers()).toMatchObject({ hubRoundTripMs: 40, framesPerSecond: 1, droppedFramesPerSecond: 0 });
  });

  it('K4 §4: a second with no ping answer sends an empty round trip', () => {
    const { socket } = open();
    vi.advanceTimersByTime(1000);
    expect(reports(socket)[0]?.slice(0, 2)).toEqual(['quality', '']);
  });

  it("RA-067: Anima's gateway's lag gives its two numbers and goes no further", () => {
    const { tunnel, socket } = open();
    const heard: string[] = [];
    tunnel.client.onname = (name) => {
      heard.push(name);
    };
    socket.receive(encodeInstruction('lag', 40, 5));
    socket.receive(encodeInstruction('name', 'desk'));
    expect(tunnel.quality?.numbers()).toMatchObject({ gatewayRoundTripMs: 40, processingLagMs: 5 });
    expect(heard).toEqual(['desk']);
  });

  it('RA-067: each listener hears the numbers of each closed second until it stops', () => {
    const { tunnel } = open();
    const seconds: number[] = [];
    const stop = tunnel.quality?.listen((_, second) => seconds.push(second.frames));
    vi.advanceTimersByTime(2000);
    stop?.();
    vi.advanceTimersByTime(1000);
    expect(seconds).toEqual([0, 0]);
  });

  it('RA-069: a switch of the preset goes to the hub as `preset` with its name', () => {
    const { tunnel, socket } = open();
    tunnel.quality?.preset('low');
    expect(socket.sent.flatMap(decodeInstructions)).toContainEqual(['preset', 'low']);
    tunnel.close();
    const sent = socket.sent.length;
    tunnel.quality?.preset('sharp');
    expect(socket.sent).toHaveLength(sent);
  });

  it('RA-067: a closed tunnel sends no more reports', () => {
    const { tunnel, socket } = open();
    tunnel.close();
    const sent = reports(socket).length;
    vi.advanceTimersByTime(3000);
    expect(reports(socket)).toHaveLength(sent);
  });
});
