// @vitest-environment jsdom
import { flushSync } from 'svelte';
import { afterEach, beforeEach, expect, it } from 'vitest';
import type { Area } from '$lib/desktop/remote-display/remote-display';
import { installBlankCanvas } from '../../../tunnel/fake/canvas.fixture';
import { FAKE_TUNNEL_SOCKET, FakeTunnelSocket } from '../../../tunnel/fake/socket.fixture';
import { fakeHub } from '../../../fake/hub.fixture';
import { installBrowserFakes } from '../../view.fixture.svelte';
import { sessionStart, type RemoteStart } from '../../start';
import { connectRemote, showRemote } from '../remote.fixture.svelte';

let restore: (() => void)[] = [];

beforeEach(() => {
  FakeTunnelSocket.reset();
  restore = [installBlankCanvas(), installBrowserFakes()];
  document.elementFromPoint = () => null;
});

afterEach(() => {
  for (const undo of restore.reverse()) undo();
  document.body.replaceChildren();
});

it('a Mac on the native screen has no canvas in the page, and the screen goes when the view does (RA-084)', async () => {
  const placed: (Area | undefined)[] = [];
  const { api } = fakeHub();
  const macs: (boolean | undefined)[] = [];
  const start: RemoteStart = async (display, events, mac) => {
    macs.push(mac);
    const result = await sessionStart(api, 'device-1', { origin: 'https://hub.anima.ing' }, FAKE_TUNNEL_SOCKET).remote('VNC')(display, events);
    if (!result.ok) return result;
    return { ok: true, value: { ...result.value, tunnel: { ...result.value.tunnel, screen: { place: (frame) => { placed.push(frame); } } } } };
  };
  const view = showRemote('VNC', { id: 'device-1', name: 'mac', os: 'MACOS' }, undefined, { start });
  await connectRemote();
  expect(macs).toEqual([true]);
  expect(view.target.querySelector('[data-native-picture]')).not.toBeNull();
  expect(view.target.querySelector('[data-display]')).toBeNull();
  await view.close();
  flushSync();
  expect(placed.at(-1)).toBeUndefined();
  expect(placed.length).toBeGreaterThan(0);
});
