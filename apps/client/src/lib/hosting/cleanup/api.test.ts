import { expect, it, vi } from 'vitest';
import { cleanUpApi } from './api';

it('shares pending cleanup only for one Hub and machine, releasing it after refusal', async () => {
  let release!: () => void;
  const blocked = new Promise<void>(resolve => { release = resolve; });
  const request = vi.fn(async () => {
    await blocked;
    return { ok: false, error: { code: 'FORBIDDEN', message: 'Refused.' } } as const;
  });
  const hub = { request };
  const machines = cleanUpApi(hub, vi.fn());
  const storage = cleanUpApi(hub, vi.fn());
  const otherSession = cleanUpApi({ request }, vi.fn());
  const first = machines.queue({ deviceId: 'a', what: ['IMAGES'] });
  expect(storage.pending('a')?.what).toEqual(['IMAGES']);
  expect(otherSession.pending('a')).toBeUndefined();
  expect(storage.pending('b')).toBeUndefined();
  await expect(storage.queue({ deviceId: 'a', what: ['NETWORKS'] })).resolves.toMatchObject({ ok: false, error: { code: 'CONFLICT' } });
  expect(request).toHaveBeenCalledTimes(1);
  const second = storage.queue({ deviceId: 'b', what: ['NETWORKS'] });
  const separate = otherSession.queue({ deviceId: 'a', what: ['CONTAINERS'] });
  expect(request).toHaveBeenCalledTimes(3);
  release();
  await Promise.all([first, second, separate]);
  expect(storage.pending('a')).toBeUndefined();
  await expect(storage.queue({ deviceId: 'a', what: ['NETWORKS'] })).resolves.toMatchObject({ ok: false, error: { code: 'FORBIDDEN' } });
  expect(request).toHaveBeenCalledTimes(4);
});
