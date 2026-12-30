// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { HubResult } from '$lib/hub/hub';
import type { EndedSession, SessionDisplay, SessionsApi, SessionTicket } from '../../api';
import { installBlankCanvas } from '../fake/canvas.fixture';
import { FAKE_TUNNEL_SOCKET, FakeTunnelSocket } from '../fake/socket.fixture';
import { startTunnel, type StartedTunnel } from './start';

const DISPLAY: SessionDisplay = { widthPx: 1280, heightPx: 800, dpi: 192, timezone: 'Europe/London' };
const TARGET = { deviceId: 'device-1', protocol: 'RDP', display: DISPLAY } as const;
const SETUP = { origin: 'https://hub.anima.ing', WebSocket: FAKE_TUNNEL_SOCKET };

function fakeApi() {
  const calls: { startSession: [string, string, SessionDisplay][] } = { startSession: [] };
  const api: Pick<SessionsApi, 'startSession' | 'endSession'> = {
    startSession: (deviceId, protocol, display) => {
      calls.startSession.push([deviceId, protocol, display]);
      const ticket: SessionTicket = {
        sessionId: 'session-1',
        token: `token-1-${'x'.repeat(34)}`,
        tunnelPath: '/tunnel',
        expiresAt: '2026-11-04T10:00:30Z',
        wakeSent: false,
      };
      return Promise.resolve({ ok: true, value: ticket });
    },
    endSession: () => Promise.resolve({ ok: false, error: { code: 'NOT_FOUND', message: 'No such session.' } } as HubResult<EndedSession>),
  };
  return { api, calls };
}

const started: StartedTunnel[] = [];
let restoreCanvas: () => void = () => undefined;

beforeEach(() => {
  vi.useFakeTimers();
  FakeTunnelSocket.reset();
  restoreCanvas = installBlankCanvas();
});

afterEach(() => {
  for (const { tunnel } of started.splice(0)) tunnel.close();
  restoreCanvas();
  vi.useRealTimers();
});

async function start(api: Pick<SessionsApi, 'startSession' | 'endSession'>) {
  const result = await startTunnel(api, TARGET, SETUP);
  if (result.ok) started.push(result.value);
  return result;
}

describe('start (D-3, D-5, RA-007)', () => {
  it('RA-007: a start calls startSession once for the device, protocol and display and opens the ticket', async () => {
    const { api, calls } = fakeApi();
    const result = await start(api);
    expect(calls.startSession).toEqual([['device-1', 'RDP', DISPLAY]]);
    expect(result.ok && result.value.sessionId).toBe('session-1');
    expect(FakeTunnelSocket.latest().url).toBe(`wss://hub.anima.ing/tunnel?token=token-1-${'x'.repeat(34)}`);
  });
});

describe('a start that woke the device (RA-031, K4 §1)', () => {
  it('RA-031: the started session says the hub sent a wake packet, and the opening waits the 120 s limit', async () => {
    const { api } = fakeApi();
    const waking: typeof api.startSession = async (...args) => {
      const answer = await api.startSession(...args);
      return answer.ok ? { ok: true, value: { ...answer.value, wakeSent: true } } : answer;
    };
    const result = await startTunnel({ ...api, startSession: waking }, TARGET, SETUP);
    if (!result.ok) throw new Error('not started');
    started.push(result.value);
    expect(result.value.wakeSent).toBe(true);
    vi.advanceTimersByTime(119_000);
    expect(FakeTunnelSocket.latest().closedByClient).toBeUndefined();
  });
});
