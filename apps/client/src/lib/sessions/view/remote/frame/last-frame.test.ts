// @vitest-environment jsdom
import { flushSync } from 'svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { installBlankCanvas } from '../../../tunnel/fake/canvas.fixture';
import { FakeTunnelSocket } from '../../../tunnel/fake/socket.fixture';
import { installBrowserFakes, settle } from '../../view.fixture.svelte';
import { connectRemote, remoteFlags, showRemote } from '../remote.fixture.svelte';
import { lastFrame } from './frame';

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
  vi.restoreAllMocks();
  vi.useRealTimers();
});

function show() {
  const view = showRemote('VNC');
  cleanups.push(view.close);
  return view;
}

const pictureOf = (target: HTMLElement) => target.querySelector('[data-last-frame] canvas');
const cardOf = (target: HTMLElement) => target.querySelector('.ended.over');
const reconnectOf = (target: HTMLElement) => [...target.querySelectorAll('button')].find((button) => button.textContent.includes('Reconnect'));

/** The gateway draws a picture: the display takes a size, and the first `sync` makes the session ready. */
async function drawnSession(target: HTMLElement) {
  const socket = await connectRemote();
  socket.instruction('size', 0, 800, 600);
  socket.sync();
  flushSync();
  expect(target.querySelector('[data-display]')).not.toBeNull();
  return socket;
}

describe('RA-088: the last picture under the end panel', () => {
  it('a session that drew a picture keeps it, dimmed, with the reason and Reconnect on a card over it', async () => {
    const { target } = show();
    const socket = await drawnSession(target);
    socket.closeWith(1006);
    await settle();
    expect(target.querySelector('[data-display]')).toBeNull();
    expect(pictureOf(target)).not.toBeNull();
    expect(cardOf(target)?.querySelector('[data-reason]')?.textContent).toBe('Connection to the hub lost.');
    expect(cardOf(target)?.contains(reconnectOf(target) ?? null)).toBe(true);
  });

  it('a session that drew nothing shows the plain end panel, with no picture and no card', async () => {
    const { target } = show();
    FakeTunnelSocket.reset();
    const socket = await connectRemote();
    socket.closeWith(1006);
    await settle();
    expect(pictureOf(target)).toBeNull();
    expect(cardOf(target)).toBeNull();
    expect(reconnectOf(target)).toBeDefined();
  });

  it('the picture stays under the steps of Reconnect, and the new picture replaces it', async () => {
    const { target } = show();
    (await drawnSession(target)).closeWith(1006);
    await settle();
    reconnectOf(target)?.click();
    await settle();
    expect(pictureOf(target)).not.toBeNull();
    const fresh = FakeTunnelSocket.latest();
    fresh.open();
    fresh.instruction('size', 0, 800, 600);
    fresh.sync();
    flushSync();
    expect(pictureOf(target)).toBeNull();
    expect(target.querySelector('[data-last-frame]')).toBeNull();
  });
});

describe('lastFrame', () => {
  const canvas = document.createElement('canvas');
  const display = (width: number, height: number, flatten: () => HTMLCanvasElement = () => canvas) => ({
    getWidth: () => width,
    getHeight: () => height,
    flatten,
  });

  it('takes the picture of a display that has a size', () => {
    expect(lastFrame(display(800, 600))).toBe(canvas);
  });

  it('takes nothing from a display with no size, or one that cannot be drawn', () => {
    expect(lastFrame(display(0, 600))).toBeUndefined();
    expect(lastFrame(display(800, 0))).toBeUndefined();
    expect(
      lastFrame(
        display(800, 600, () => {
          throw new Error('no canvas');
        }),
      ),
    ).toBeUndefined();
  });
});
