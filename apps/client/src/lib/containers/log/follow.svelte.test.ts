// @vitest-environment jsdom
import { mount, tick, unmount } from 'svelte';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import ContainerFollowView from './ContainerFollowView.svelte';
import type { FollowCalls, FollowPage, FollowReceipt } from './api';

const target = 'a'.repeat(64);
const receipt: FollowReceipt = {
  followId: 'd6a3903a-117e-45b3-8e9e-cd9ec9f44865',
  deviceId: '12968c08-3261-4fb3-ad09-6b1f5c128453',
  containerId: target,
  expiresAt: '2026-12-12T07:00:00Z',
  state: 'FOLLOWING',
  reason: null,
};
const text = 'H92 synthetic live line <script>';
const rendered: FollowPage = {
  receipt,
  entries: [{ sequence: '1', text, cut: false }],
  gap: null,
  nextCursor: 'synthetic-cursor',
};

vi.mock('motion', async (importOriginal) => ({
  ...(await importOriginal<typeof import('motion')>()),
  animate: (await import('$lib/motion/engine.fixture')).fakeRun,
}));

beforeEach(() => { installAnimations(); });

afterEach(() => {
  document.body.innerHTML = '';
  vi.useRealTimers();
});

function press(name: string): void {
  const button = [...document.querySelectorAll('button')].find((button) => button.textContent?.includes(name));
  if (button === undefined) throw new Error(`Missing ${name}`);
  button.click();
}

test('a lost page retries the same cursor, de-duplicates and drops live output on stop', async () => {
  vi.useFakeTimers();
  const start = vi.fn<FollowCalls['start']>().mockResolvedValue({ ok: true, value: receipt });
  const status = vi.fn<FollowCalls['status']>();
  const stop = vi.fn<FollowCalls['stop']>().mockResolvedValue(undefined);
  const page = vi.fn<FollowCalls['page']>()
    .mockResolvedValueOnce({ ok: true, value: rendered })
    .mockResolvedValueOnce({ ok: false, error: { code: 'unreachable', message: 'The connection dropped.' } })
    .mockResolvedValueOnce({ ok: true, value: rendered });
  const view = mount(ContainerFollowView, { target: document.body, props: {
    calls: { start, status, stop, page, deviceId: receipt.deviceId }, container: target,
  } });
  await tick();
  press('Follow live');
  await vi.advanceTimersByTimeAsync(0);
  expect(page).toHaveBeenNthCalledWith(1, receipt.followId, null);
  expect(document.body.textContent).toContain(text);
  expect(document.querySelector('script')).toBeNull();
  await vi.advanceTimersByTimeAsync(2_000);
  expect(document.body.textContent).toContain('Reconnecting');
  await vi.advanceTimersByTimeAsync(2_000);
  expect(page).toHaveBeenNthCalledWith(2, receipt.followId, 'synthetic-cursor');
  expect(page).toHaveBeenNthCalledWith(3, receipt.followId, 'synthetic-cursor');
  expect(document.querySelectorAll('li')).toHaveLength(1);
  press('Stop follow');
  await tick();
  expect(stop).toHaveBeenCalledExactlyOnceWith(receipt.followId);
  expect(document.body.textContent).not.toContain(text);
  await vi.advanceTimersByTimeAsync(3_000);
  expect(page).toHaveBeenCalledTimes(3);
  expect(status).not.toHaveBeenCalled();
  await unmount(view);
});

test('an ambiguous start looks up its original receipt without starting again', async () => {
  const start = vi.fn<FollowCalls['start']>().mockResolvedValue({
    ok: false, error: { code: 'unreachable', message: 'The connection dropped.' },
  });
  const status = vi.fn<FollowCalls['status']>().mockResolvedValue({ ok: true, value: null });
  const page = vi.fn<FollowCalls['page']>();
  const stop = vi.fn<FollowCalls['stop']>();
  const view = mount(ContainerFollowView, { target: document.body, props: {
    calls: { start, status, stop, page, deviceId: receipt.deviceId }, container: target,
  } });
  await tick();
  press('Follow live');
  await vi.waitFor(() => { expect(document.body.textContent).toContain('could not start'); });
  expect(start).toHaveBeenCalledTimes(1);
  expect(status).toHaveBeenCalledWith(start.mock.calls[0]?.[1]);
  expect(page).not.toHaveBeenCalled();
  await unmount(view);
});
