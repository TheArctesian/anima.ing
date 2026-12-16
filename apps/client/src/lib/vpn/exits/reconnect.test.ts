import { afterEach, expect, it, vi } from 'vitest';
import type { Hub } from '$lib/hub/hub';
import { settings, watchExit } from './reconnect';

const mocks = vi.hoisted(() => ({ changeExit: vi.fn(), requestExit: vi.fn(), readLink: vi.fn() }));
vi.mock('$lib/desktop/link/exit', () => ({ changeExit: mocks.changeExit, supportsExit: () => true }));
vi.mock('$lib/desktop/link/shell', () => ({ readLink: mocks.readLink }));
vi.mock('$lib/link/api', () => ({ requestExit: mocks.requestExit }));

const hub = { address: { origin: 'https://test.invalid' } } as Hub;
const options = { ...settings({}), hub: hub.address.origin, target: 'peer', caller: 'local', session: 'current' };

afterEach(() => {
  vi.useRealTimers();
  vi.resetAllMocks();
});

it('backs off on failure, retries the same peer and stops after disconnect', async () => {
  vi.useFakeTimers();
  mocks.readLink.mockResolvedValue({ ok: true, value: { publicKey: 'local' } });
  mocks.changeExit.mockResolvedValue({ action: 'blocked', options });
  mocks.requestExit.mockRejectedValueOnce(new Error('offline')).mockResolvedValue('new-offer');
  const stop = watchExit(hub);
  await vi.advanceTimersByTimeAsync(8999);
  expect(mocks.requestExit).toHaveBeenCalledExactlyOnceWith(hub, 'peer', 'local');
  await vi.advanceTimersByTimeAsync(1);
  expect(mocks.changeExit).toHaveBeenLastCalledWith('retry', 'new-offer', options);
  mocks.changeExit.mockResolvedValue({ action: 'stop' });
  await vi.advanceTimersByTimeAsync(30000);
  expect(mocks.requestExit).toHaveBeenCalledTimes(2);
  stop?.();
});

it('rejects a different hub, disabled retries, a different key and a late offer after sign-out', async () => {
  vi.useFakeTimers();
  mocks.changeExit.mockResolvedValueOnce({ action: 'lost', options: { ...options, hub: 'elsewhere' } })
    .mockResolvedValueOnce({ action: 'blocked', options: { ...options, autoReconnect: false } })
    .mockResolvedValue({ action: 'blocked', options });
  mocks.readLink.mockResolvedValueOnce({ ok: true, value: { publicKey: 'other' } })
    .mockResolvedValue({ ok: true, value: { publicKey: 'local' } });
  const stop = watchExit(hub);
  mocks.requestExit.mockImplementation(() => { stop?.(); return Promise.resolve('late'); });
  await vi.advanceTimersByTimeAsync(14000);
  expect(mocks.requestExit).not.toHaveBeenCalled();
  await vi.advanceTimersByTimeAsync(30000);
  expect(mocks.requestExit).toHaveBeenCalledTimes(1);
  expect(mocks.changeExit).toHaveBeenCalledTimes(4);
  expect(mocks.changeExit).toHaveBeenLastCalledWith('status');
});
