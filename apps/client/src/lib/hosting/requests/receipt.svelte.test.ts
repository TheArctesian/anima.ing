// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import InstallReceipt from './InstallReceipt.svelte';
import type { InstallObservation } from './api';

vi.mock('motion', async (importOriginal) => ({
  ...(await importOriginal<typeof import('motion')>()),
  animate: (await import('$lib/motion/engine.fixture')).fakeRun,
}));

const operation = { id: 'operation-1', applicationId: 'app-1', deviceId: 'device-1' };
let app: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  vi.useRealTimers();
  document.body.replaceChildren();
});

async function open(observe: () => Promise<InstallObservation | null>): Promise<void> {
  installAnimations();
  vi.useFakeTimers();
  app = mount(InstallReceipt, { target: document.body, props: { id: operation.id, applicationId: operation.applicationId, observe } });
  flushSync();
  await vi.advanceTimersByTimeAsync(0);
  flushSync();
}

const outcomes = () => [...document.querySelectorAll('[aria-live] dd')].map((element) => element.textContent);

it('keeps completion and unhealthy status distinct after a terminal read', async () => {
  const observe = vi.fn(async () => ({ ...operation, state: 'done', health: 'unhealthy' }));
  await open(observe);
  expect(outcomes()).toEqual(['Completed', 'Unhealthy']);
  expect(document.body.textContent).toContain(operation.id);
  expect(document.body.textContent).toContain(operation.applicationId);
  await vi.advanceTimersByTimeAsync(4000);
  expect(observe).toHaveBeenCalledTimes(1);
});

it('preserves the last confirmed read until retry, without inventing health', async () => {
  const observe = vi.fn<() => Promise<InstallObservation | null>>()
    .mockResolvedValueOnce({ ...operation, state: 'running', health: null })
    .mockResolvedValueOnce(null)
    .mockResolvedValueOnce({ ...operation, state: 'failed', health: 'unknown' });
  await open(observe);
  await vi.advanceTimersByTimeAsync(2000);
  flushSync();
  expect(outcomes()).toEqual(['Running', 'Unavailable']);
  expect(document.body.textContent).toContain('last confirmed state');
  document.querySelector('button')?.click();
  flushSync();
  await vi.advanceTimersByTimeAsync(0);
  flushSync();
  expect(outcomes()).toEqual(['Failed', 'Unknown']);
  expect(document.querySelector('button')).toBeNull();
  expect(observe).toHaveBeenCalledTimes(3);
});

it('keeps progress explicitly stale through a failed manual retry and resumes polling on recovery', async () => {
  const observe = vi.fn<() => Promise<InstallObservation | null>>()
    .mockResolvedValueOnce({ ...operation, state: 'running', health: 'not_waited' })
    .mockResolvedValueOnce(null)
    .mockResolvedValueOnce(null)
    .mockResolvedValueOnce({ ...operation, state: 'finishing', health: null })
    .mockResolvedValueOnce({ ...operation, state: 'done', health: 'healthy' });
  await open(observe);
  await vi.advanceTimersByTimeAsync(2000);
  flushSync();
  const retry = document.querySelector('button');
  if (!retry) throw new Error('Missing retry action');
  retry.focus();
  retry.click();
  flushSync();
  expect(retry.getAttribute('aria-busy')).toBe('true');
  retry.click();
  await vi.advanceTimersByTimeAsync(4000);
  flushSync();
  expect(outcomes()).toEqual(['Running', 'Health check was not awaited']);
  expect(document.querySelector('[role="status"]')?.textContent).toContain('last confirmed state');
  expect(document.activeElement).toBe(retry);
  expect(observe).toHaveBeenCalledTimes(3);
  retry.click();
  flushSync();
  await vi.advanceTimersByTimeAsync(0);
  flushSync();
  expect(outcomes()).toEqual(['Finishing', 'Unavailable']);
  expect(document.querySelector('[role="status"]')).toBeNull();
  await vi.advanceTimersByTimeAsync(4000);
  flushSync();
  expect(outcomes()).toEqual(['Completed', 'Healthy']);
  expect(observe).toHaveBeenCalledTimes(5);
});

it('offers a safe retry after a rejected first read without exposing transport errors', async () => {
  const observe = vi.fn<() => Promise<InstallObservation | null>>()
    .mockRejectedValueOnce(new Error('transport detail'))
    .mockResolvedValueOnce({ ...operation, state: 'stopped', health: null });
  await open(observe);
  expect(outcomes()).toEqual(['Unavailable', 'Unavailable']);
  expect(document.body.textContent).not.toContain('transport detail');
  document.querySelector('button')?.click();
  flushSync();
  await vi.advanceTimersByTimeAsync(4000);
  flushSync();
  expect(outcomes()).toEqual(['Stopped', 'Unavailable']);
  expect(observe).toHaveBeenCalledTimes(2);
});
