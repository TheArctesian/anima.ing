import { afterEach, expect, it, vi } from 'vitest';
import { LinkedPullRequests } from './linked-pull-request';

afterEach(() => { vi.useRealTimers(); });

it('shares an in-flight K1 read and uses the running and completed cache windows', async () => {
  vi.useFakeTimers();
  vi.setSystemTime(0);
  const request = vi.fn()
    .mockResolvedValueOnce({ ok: true, value: { pullRequest: { checks: { state: 'PENDING' } } } })
    .mockResolvedValue({ ok: true, value: { pullRequest: { checks: { state: 'PASSED' } } } });
  const records = new LinkedPullRequests({ request });

  await Promise.all([records.load('repository-1', 42), records.load('repository-1', 42)]);
  expect(request).toHaveBeenCalledTimes(1);
  vi.setSystemTime(29_999);
  await records.load('repository-1', 42);
  expect(request).toHaveBeenCalledTimes(1);
  vi.setSystemTime(30_000);
  await records.load('repository-1', 42);
  expect(request).toHaveBeenCalledTimes(2);
  vi.setSystemTime(629_999);
  await records.load('repository-1', 42);
  expect(request).toHaveBeenCalledTimes(2);
  await records.load('repository-1', 42, true);
  expect(request).toHaveBeenLastCalledWith(expect.anything(), { repository: 'repository-1', number: 42, fresh: true });
  expect(request).toHaveBeenCalledTimes(3);
});
