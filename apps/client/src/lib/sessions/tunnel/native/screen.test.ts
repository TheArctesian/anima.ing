// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { fakeScreens } from '$lib/desktop/remote-display/screens.fixture';
import { installBlankCanvas } from '../fake/canvas.fixture';
import { receiveClipboard, sendClipboard } from '../guacamole/input';
import { openTunnel, type SessionTunnel } from '../guacamole/tunnel';
import { nativeScreen } from './screen';

let restoreCanvas: () => void = () => undefined;
const tunnels: SessionTunnel[] = [];

beforeEach(() => {
  restoreCanvas = installBlankCanvas();
});

afterEach(() => {
  for (const tunnel of tunnels.splice(0)) tunnel.close();
  restoreCanvas();
});

function opened() {
  const native = fakeScreens();
  const hooks = { onpassed: vi.fn(), onpicture: vi.fn() };
  const onend = vi.fn();
  const { screen, WebSocket } = nativeScreen(native.shell, hooks);
  const opening = openTunnel({ origin: 'https://hub.anima.ing', ticket: { tunnelPath: '/tunnel', token: 'secret' }, waking: false, onend, WebSocket });
  if (!opening.ok) throw new Error('the tunnel did not open');
  tunnels.push(opening.value);
  native.tell({ kind: 'opened' });
  native.tell({ kind: 'text', text: '0.,4.uuid;' });
  return { native, hooks, onend, screen, tunnel: opening.value };
}

const settled = () => new Promise((resolve) => setTimeout(resolve, 0));

describe('the Guacamole tunnel over a native screen (RA-084)', () => {
  it('opens the tunnel of the ticket on the native side and is connected from the first picture', () => {
    const { native, hooks, tunnel } = opened();
    expect(native.opened[0]?.url).toBe('wss://hub.anima.ing/tunnel?token=secret');
    expect(tunnel.state()).toMatchObject({ opened: true, phase: 'waiting' });
    native.tell({ kind: 'passed' });
    expect(hooks.onpassed).toHaveBeenCalledOnce();
    native.tell({ kind: 'size', width: 2560, height: 1600 });
    native.tell({ kind: 'size', width: 1280, height: 800 });
    expect(hooks.onpicture).toHaveBeenCalledOnce();
    expect(tunnel.state().phase).toBe('connected');
  });

  it('sends keys and pastes to the device in their order, and never a frame answer or the mouse', async () => {
    const { native, tunnel } = opened();
    native.tell({ kind: 'size', width: 100, height: 100 });
    sendClipboard(tunnel.client, 'grüße');
    tunnel.client.sendKeyEvent(1, 0xffeb);
    tunnel.client.sendKeyEvent(1, 0x76);
    tunnel.client.sendKeyEvent(0, 0x76);
    await settled();
    expect(native.sent.filter((message) => message.kind !== 'text')).toEqual([
      { kind: 'paste', text: 'grüße' },
      { kind: 'key', keysym: 0xffeb, pressed: true },
      { kind: 'key', keysym: 0x76, pressed: true },
      { kind: 'key', keysym: 0x76, pressed: false },
    ]);
    expect(native.sent.some((message) => message.kind === 'text' && /^\d+\.(sync|mouse|clipboard|blob|key)/.test(message.text))).toBe(false);
  });

  it('RA-033: a copy of the device reaches the client as the gateway sends it, so the rules of the view hold', () => {
    const { native, tunnel } = opened();
    const heard = vi.fn();
    receiveClipboard(tunnel.client, heard);
    native.tell({ kind: 'copied', text: 'naïve' });
    expect(heard).toHaveBeenCalledExactlyOnceWith('naïve');
  });

  it('K4 §5: the close code of the hub is the end, and the native screen goes', async () => {
    const { native, onend, screen, tunnel } = opened();
    native.tell({ kind: 'closed', code: 4002 });
    await settled();
    expect(onend).toHaveBeenCalledExactlyOnceWith(expect.objectContaining({ closeCode: 4002 }));
    expect(tunnel.state().phase).toBe('disconnected');
    expect(native.closed).toEqual([native.opened[0]?.id]);
    screen.place({ x: 0, y: 0, width: 1, height: 1 }, []);
    expect(native.placed).toEqual([]);
  });

  it('a close by the person ends the native session', async () => {
    const { native, onend, tunnel } = opened();
    tunnel.close();
    await settled();
    expect(native.closed).toHaveLength(1);
    expect(onend).toHaveBeenCalledExactlyOnceWith(expect.objectContaining({ closeCode: 1000 }));
  });
});
