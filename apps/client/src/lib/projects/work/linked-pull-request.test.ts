import { afterEach, expect, it, vi } from 'vitest';
import { LinkedPullRequests, rowChecksDelay } from './linked-pull-request';

afterEach(() => { vi.useRealTimers(); });

const FIRST = 'a'.repeat(40);
const SECOND = 'b'.repeat(40);

function setup() {
  vi.useFakeTimers();
  vi.setSystemTime(0);
  const pull = { state: 'OPEN', headSha: FIRST, check: 'PENDING' };
  const request = vi.fn(async (_document: unknown, { withChecks }: { withChecks: boolean }) => ({
    ok: true,
    value: {
      pullRequest: {
        state: pull.state, headSha: pull.headSha,
        ...(withChecks ? { checks: { sha: pull.headSha, state: pull.check } } : {}),
      },
    },
  }));
  const records = new LinkedPullRequests({ request } as unknown as ConstructorParameters<typeof LinkedPullRequests>[0]);
  const flags = (): boolean[] => request.mock.calls.map(([, { withChecks }]) => withChecks);
  return { pull, request, flags, read: (fresh = false) => records.load('repository-1', 42, fresh) };
}

it('shares in-flight reads and refreshes PR lifecycle independently from terminal checks', async () => {
  const { read, pull, flags } = setup();
  await Promise.all([read(), read()]);
  expect(flags()).toEqual([true]);
  vi.setSystemTime(14_999);
  await read();
  expect(flags()).toEqual([true]);
  vi.setSystemTime(15_000);
  await expect(read()).resolves.toMatchObject({ value: { checks: { state: 'PENDING', sha: FIRST } } });
  expect(flags()).toEqual([true, false]);
  pull.check = 'PASSED';
  vi.setSystemTime(30_000);
  await expect(read()).resolves.toMatchObject({ value: { checks: { state: 'PASSED', sha: FIRST } } });
  pull.state = 'MERGED';
  vi.setSystemTime(45_000);
  await expect(read()).resolves.toMatchObject({ value: { state: 'MERGED' } });
  expect(flags()).toEqual([true, false, true, false]);
  vi.setSystemTime(900_000);
  await read();
  expect(flags().at(-1)).toBe(false);
});

it('never borrows a settled check for a different head and honors explicit refresh during a cached probe', async () => {
  const { read, pull, flags, request } = setup();
  pull.check = 'PASSED';
  await read();
  pull.headSha = SECOND;
  pull.check = 'PENDING';
  vi.setSystemTime(15_000);
  await expect(read()).resolves.toMatchObject({ value: { headSha: SECOND, checks: { state: 'PENDING', sha: SECOND } } });
  expect(flags()).toEqual([true, false, true]);
  vi.setSystemTime(30_000);
  await Promise.all([read(), read(true)]);
  expect(request).toHaveBeenLastCalledWith(expect.anything(), { repository: 'repository-1', number: 42, fresh: true, withChecks: true });
  expect(flags()).toEqual([true, false, true, false, true]);
});

it('polls an open inbox row every 30 seconds, other visible rows every two minutes, and backs off from errors', () => {
  expect([rowChecksDelay(true, 0), rowChecksDelay(false, 0)]).toEqual([30_000, 120_000]);
  expect([rowChecksDelay(true, 1), rowChecksDelay(false, 1)]).toEqual([60_000, 240_000]);
  expect(rowChecksDelay(false, 9)).toBe(600_000);
});
