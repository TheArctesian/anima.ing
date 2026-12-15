import { expect, it, vi } from 'vitest';
import { createRequestHub, NO_HUB_ADDRESS } from '$lib/hub/hub';
import { historyApi } from './api';

it('H142: browser history never repeats a lost POST under an ambient cookie', async () => {
  const fetch = vi.fn().mockRejectedValue(new TypeError('lost'));
  const hub = createRequestHub({ address: NO_HUB_ADDRESS, token: () => Promise.resolve(null), fetch });
  await expect(historyApi(hub).work('app')).resolves.toMatchObject({ ok: false, error: { code: 'unreachable' } });
  expect(fetch).toHaveBeenCalledTimes(1);
});

it('H142: desktop history retries a lost connection with the original bearer', async () => {
  const seen: (string | null)[] = [];
  const token = vi.fn().mockResolvedValueOnce('first').mockResolvedValue('other');
  const hub = createRequestHub({
    address: NO_HUB_ADDRESS, token,
    fetch: (_, init) => {
      seen.push(new Headers(init?.headers).get('authorization'));
      return seen.length === 1 ? Promise.reject(new TypeError('lost')) : Promise.resolve(Response.json({ data: { applicationWork: { nodes: [] } } }));
    },
  });
  await expect(historyApi(hub).work('app')).resolves.toEqual({ ok: true, value: [] });
  expect(seen).toEqual(['Bearer first', 'Bearer first']);
});
