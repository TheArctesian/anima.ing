// @vitest-environment jsdom
import { flushSync } from 'svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { OperatingSystem } from '$lib/hub/generated/graphql';
import { installBlankCanvas } from '../../tunnel/fake/canvas.fixture';
import { FakeTunnelSocket } from '../../tunnel/fake/socket.fixture';
import { installBrowserFakes, settle, systemClipboard } from '../view.fixture.svelte';
import { connectRemote, keyOn, keysOf, pasteOn, remoteFlags, remotePaneOf, sentOf, showRemote } from '../remote/remote.fixture.svelte';
import { isCopyShortcut } from './shortcuts';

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

async function connected(os?: OperatingSystem) {
  const view = os === undefined ? showRemote() : showRemote('VNC', { id: 'device-1', name: 'desk', os });
  cleanups.push(view.close);
  const socket = await connectRemote();
  return { ...view, socket, pane: remotePaneOf(view.target) };
}

type Key = KeyboardEventInit & { keyCode: number };
const CONTROL: Key = { key: 'Control', code: 'ControlLeft', keyCode: 17, ctrlKey: true };
const SHIFT: Key = { key: 'Shift', code: 'ShiftLeft', keyCode: 16, shiftKey: true };

/** Presses `keys` in order, then releases them in reverse, as a person types a shortcut. */
function shortcut(pane: HTMLElement, ...keys: Key[]) {
  for (const key of keys) keyOn(pane, 'keydown', key);
  for (const key of [...keys].reverse()) keyOn(pane, 'keyup', key);
}

const pasted = (socket: FakeTunnelSocket) => sentOf(socket, 'blob').map(([, data]) => atob(data ?? ''));
const CTRL_V: [number, number][] = [
  [1, 0xffe3],
  [1, 0x76],
  [0, 0x76],
  [0, 0xffe3],
];

describe('TRL-031: after a copy shortcut to the device, the device owns the clipboard', () => {
  it.each([
    ['Ctrl+C', [CONTROL, { key: 'c', code: 'KeyC', keyCode: 67, ctrlKey: true }]],
    ['Ctrl+X', [CONTROL, { key: 'x', code: 'KeyX', keyCode: 88, ctrlKey: true }]],
    ['Ctrl+Insert', [CONTROL, { key: 'Insert', code: 'Insert', keyCode: 45, ctrlKey: true }]],
    ['Shift+Delete', [SHIFT, { key: 'Delete', code: 'Delete', keyCode: 46, shiftKey: true }]],
  ])('after %s, a paste sends only the paste keys, so a picture or files that the device copied stay', async (_name, keys) => {
    const { socket, pane } = await connected();
    shortcut(pane, ...keys);
    const before = keysOf(socket).length;
    pasteOn(pane, 'text of this computer');
    expect(sentOf(socket, 'clipboard')).toEqual([]);
    expect(keysOf(socket).slice(before)).toEqual(CTRL_V);
  });

  it('after the focus left the pane and came back, a paste writes the text of this computer again', async () => {
    const { socket, pane } = await connected();
    shortcut(pane, CONTROL, { key: 'c', code: 'KeyC', keyCode: 67, ctrlKey: true });
    const outside = document.createElement('input');
    document.body.append(outside);
    outside.focus();
    flushSync();
    pane.focus();
    flushSync();
    pasteOn(pane, 'text of this computer');
    expect(pasted(socket)).toEqual(['text of this computer']);
  });

  it('after the tab was hidden and shown again, a paste writes the text of this computer again', async () => {
    const { socket, pane } = await connected();
    shortcut(pane, CONTROL, { key: 'x', code: 'KeyX', keyCode: 88, ctrlKey: true });
    remoteFlags.visible = false;
    flushSync();
    remoteFlags.visible = true;
    flushSync();
    pasteOn(pane, 'text of this computer');
    expect(pasted(socket)).toEqual(['text of this computer']);
  });

  it('a plain c, and Ctrl+Shift+C, do not take the clipboard', async () => {
    const { socket, pane } = await connected();
    shortcut(pane, { key: 'c', code: 'KeyC', keyCode: 67 });
    shortcut(pane, CONTROL, SHIFT, { key: 'C', code: 'KeyC', keyCode: 67, ctrlKey: true, shiftKey: true });
    pasteOn(pane, 'text of this computer');
    expect(pasted(socket)).toEqual(['text of this computer']);
  });

  it('a Mac over VNC copies with Command, so Ctrl+C there does not take the clipboard', async () => {
    const { socket, pane } = await connected('MACOS');
    shortcut(pane, CONTROL, { key: 'c', code: 'KeyC', keyCode: 67, ctrlKey: true });
    pasteOn(pane, 'text of this computer');
    expect(pasted(socket)).toEqual(['text of this computer']);
  });

  it('the rule follows the keys that the device gets: Command+C goes to a Mac as Super+C (RA-065)', () => {
    const SUPER = 0xffeb;
    const CTRL = 0xffe3;
    expect(isCopyShortcut(0x63, new Set([SUPER, 0x63]), true)).toBe(true);
    expect(isCopyShortcut(0x78, new Set([SUPER, 0x78]), true)).toBe(true);
    expect(isCopyShortcut(0x63, new Set([CTRL, 0x63]), true)).toBe(false);
    expect(isCopyShortcut(0x63, new Set([SUPER, 0x63]), false)).toBe(false);
    expect(isCopyShortcut(0x63, new Set([CTRL, 0xffe9, 0x63]), false)).toBe(false);
  });
});

describe('TRL-039: a copy that the system clipboard refused can be copied again with a click', () => {
  const copyButton = (target: HTMLElement) => [...target.querySelectorAll('button')].find((button) => button.textContent.trim() === 'Copy');

  async function refusedCopy(text: string) {
    const view = await connected();
    systemClipboard.refuse = true;
    view.socket.clipboard(text);
    await settle();
    systemClipboard.refuse = false;
    return view;
  }

  it('the notice offers Copy; its click writes the text, the notice goes, and a paste of it sends only the paste keys', async () => {
    const { socket, pane, target } = await refusedCopy('CLIP-MARKER');
    expect(target.textContent).toContain('Could not copy to your clipboard');
    expect(target.textContent).not.toContain('CLIP-MARKER');
    copyButton(target)?.click();
    await settle();
    expect(systemClipboard.written).toEqual(['CLIP-MARKER']);
    expect(target.textContent).not.toContain('Could not copy to your clipboard');
    expect(document.activeElement).toBe(pane);
    pasteOn(pane, 'CLIP-MARKER');
    expect(sentOf(socket, 'clipboard')).toEqual([]);
  });

  it('a Copy that is refused again keeps the notice and its Copy', async () => {
    const { target } = await refusedCopy('first');
    systemClipboard.refuse = true;
    copyButton(target)?.click();
    await settle();
    expect(systemClipboard.written).toEqual([]);
    expect(copyButton(target)).toBeDefined();
  });

  it('a newer copy takes the kept text away', async () => {
    const { socket, target } = await refusedCopy('first');
    socket.clipboard('second');
    await settle();
    expect(copyButton(target)).toBeUndefined();
    expect(systemClipboard.written).toEqual(['second']);
  });

  it('the end of the session takes the kept text away', async () => {
    const { socket, target } = await refusedCopy('first');
    expect(copyButton(target)).toBeDefined();
    socket.closeWith(1011);
    await settle();
    expect(copyButton(target)).toBeUndefined();
  });
});
