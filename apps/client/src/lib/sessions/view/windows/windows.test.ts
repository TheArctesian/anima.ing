// @vitest-environment jsdom
import { flushSync } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installBlankCanvas } from '../../tunnel/fake/canvas.fixture';
import { FakeTunnelSocket } from '../../tunnel/fake/socket.fixture';
import { installBrowserFakes, settle } from '../view.fixture.svelte';
import { connectRemote, remoteFlags, REMOTE_DEVICE, showRemote } from '../remote/remote.fixture.svelte';
import { WindowClaims } from './claims';

let cleanups: (() => unknown)[] = [];
/** What this window said to the other windows. */
let said: unknown[] = [];
/** Says a message of a different window to this window. */
let hear: (message: unknown) => void = () => undefined;
let claims: WindowClaims;

beforeEach(() => {
  vi.useFakeTimers();
  FakeTunnelSocket.reset();
  remoteFlags.visible = true;
  remoteFlags.focused = true;
  cleanups = [installBlankCanvas(), installBrowserFakes()];
  said = [];
  claims = new WindowClaims(
    {
      post: (message) => said.push(message),
      listen: (heard) => {
        hear = heard;
        return () => {
          hear = () => undefined;
        };
      },
    },
    'this-window',
  );
});

afterEach(async () => {
  for (const cleanup of cleanups.reverse()) await cleanup();
  document.body.innerHTML = '';
  vi.useRealTimers();
});

function show(viewOnly = false) {
  const view = showRemote('RDP', REMOTE_DEVICE, undefined, { claims, viewOnly });
  cleanups.push(view.close);
  return view;
}

const SESSION = `${REMOTE_DEVICE.id} RDP`;
const newerWindowOpens = () => {
  hear({ type: 'claim', window: 'newer-window', session: SESSION });
  flushSync();
};
const reconnectButton = (target: HTMLElement) => [...target.querySelectorAll('button')].find((button) => button.textContent.includes('Reconnect'));

it('RA-060: a tab says to the other windows that it opens the session', async () => {
  show();
  await connectRemote();
  expect(said).toEqual([{ type: 'claim', window: 'this-window', session: SESSION }]);
});

it('RA-060: a newer window that opens the session ends it here with "Open in another window" and no automatic try', async () => {
  const { calls, target } = show();
  await connectRemote();
  newerWindowOpens();
  await settle();
  expect(calls.endSession).toEqual(['session-1']);
  expect(target.textContent).toContain('Open in another window.');
  await vi.advanceTimersByTimeAsync(60_000);
  expect(calls.startSession).toHaveLength(1);

  reconnectButton(target)?.click();
  flushSync();
  await settle();
  expect(calls.startSession).toHaveLength(2);
  expect(said).toHaveLength(2);
});

it('RA-060: a claim while the tab waits to try again stops the tries', async () => {
  const { answers, calls, target } = show();
  const socket = await connectRemote();
  answers.endReason = 'TIMEOUT';
  socket.closeWith(4002);
  await settle();
  expect(target.textContent).toContain('Reconnecting…');
  newerWindowOpens();
  await vi.advanceTimersByTimeAsync(60_000);
  expect(calls.startSession).toHaveLength(1);
  expect(target.textContent).toContain('Open in another window.');
  expect(target.textContent).not.toContain('Reconnecting…');
});

it('RA-060: a claim while the start runs ends the session once it opens', async () => {
  const { calls, target } = show();
  FakeTunnelSocket.reset();
  const ready = connectRemote();
  newerWindowOpens();
  await ready;
  await settle();
  expect(calls.endSession).toEqual(['session-1']);
  expect(target.textContent).toContain('Open in another window.');
});

it('RA-060: a view-only tab says nothing and keeps its session', async () => {
  const { calls } = show(true);
  await connectRemote();
  newerWindowOpens();
  await settle();
  expect(said).toEqual([]);
  expect(calls.endSession).toEqual([]);
});
