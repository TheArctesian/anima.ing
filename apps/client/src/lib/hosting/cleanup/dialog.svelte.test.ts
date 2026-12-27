// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import CleanUpDialog from './CleanUpDialog.svelte';
import type { CleanUpCalls, PruneStatus } from './api';

let mounted: ReturnType<typeof mount> | undefined;
beforeEach(installAnimations);
afterEach(async () => {
  if (mounted !== undefined) await unmount(mounted);
  mounted = undefined;
  document.body.replaceChildren();
});

const queued: PruneStatus = { id: 'p1', deviceId: 'd1', state: 'queued', reason: null, what: [], removed: null };

function button(label: string): HTMLButtonElement | undefined {
  return [...document.querySelectorAll('button')].find((entry) => entry.textContent.trim() === label);
}

it('queues only the chosen classes and retries the same receipt without another submission', async () => {
  const requested: PruneStatus['what'] = ['CONTAINERS', 'NETWORKS'];
  const done = { ...queued, what: requested, state: 'done', removed: { containers: { count: 2 }, networks: null, images: null } };
  const queue = vi.fn<CleanUpCalls['queue']>(async (input) => ({ ok: true, value: { ...queued, what: input.what } }));
  const status = vi.fn<CleanUpCalls['status']>()
    .mockResolvedValueOnce({ ok: false, error: { code: 'UNAVAILABLE', message: 'The Hub did not respond.' } })
    .mockResolvedValueOnce({ ok: true, value: { ...done, deviceId: 'other' } })
    .mockResolvedValueOnce({ ok: true, value: done });
  const calls: CleanUpCalls = { pending: () => undefined, queue, status, storage: async () => ({ ok: true, value: { images: [], volumes: [], usage: [] } }) };
  mounted = mount(CleanUpDialog, { target: document.body, props: { calls, machine: { id: 'd1', name: 'nas' }, onClose: vi.fn(), every: 1 } });
  flushSync();
  expect(document.querySelector('.identifier code')?.textContent).toBe('d1');
  document.querySelector<HTMLInputElement>('input[value=IMAGES]')?.click();
  flushSync();
  button('Clean up')?.click();
  await vi.waitFor(() => { expect(document.body.textContent).toContain('The Hub did not respond.'); });
  expect(document.querySelector('[role="status"]')?.textContent).toContain('Last observed');
  expect(status).toHaveBeenCalledTimes(1);

  button('Retry status')?.click();
  await vi.waitFor(() => { expect(document.body.textContent).toContain('The Hub did not return the selected cleanup receipt.'); });
  expect(document.body.textContent).not.toContain('2 containers removed');

  button('Retry status')?.click();
  await vi.waitFor(() => { expect(document.body.textContent).toContain('2 containers removed'); });
  expect(document.body.textContent).not.toContain('Last observed');
  expect(queue.mock.calls).toEqual([[{ deviceId: 'd1', what: requested }]]);
  expect(status.mock.calls).toEqual([['p1'], ['p1'], ['p1']]);
});

it('allows dismissal after a stalled submission without offering to queue it again', async () => {
  vi.useFakeTimers();
  try {
    const onClose = vi.fn();
    const queue = vi.fn<CleanUpCalls['queue']>(() => new Promise<never>(() => undefined));
    const calls: CleanUpCalls = {
      pending: () => undefined, queue, status: vi.fn(),
      storage: async () => ({ ok: true, value: { images: [], volumes: [], usage: [] } }),
    };
    mounted = mount(CleanUpDialog, { target: document.body, props: { calls, machine: { id: 'd1', name: 'nas' }, onClose } });
    flushSync();
    button('Clean up')?.click();
    flushSync();
    await vi.advanceTimersByTimeAsync(14_999);
    expect(button('Cancel')?.disabled).toBe(true);
    expect(onClose).not.toHaveBeenCalled();
    await vi.advanceTimersByTimeAsync(1);
    flushSync();
    expect(document.body.textContent).toContain('Closing won’t cancel cleanup');
    expect(button('Clean up')).toBeUndefined();
    button('Close')?.click();
    expect(onClose).toHaveBeenCalledTimes(1);
    expect(queue).toHaveBeenCalledTimes(1);
  } finally {
    vi.useRealTimers();
  }
});
