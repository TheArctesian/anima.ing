// @vitest-environment jsdom
import { flushSync } from 'svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { installBlankCanvas } from '../../tunnel/fake/canvas.fixture';
import { FakeTunnelSocket } from '../../tunnel/fake/socket.fixture';
import { comparable } from '$lib/hosted/this-computer';
import { FakeResizeObserver, installBrowserFakes, settle } from '../view.fixture.svelte';
import { remoteFlags, showRemote } from '../remote/remote.fixture.svelte';
import { isThisComputer, showsOwnScreen } from './own-screen';

describe('TRL-008: which device is this computer', () => {
  const here = comparable('100.64.0.7');

  it.each([
    [{ host: '100.64.0.7' }, true],
    [{ host: 'desk.lan', ip: '100.64.0.7' }, true],
    [{ host: '100.64.0.8', ip: '192.168.1.20' }, false],
    [{ host: 'desk.lan', ip: null }, false],
    [{ host: 'desk.lan', ip: '' }, false],
  ])('device %o is this computer: %s', (device, own) => {
    expect(isThisComputer(device, here)).toBe(own);
  });

  it('a shell that does not know this computer finds no device', () => {
    expect(isThisComputer({ host: '100.64.0.7' }, null)).toBe(false);
  });

  it('a read that fails says "not this computer", so the session opens as before', async () => {
    const failed = { here: () => Promise.reject(new Error('no link')), device: () => Promise.resolve({ host: '100.64.0.7' }) };
    await expect(showsOwnScreen(failed, 'device-1')).resolves.toBe(false);
    const missing = { here: () => Promise.resolve(here), device: () => Promise.resolve(null) };
    await expect(showsOwnScreen(missing, 'device-1')).resolves.toBe(false);
    const own = { here: () => Promise.resolve(here), device: () => Promise.resolve({ host: '100.64.0.7' }) };
    await expect(showsOwnScreen(own, 'device-1')).resolves.toBe(true);
  });
});

describe('TRL-008: a display session to this computer asks first', () => {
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

  function show(ownScreen: (deviceId: string) => Promise<boolean>) {
    const view = showRemote('RDP', undefined, ownScreen);
    cleanups.push(view.close);
    return view;
  }

  it('connects nothing until the person chooses "Connect anyway"', async () => {
    const asked: string[] = [];
    const { calls, target } = show((deviceId) => {
      asked.push(deviceId);
      return Promise.resolve(true);
    });
    FakeResizeObserver.resize(800, 600);
    await settle();
    expect(asked).toEqual(['device-1']);
    expect(calls.startSession).toEqual([]);
    expect(target.querySelector('[data-own-screen]')?.textContent).toContain('desk is this computer');
    const button = [...target.querySelectorAll('button')].find((entry) => entry.textContent.includes('Connect anyway'));
    button?.click();
    flushSync();
    await settle();
    expect(calls.startSession).toHaveLength(1);
    expect(calls.startSession[0]?.[2]).toMatchObject({ widthPx: 800, heightPx: 600 });
    expect(target.querySelector('[data-own-screen]')).toBeNull();
  });

  it('opens a session to a different device as before', async () => {
    const { calls, target } = show(() => Promise.resolve(false));
    FakeResizeObserver.resize(800, 600);
    await settle();
    expect(calls.startSession).toHaveLength(1);
    expect(target.querySelector('[data-own-screen]')).toBeNull();
  });
});
