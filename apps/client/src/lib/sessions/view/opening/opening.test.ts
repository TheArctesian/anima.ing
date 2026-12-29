// @vitest-environment jsdom
import { flushSync } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installBlankCanvas } from '../../tunnel/fake/canvas.fixture';
import { FakeTunnelSocket } from '../../tunnel/fake/socket.fixture';
import { FakeResizeObserver, installBrowserFakes, settle } from '../view.fixture.svelte';
import { remoteFlags, showRemote } from '../remote/remote.fixture.svelte';
import { NO_PICTURE_MS, SLOW_STAGE_MS } from './waits';

let cleanups: (() => unknown)[] = [];

beforeEach(() => {
  vi.useFakeTimers();
  FakeTunnelSocket.reset();
  remoteFlags.visible = true;
  remoteFlags.focused = true;
  cleanups = [installBlankCanvas(), installBrowserFakes()];
});

afterEach(async () => {
  for (const cleanup of cleanups.reverse()) await cleanup();
  document.body.innerHTML = '';
  vi.useRealTimers();
});

function show(...args: Parameters<typeof showRemote>) {
  const view = showRemote(...args);
  cleanups.push(view.close);
  return view;
}

const caption = (target: HTMLElement) => target.querySelector('[role="status"]')?.textContent ?? '';

/** A gateway that is up but sends no picture still sends `nop`, so the tunnel's own 15 s receive limit does not end it. */
async function aliveFor(socket: FakeTunnelSocket, ms: number): Promise<void> {
  for (let left = ms; left > 0; left -= 1000) {
    socket.instruction('nop');
    await vi.advanceTimersByTimeAsync(Math.min(1000, left));
  }
}

it('TRL-006: after 4 s at a stage the line says which stage the opening waits for', async () => {
  const { answers, target } = show('RDP');
  answers.wakeSent = true;
  FakeResizeObserver.resize(800, 600);
  await settle();
  await vi.advanceTimersByTimeAsync(SLOW_STAGE_MS - 1);
  expect(target.textContent).not.toContain('Still waking desk');
  await vi.advanceTimersByTimeAsync(1);
  expect(target.textContent).toContain('Still waking desk');

  FakeTunnelSocket.latest().open();
  await settle();
  expect(target.textContent).not.toContain('Still');
  await vi.advanceTimersByTimeAsync(SLOW_STAGE_MS);
  expect(target.textContent).toContain('Still waiting for the first picture');
  expect(caption(target)).not.toBe('');
});

it('TRL-006: 15 s after the gateway is ready with no picture the tab offers Reconnect, which opens a new session', async () => {
  const { calls, target } = show('RDP');
  FakeResizeObserver.resize(800, 600);
  await settle();
  const first = FakeTunnelSocket.latest();
  first.open();
  await settle();
  await aliveFor(first, NO_PICTURE_MS - 1);
  expect(target.querySelector('[data-no-picture]')).toBeNull();
  await aliveFor(first, 1);
  const offer = target.querySelector('[data-no-picture]');
  expect(offer?.textContent).toContain('no picture came from desk');

  offer?.querySelector('button')?.click();
  flushSync();
  await settle();
  expect(calls.endSession).toEqual(['session-1']);
  expect(calls.startSession).toHaveLength(2);
  const second = FakeTunnelSocket.latest();
  expect(second).not.toBe(first);
  expect(target.querySelector('[data-no-picture]')).toBeNull();
  second.open();
  second.sync();
  await settle();
  expect(target.querySelector('[data-no-picture]')).toBeNull();
});

it('TRL-006: a picture before 15 s offers nothing', async () => {
  const { target } = show('VNC');
  FakeResizeObserver.resize(800, 600);
  await settle();
  const socket = FakeTunnelSocket.latest();
  socket.open();
  await aliveFor(socket, NO_PICTURE_MS - 1000);
  socket.sync();
  await settle();
  await aliveFor(socket, NO_PICTURE_MS * 2);
  expect(target.querySelector('[data-no-picture]')).toBeNull();
  expect(target.textContent).not.toContain('Still');
});
