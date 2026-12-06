import { afterEach, expect, it, vi } from 'vitest';
import { BadgePoll } from './badge-poll';

afterEach(() => { vi.useRealTimers(); });

it('keeps the polling window when a row loses focus, and resets on an exact link change', async () => {
  vi.useFakeTimers();
  vi.setSystemTime(0);
  const poll = new BadgePoll();
  const request = {
    repository: 'repo', number: 42, state: 'OPEN' as const, headBranch: 'feature', headSha: 'a'.repeat(40),
    headRepository: 'example/project', fromFork: false, url: 'https://github.com/example/project/pull/42', checks: null,
  };
  const read = vi.fn(async () => ({ kind: 'ready' as const, request }));
  await expect(poll.read('thread', 'scope-1', true, read)).resolves.toEqual({ request, again: 30_000 });

  vi.setSystemTime(31_000);
  await expect(poll.read('thread', 'scope-1', false, read)).resolves.toEqual({ request, again: 89_000 });
  expect(read).toHaveBeenCalledTimes(1);

  await expect(poll.read('thread', 'scope-2', false, read)).resolves.toEqual({ request, again: 120_000 });
  expect(read).toHaveBeenCalledTimes(2);

  poll.clear('thread');
  await expect(poll.read('thread', 'scope-2', false, read)).resolves.toEqual({ request, again: 120_000 });
  expect(read).toHaveBeenCalledTimes(3);
});
