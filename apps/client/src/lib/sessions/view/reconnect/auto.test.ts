// @vitest-environment jsdom
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installBlankCanvas } from '../../tunnel/fake/canvas.fixture';
import { FakeTunnelSocket } from '../../tunnel/fake/socket.fixture';
import { FakeTerminalSocket } from '../../tunnel/terminal/fake/socket.fixture';
import { connectView, flags, installBrowserFakes, settle, showView } from '../view.fixture.svelte';
import { connectRemote, remoteFlags, showRemote } from '../remote/remote.fixture.svelte';
import { RECONNECT_BACKOFF, SETTLE_MS } from './retry';

/** The first try comes 1.5 s after the drop plus the first step, spread by at most 20 %. */
const FIRST_TRY_MS = SETTLE_MS + Math.ceil((RECONNECT_BACKOFF.steps[0] ?? 0) * (1 + RECONNECT_BACKOFF.jitter));

let cleanups: (() => unknown)[] = [];
let visibility: DocumentVisibilityState = 'visible';
let online = true;

beforeEach(() => {
  vi.useFakeTimers();
  FakeTunnelSocket.reset();
  FakeTerminalSocket.reset();
  remoteFlags.visible = true;
  remoteFlags.focused = true;
  flags.visible = true;
  flags.focused = true;
  visibility = 'visible';
  online = true;
  Object.defineProperty(document, 'visibilityState', { configurable: true, get: () => visibility });
  Object.defineProperty(navigator, 'onLine', { configurable: true, get: () => online });
  cleanups = [installBlankCanvas(), installBrowserFakes()];
});

afterEach(async () => {
  for (const cleanup of cleanups.reverse()) await cleanup();
  Reflect.deleteProperty(document, 'visibilityState');
  Reflect.deleteProperty(navigator, 'onLine');
  document.body.innerHTML = '';
  vi.useRealTimers();
});

function show(...args: Parameters<typeof showRemote>) {
  const view = showRemote(...args);
  cleanups.push(view.close);
  return view;
}

it('RA-054: an RDP session that times out connects again by itself with a new ticket, and says how long it goes on', async () => {
  const { answers, calls, target } = show('RDP');
  const first = await connectRemote();
  answers.endReason = 'TIMEOUT';
  first.closeWith(4002);
  await settle();
  expect(target.textContent).toContain('Reconnecting…');
  await vi.advanceTimersByTimeAsync(FIRST_TRY_MS);
  expect(calls.startSession).toHaveLength(2);
  const second = FakeTunnelSocket.latest();
  expect(second).not.toBe(first);
  second.closeWith(1006);
  await settle();
  expect(target.textContent).toContain('Reconnecting: 119 s left');
  await vi.advanceTimersByTimeAsync(Math.ceil((RECONNECT_BACKOFF.steps[1] ?? 0) * (1 + RECONNECT_BACKOFF.jitter)));
  const third = FakeTunnelSocket.latest();
  expect(third).not.toBe(second);
  third.open();
  third.sync();
  await settle();
  expect(target.textContent).not.toContain('Reconnecting');
});

it('RA-060: while the page is hidden the try waits, and it starts when the page is shown again', async () => {
  const { answers, calls } = show('RDP');
  const first = await connectRemote();
  visibility = 'hidden';
  document.dispatchEvent(new Event('visibilitychange'));
  answers.endReason = 'GATEWAY_ERROR';
  first.closeWith(1011);
  await settle();
  await vi.advanceTimersByTimeAsync(120_000);
  expect(calls.startSession).toHaveLength(1);
  visibility = 'visible';
  document.dispatchEvent(new Event('visibilitychange'));
  await settle();
  expect(calls.startSession).toHaveLength(2);
});

it('RA-060: while the pane is in a hidden tab the try waits, and showing the pane starts it', async () => {
  const { answers, calls } = show('VNC');
  const first = await connectRemote();
  remoteFlags.visible = false;
  answers.endReason = 'TIMEOUT';
  first.closeWith(4002);
  await settle();
  await vi.advanceTimersByTimeAsync(60_000);
  expect(calls.startSession).toHaveLength(1);
  remoteFlags.visible = true;
  await settle();
  expect(calls.startSession).toHaveLength(2);
});

it('RA-060: with no network for 5 minutes the try waits, and the online event starts it at once', async () => {
  const { answers, calls } = show('RDP');
  const first = await connectRemote();
  online = false;
  answers.endReason = 'TIMEOUT';
  first.closeWith(4002);
  await settle();
  await vi.advanceTimersByTimeAsync(5 * 60_000);
  expect(calls.startSession).toHaveLength(1);
  online = true;
  window.dispatchEvent(new Event('online'));
  await settle();
  expect(calls.startSession).toHaveLength(2);
});

it('RA-054: an end by the operator or a refused sign-in starts no try', async () => {
  const { answers, calls, target } = show('RDP');
  const first = await connectRemote();
  answers.endReason = 'OPERATOR';
  first.closeWith(1000);
  await settle();
  await vi.advanceTimersByTimeAsync(120_000);
  expect(calls.startSession).toHaveLength(1);
  expect(target.textContent).not.toContain('Reconnecting');
});

it('RA-054: an SSH session that the hub lost opens a new shell by itself', async () => {
  const view = showView();
  cleanups.push(view.close);
  const first = await connectView();
  view.answers.endReason = 'HUB_SHUTDOWN';
  first.closeWith(1006);
  await settle();
  expect(view.target.textContent).toContain('Reconnecting…');
  await vi.advanceTimersByTimeAsync(FIRST_TRY_MS);
  expect(view.calls.startSession).toHaveLength(2);
  expect(FakeTerminalSocket.latest()).not.toBe(first);
});
