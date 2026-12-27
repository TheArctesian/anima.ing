// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { fakeScreens } from '$lib/desktop/remote-display/screens.fixture';
import { fakeHub } from '../../../fake/hub.fixture';
import { installBlankCanvas } from '../../../tunnel/fake/canvas.fixture';
import { FAKE_TUNNEL_SOCKET, FakeTunnelSocket } from '../../../tunnel/fake/socket.fixture';
import { sessionStart } from '../../start';
import { nativeStarts } from './start';

const DISPLAY = { widthPx: 390, heightPx: 700, dpi: 96, timezone: 'Europe/London' };
let restoreCanvas: () => void = () => undefined;
let finish: (() => Promise<void>) | undefined;

beforeEach(() => {
  FakeTunnelSocket.reset();
  restoreCanvas = installBlankCanvas();
});

afterEach(async () => {
  await finish?.();
  finish = undefined;
  restoreCanvas();
});

function phone() {
  const native = fakeScreens();
  const { api, hub, named } = fakeHub({ certificateExempt: true });
  finish = () => hub.close();
  const start = nativeStarts({
    shell: native.shell,
    api,
    starts: (deviceId, WebSocket) => sessionStart(api, deviceId, { origin: 'https://hub.anima.ing' }, WebSocket ?? FAKE_TUNNEL_SOCKET),
  })('device-1');
  const events = { onchange: vi.fn(), onend: vi.fn() };
  return { native, named, start, events };
}

const opens = (native: ReturnType<typeof fakeScreens>, count: number) => vi.waitFor(() => { expect(native.opened).toHaveLength(count); });

describe('the start of a Mac on the native screen (RA-084)', () => {
  it('shows the Mac on the native screen once the gateway passes its picture', async () => {
    const { native, start, events } = phone();
    const starting = start.remote('VNC')(DISPLAY, events, true);
    await opens(native, 1);
    native.tell({ kind: 'opened' });
    native.tell({ kind: 'passed' });
    const result = await starting;
    expect(result.ok && result.value.tunnel.screen).toBeDefined();
    expect(FakeTunnelSocket.made).toEqual([]);
    if (result.ok) result.value.tunnel.close();
  });

  it.each([
    ['a hub that does not know it', (native: ReturnType<typeof fakeScreens>) => { native.tell({ kind: 'closed', code: 1006 }); }],
    ['a gateway that does not pass this device', (native: ReturnType<typeof fakeScreens>) => {
      native.tell({ kind: 'opened' });
      native.tell({ kind: 'text', text: '5.error,1.x,3.515;' });
      native.tell({ kind: 'closed', code: 1011 });
    }],
  ])('starts again as the drawn picture after %s, and keeps to it', async (_, refuse) => {
    const { native, named, start, events } = phone();
    const starting = start.remote('VNC')(DISPLAY, events, true);
    await opens(native, 1);
    refuse(native);
    const result = await starting;
    expect(result.ok && result.value.tunnel.screen).toBeUndefined();
    expect(named('EndSession')).toHaveLength(1);
    expect(events.onend).not.toHaveBeenCalled();
    FakeTunnelSocket.latest().open();
    FakeTunnelSocket.latest().receive('0.,4.uuid;');
    if (result.ok) result.value.tunnel.close();
    const again = await start.remote('VNC')(DISPLAY, events, true);
    expect(native.opened).toHaveLength(1);
    if (again.ok) again.value.tunnel.close();
  });

});

describe('an attempt on the native screen that does not show a picture (RA-084)', () => {
  it('a refused sign-in is the end of the session, not a second try with the same password', async () => {
    const { native, named, start, events } = phone();
    const starting = start.remote('VNC')(DISPLAY, events, true);
    await opens(native, 1);
    native.tell({ kind: 'opened' });
    native.tell({ kind: 'text', text: '5.error,1.x,3.769;' });
    native.tell({ kind: 'closed', code: 1011 });
    await starting;
    expect(events.onend).toHaveBeenCalledExactlyOnceWith(expect.objectContaining({ closeCode: 1011, gatewayError: 0x0301 }));
    expect(named('StartSession')).toHaveLength(1);
  });

  it('a prompt of the gateway shows before the picture comes (GW-015)', async () => {
    const { native, start, events } = phone();
    const starting = start.remote('VNC')(DISPLAY, events, true);
    await opens(native, 1);
    native.tell({ kind: 'opened' });
    native.tell({ kind: 'text', text: '8.required,8.password;' });
    const result = await starting;
    expect(result.ok && result.value.tunnel.state().required).toEqual(['password']);
    if (result.ok) result.value.tunnel.close();
  });

  it('a stream with no picture makes the next try a drawn one', async () => {
    const { native, start, events } = phone();
    const starting = start.remote('VNC')(DISPLAY, events, true);
    await opens(native, 1);
    native.tell({ kind: 'opened' });
    native.tell({ kind: 'passed' });
    await starting;
    native.tell({ kind: 'closed', code: 1011 });
    await vi.waitFor(() => { expect(events.onend).toHaveBeenCalledOnce(); });
    const next = await start.remote('VNC')(DISPLAY, events, true);
    expect(native.opened).toHaveLength(1);
    if (next.ok) next.value.tunnel.close();
  });

  it.each([
    ['a device that is not a Mac', 'VNC', false, false],
    ['a view-only session', 'VNC', true, true],
    ['RDP', 'RDP', false, true],
  ] as const)('%s keeps the drawn picture', async (_, protocol, viewOnly, mac) => {
    const { native, start, events } = phone();
    const result = await start.remote(protocol, viewOnly)(DISPLAY, events, mac);
    expect(native.opened).toEqual([]);
    if (result.ok) result.value.tunnel.close();
  });
});
