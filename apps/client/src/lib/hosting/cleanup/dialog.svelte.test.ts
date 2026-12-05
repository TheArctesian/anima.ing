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

it('queues the chosen kinds, never volumes, and reads the clean-up until it ends', async () => {
  const queue = vi.fn<CleanUpCalls['queue']>(async (input) => ({ ok: true, value: { ...queued, what: input.what } }));
  const status = vi.fn<CleanUpCalls['status']>(async () => ({ ok: true, value: { ...queued, state: 'done', removed: { containers: { count: 2 }, networks: null, images: null } } as PruneStatus }));
  const calls: CleanUpCalls = { queue, status, storage: async () => ({ ok: false, error: { message: 'no' } }) as never };
  mounted = mount(CleanUpDialog, { target: document.body, props: { calls, machine: { id: 'd1', name: 'nas' }, onClose: vi.fn(), every: 1 } });
  flushSync();
  document.querySelector<HTMLInputElement>('input[value=IMAGES]')?.click();
  flushSync();
  [...document.querySelectorAll('button')].find((b) => b.textContent.trim() === 'Clean up')?.click();
  await vi.waitFor(() => { expect(document.body.textContent).toContain('2 containers removed'); });
  expect(queue).toHaveBeenCalledWith({ deviceId: 'd1', what: ['CONTAINERS', 'NETWORKS'] });
});
