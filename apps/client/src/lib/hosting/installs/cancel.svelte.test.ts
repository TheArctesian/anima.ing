// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { APPLY_PROGRESS } from '$lib/containers/containers.fixture';
import { installAnimations } from '$lib/forms/animations.fixture';
import type { ApplyCancel, ApplyStatus } from '../compose/api';
import { fakeHosting } from '../hosting.fixture';
import HostingList from '../HostingList.svelte';
import { HostingStore } from '../store.svelte';

let app: ReturnType<typeof mount> | undefined;
let store: HostingStore | undefined;

beforeEach(() => {
  installAnimations();
  vi.useFakeTimers({ now: Date.parse(APPLY_PROGRESS.queuedAt) + 12_000 });
});

afterEach(async () => {
  store?.stopFollowing();
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
  vi.useRealTimers();
});

const pulling: ApplyStatus = { id: 'apply-7', deviceId: 'm-nas', applicationId: 'app-7', state: 'running', reason: null, health: null, ...APPLY_PROGRESS, step: 'pull_and_start', cancellable: true };

async function open(answer: ApplyCancel): Promise<ReturnType<typeof vi.fn>> {
  const calls = fakeHosting();
  const cancel = vi.fn(async () => ({ ok: true as const, value: answer }));
  store = new HostingStore({ ...calls, apply: { ...calls.apply, status: () => Promise.resolve({ ok: true, value: pulling }), cancel } });
  app = mount(HostingList, { target: document.body, props: { store } });
  await store.load();
  store.follow(pulling, 'tracks');
  flushSync();
  return cancel;
}

const row = () => [...document.querySelectorAll('tr.install > *')].map((each) => each.textContent.replace(/\s+/g, ' ').trim()).filter(Boolean);

async function clickCancel(): Promise<void> {
  const button = [...document.querySelectorAll<HTMLButtonElement>('tr.install button')].find((each) => each.textContent.trim() === 'Cancel');
  button?.click();
  await vi.advanceTimersByTimeAsync(0);
  flushSync();
}

it('HOST-071, HOST-070: a pulling install shows its step and time, and Cancel ends it with nothing changed', async () => {
  const cancel = await open({ apply: { ...pulling, state: 'stopped', reason: 'cancelled', cancellable: false, cancel: 'CANCELLED' }, refusal: null });
  expect(row()).toEqual(['tracks Install from Anima', 'Pulling… 12 s', 'Log Cancel']);
  await vi.advanceTimersByTimeAsync(1000);
  flushSync();
  expect(row()[1]).toBe('Pulling… 13 s');
  await clickCancel();
  expect(cancel).toHaveBeenCalledWith('apply-7');
  expect(row()).toEqual(['tracks Install from Anima', 'Cancelled', 'Cancelled. Nothing changed on the machine.', 'Log Dismiss']);
});

it('HOST-070: a cancel after the start is refused, and the row says that it is too late', async () => {
  await open({ apply: { ...pulling, step: 'start', cancellable: false, cancel: 'REFUSED' }, refusal: 'PROJECT_STOPPED' });
  await clickCancel();
  expect(row()).toEqual(['tracks Install from Anima', 'Starting… 12 s', 'Too late to cancel: the new version is starting.', 'Log']);
});

it('HOST-070: on a machine too old to cancel a started install, the row says to update Anima', async () => {
  await open({ apply: { ...pulling, cancellable: false }, refusal: 'NOT_CANCELLABLE' });
  await clickCancel();
  expect(row()).toEqual(['tracks Install from Anima', 'Pulling… 12 s', 'Not cancelled: update Anima on this machine to cancel a started install.', 'Log']);
});
