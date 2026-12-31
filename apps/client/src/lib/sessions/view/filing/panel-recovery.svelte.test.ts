// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import { FAKE_FILES_SOCKET, FakeFilesSocket } from '../../files/link/fake/socket.fixture';
import { openScreen } from '../../screen/screen';
import { installBlankCanvas } from '../../tunnel/fake/canvas.fixture';
import { FakeTunnelSocket } from '../../tunnel/fake/socket.fixture';
import { FAKE_TERMINAL_SOCKET, FakeTerminalSocket } from '../../tunnel/terminal/fake/socket.fixture';
import { connectRemote, remoteFlags, showRemote } from '../remote/remote.fixture.svelte';
import { sessionStart } from '../start';
import {
  connectView, DEVICE, fakeApi, flags, installBrowserFakes, settle, showView, systemClipboard, TOKEN_MARKER,
} from '../view.fixture.svelte';
import Hubbed from './hubbed.fixture.svelte';

const cleanups: (() => unknown)[] = [];
beforeEach(() => {
  vi.useFakeTimers();
  vi.stubGlobal('WebSocket', FAKE_FILES_SOCKET);
  FakeTerminalSocket.reset();
  FakeFilesSocket.reset();
  FakeTunnelSocket.reset();
  for (const state of [flags, remoteFlags]) Object.assign(state, { visible: true, focused: true });
  cleanups.push(installBlankCanvas(), installBrowserFakes());
});

afterEach(async () => {
  for (const close of cleanups.splice(0).reverse()) await close();
  document.body.replaceChildren();
  vi.unstubAllGlobals();
  vi.useRealTimers();
});

function press(target: HTMLElement, name: string) {
  const button = [...target.querySelectorAll('button')].find(item => item.textContent.trim() === name);
  if (!button) throw new Error('Missing ' + name);
  button.click();
  flushSync();
  return button;
}

it('reopens Files through the supplied hub after a failed ticket without restarting the terminal', async () => {
  const answers: Record<string, unknown> = {};
  const { hub, requests } = fakeHub(answers);
  const { api, calls } = fakeApi();
  const component = mount(Hubbed, {
    target: document.body,
    props: {
      hub, api, device: DEVICE, openScreen, visible: true, focused: true,
      start: sessionStart(api, DEVICE.id, hub.address.origin, FAKE_TERMINAL_SOCKET).terminal,
    },
  });
  cleanups.push(() => unmount(component));
  flushSync();
  const terminal = await connectView();
  const files = press(document.body, 'Files');
  await settle();
  expect(document.querySelector('.files')?.textContent).toContain('Could not open the file connection.');
  expect(FakeFilesSocket.made).toHaveLength(0);
  press(document.body, 'Files');
  expect(files.getAttribute('aria-expanded')).toBe('false');
  answers.OpenFiles = { openFiles: {
    sessionId: 'session-1', token: TOKEN_MARKER, tunnelPath: '/files', expiresAt: '2026-11-06T10:00:30Z',
  } };
  press(document.body, 'Files');
  await settle();
  const request = { operation: 'OpenFiles', variables: { sessionId: 'session-1' } };
  expect(requests).toEqual([request, request]);
  const socket = FakeFilesSocket.latest();
  expect(new URL(socket.url).origin).toBe('wss://hub.test');
  socket.open();
  await settle();
  expect(socket.messages()).toEqual([{ type: 'list', path: '.' }]);
  socket.text({ type: 'entries', path: '/work', entries: [] });
  await settle();
  expect(document.querySelector('.files .where')?.textContent).toBe('/work');
  expect(document.body.textContent).not.toContain(TOKEN_MARKER);
  press(document.body, 'Files');
  await settle();
  expect(socket.closedByClient).toBe(1000);
  expect(terminal.closedByClient).toBeUndefined();
  expect(calls.startSession).toHaveLength(1);
});

it('keeps a hidden VNC clipboard out of the active SSH session when switching back and forth', async () => {
  const ssh = showView(undefined, fakeHub().hub);
  cleanups.push(ssh.close);
  ssh.answers.transfer = 'unanswered';
  await connectView();
  const notice = 'Copy and paste are off: the hub did not answer.';
  expect(ssh.target.querySelector('[data-policy]')?.textContent).toBe(notice);
  Object.assign(flags, { visible: false, focused: false });
  flushSync();
  const remote = showRemote('VNC');
  cleanups.push(remote.close);
  const socket = await connectRemote();
  socket.clipboard('first selection');
  await settle();
  expect(systemClipboard.written).toEqual(['first selection']);

  function selectRemote(active: boolean) {
    Object.assign(remoteFlags, { visible: active, focused: active });
    Object.assign(flags, { visible: !active, focused: !active });
    flushSync();
    expect(ssh.target.querySelector<HTMLElement>('section.session')?.hidden).toBe(active);
    expect(remote.target.querySelector<HTMLElement>('section.session')?.hidden).toBe(!active);
  }
  selectRemote(false);
  socket.clipboard('background selection');
  await settle();
  expect(systemClipboard.written).toEqual(['first selection']);
  expect(ssh.target.querySelector('[data-policy]')?.textContent).toBe(notice);
  selectRemote(true);
  socket.clipboard('new selection');
  await settle();
  expect(systemClipboard.written).toEqual(['first selection', 'new selection']);
  expect(ssh.calls.startSession).toHaveLength(1);
  expect(remote.calls.startSession).toHaveLength(1);
});

it('rechecks clipboard permission after Reconnect and removes the old policy notice', async () => {
  const view = showRemote('RDP');
  cleanups.push(view.close);
  view.answers.transfer = 'unread';
  const first = await connectRemote();
  first.clipboard('not allowed');
  await settle();
  expect(systemClipboard.written).toEqual([]);
  expect(view.target.querySelector('[data-policy]')?.textContent).toContain('the hub did not answer');
  first.disconnect();
  first.closeWith(1000);
  await settle();

  view.answers.transfer = { copy: true, paste: false };
  press(view.target, 'Reconnect');
  await settle();
  const next = FakeTunnelSocket.latest();
  expect(next).not.toBe(first);
  next.open();
  next.sync();
  await settle();
  expect(view.target.querySelectorAll('[data-policy]')).toHaveLength(1);
  expect(view.target.querySelector('[data-policy]')?.textContent).toBe('Paste to the device is off.');
  next.clipboard('now allowed');
  await settle();
  expect(systemClipboard.written).toEqual(['now allowed']);
  expect(view.calls.startSession).toHaveLength(2);
});
