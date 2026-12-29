// @vitest-environment jsdom
import { flushSync } from 'svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { installBlankCanvas } from '../../tunnel/fake/canvas.fixture';
import { FakeTunnelSocket } from '../../tunnel/fake/socket.fixture';
import { comparable } from '$lib/hosted/this-computer';
import { FakeResizeObserver, installBrowserFakes, settle } from '../view.fixture.svelte';
import { remoteFlags, showRemote } from '../remote/remote.fixture.svelte';
import { isThisComputer, showsOwnScreen, type OwnScreenParts, type ThisComputer } from './own-screen';

const VPN = '100.64.0.7';
const LAN = '192.168.1.20';
const computer = (more: Partial<ThisComputer> = {}): ThisComputer => ({ here: comparable(VPN), addresses: [], localHub: false, ...more });

describe('TRL-008: which device is this computer', () => {
  it.each([
    [{ host: VPN }, true],
    [{ host: 'desk.lan', ip: VPN }, true],
    [{ host: 'desk.lan', ip: `::ffff:${VPN}` }, true],
    [{ host: '100.64.0.8', ip: LAN }, false],
    [{ host: 'desk.lan', ip: null }, false],
    [{ host: 'desk.lan', ip: '' }, false],
  ])('device %o is this computer: %s', (device, own) => {
    expect(isThisComputer(device, computer())).toBe(own);
  });

  it('a shell that does not know this computer finds no device', () => {
    expect(isThisComputer({ host: VPN }, computer({ here: null }))).toBe(false);
  });
});

describe('TRL-033: the addresses of the interfaces of this computer', () => {
  const lan = computer({ here: null, addresses: [LAN, 'fe80::20', '127.0.0.1', '::1'] });

  it.each([
    [{ host: LAN }, true],
    [{ host: 'desk.lan', ip: LAN }, true],
    [{ host: '[FE80:0:0:0:0:0:0:20]' }, true],
    [{ host: `::ffff:${LAN}` }, true],
    [{ host: '::ffff:c0a8:114' }, true],
    [{ host: '192.168.1.21' }, false],
    [{ host: 'desk.lan' }, false],
  ])('device %o is this computer: %s', (device, own) => {
    expect(isThisComputer(device, lan)).toBe(own);
  });

  it.each(['127.0.0.1', '127.1.2.3', 'localhost', 'LOCALHOST', '::1', '[::1]', '::ffff:127.0.0.1'])(
    '%s is this computer on a hub of this computer only',
    (host) => {
      expect(isThisComputer({ host }, computer({ here: null, localHub: true }))).toBe(true);
      expect(isThisComputer({ host }, lan)).toBe(false);
    },
  );

  it('a read of this computer that fails gives nothing, and the other read still decides', async () => {
    const parts = (more: Partial<OwnScreenParts>): OwnScreenParts => ({
      here: () => Promise.resolve(null),
      addresses: () => Promise.resolve([]),
      localHub: false,
      device: () => Promise.resolve({ host: LAN }),
      ...more,
    });
    const failed = () => Promise.reject(new Error('no shell'));
    await expect(showsOwnScreen(parts({ here: failed, addresses: () => Promise.resolve([LAN]) }), 'device-1')).resolves.toBe(true);
    await expect(showsOwnScreen(parts({ here: () => Promise.resolve(LAN), addresses: failed }), 'device-1')).resolves.toBe(true);
    await expect(showsOwnScreen(parts({ here: failed, addresses: failed }), 'device-1')).resolves.toBe(false);
    await expect(showsOwnScreen(parts({ addresses: () => Promise.resolve([LAN]), device: failed }), 'device-1')).resolves.toBe(false);
    await expect(showsOwnScreen(parts({ addresses: () => Promise.resolve([LAN]), device: () => Promise.resolve(null) }), 'device-1')).resolves.toBe(false);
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
