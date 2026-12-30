import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { checkHubListener } from '$lib/desktop/hub-listener/shell';
import { readLink } from '$lib/desktop/link/shell';
import { parseHubAddress } from '$lib/hub/hub';
import { startGuard } from '../guard';
import { forgetListener, gatedReader } from './check';

vi.mock('$lib/desktop/hub-listener/shell', () => ({ checkHubListener: vi.fn() }));
vi.mock('$lib/desktop/link/shell', () => ({ readLink: vi.fn() }));

const origin = 'http://127.0.0.1:8443';
const starting = { joined: true, port: 8443, state: 'starting' } as const;
const up = { ...starting, state: 'up' } as const;
const read = vi.fn(() => Promise.resolve('saved'));
const goToSignIn = vi.fn();

function relaunch() {
  const parsed = parseHubAddress(origin);
  if (!parsed.ok) throw new Error('invalid test address');
  const address = parsed.value;
  const token = gatedReader(read, address, true);
  return startGuard({ route: '/devices', address, desktop: true, token, me: vi.fn(), goToSignIn });
}

beforeEach(() => {
  vi.useFakeTimers();
  vi.mocked(checkHubListener).mockResolvedValue({ ok: true, listener: 'none' });
  vi.mocked(readLink).mockResolvedValue({ ok: true, value: starting });
});

afterEach(() => {
  forgetListener(origin);
  vi.useRealTimers();
  vi.resetAllMocks();
});

it.each(['other', 'none'] as const)('U32: resumes after an update when the listener first reports %s', async (listener) => {
  vi.mocked(checkHubListener).mockResolvedValueOnce({ ok: true, listener }).mockResolvedValue({ ok: true, listener: 'own' });
  const guard = relaunch();
  await vi.advanceTimersByTimeAsync(2000);
  expect(read).not.toHaveBeenCalled();
  expect(goToSignIn).not.toHaveBeenCalled();
  vi.mocked(readLink).mockResolvedValue({ ok: true, value: up });
  await vi.runAllTimersAsync();
  await guard;
  expect(read).toHaveBeenCalledOnce();
  expect(goToSignIn).not.toHaveBeenCalled();
});

it('F-10: an up Link cannot authorize a different listener', async () => {
  vi.mocked(readLink).mockResolvedValue({ ok: true, value: up });
  vi.mocked(checkHubListener).mockResolvedValue({ ok: true, listener: 'other' });
  await relaunch();
  expect(read).not.toHaveBeenCalled();
  expect(goToSignIn).toHaveBeenCalledOnce();
});

it('U32: a different port does not delay sign-in', async () => {
  vi.mocked(readLink).mockResolvedValue({ ok: true, value: { ...starting, port: 8444 } });
  await relaunch();
  expect(read).not.toHaveBeenCalled();
  expect(goToSignIn).toHaveBeenCalledOnce();
});

it('U32: a stalled Link times out without reading the saved token', async () => {
  const guard = relaunch();
  await vi.advanceTimersByTimeAsync(6000);
  await guard;
  expect(read).not.toHaveBeenCalled();
  expect(goToSignIn).toHaveBeenCalledOnce();
});
