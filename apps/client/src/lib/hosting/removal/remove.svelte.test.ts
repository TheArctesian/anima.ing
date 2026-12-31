// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import { CONTAINERS, MACHINES, fakeHosting } from '../hosting.fixture';
import { placeGroups } from '../list';
import { HostingStore } from '../store.svelte';
import RemoveApplication from './RemoveApplication.svelte';

let mounted: ReturnType<typeof mount> | undefined;

beforeEach(installAnimations);

afterEach(async () => {
  if (mounted !== undefined) await unmount(mounted);
  mounted = undefined;
  document.body.replaceChildren();
  vi.useRealTimers();
});

function button(label: string): HTMLButtonElement {
  const found = [...document.querySelectorAll('button')].find(element => {
    const active = element.querySelector('[aria-hidden="false"]') ?? element;
    return active.textContent.trim() === label;
  });
  if (found === undefined) throw new Error(`Missing button ${label}`);
  return found;
}

function immich(managed: string | null) {
  const machine = MACHINES.find((place) => place.id === 'm-pop');
  if (machine === undefined) throw new Error('Missing machine');
  const containers = (CONTAINERS['m-pop'] ?? []).map((container) => ({ ...container, managedApplicationId: container.composeProject === 'immich' ? managed : null }));
  const rows = placeGroups([{ ...machine, status: 'ready', problem: '', containers, updates: [] }], { search: '', machine: '', show: 'all', view: 'applications' })[0]?.rows ?? [];
  const row = rows.find((found) => found.name === 'immich');
  if (row === undefined) throw new Error('Missing row');
  return row;
}

function typeName(): void {
  const name = document.querySelector<HTMLInputElement>('input[type="text"]');
  if (name === null) throw new Error('Missing name field');
  name.value = 'immich';
  name.dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
}

async function settle(): Promise<void> {
  for (let i = 0; i < 4; i += 1) await Promise.resolve();
  flushSync();
}

it('H88 replaces guessed volumes with observed impact and retains the existing typed operator confirmation', async () => {
  const hosting = fakeHosting();
  const queue = vi.spyOn(hosting.removal, 'queue');
  const review = vi.spyOn(hosting.removal, 'review');
  mounted = mount(RemoveApplication, { target: document.body, props: { store: new HostingStore(hosting), machineId: 'm-pop', machineName: 'pop-os', row: immich('app-1') } });

  button('Remove').click();
  await settle();
  expect(review).toHaveBeenCalledExactlyOnceWith('m-pop', 'app-1');
  expect(document.body.textContent).toContain('photos.example.test');
  expect(document.body.textContent).toContain('Exact purge ownership is unknown');
  expect(document.body.textContent).not.toContain('immich_pgdata');
  expect(hosting.storageAsked).toEqual([]);
  expect([...document.querySelectorAll<HTMLInputElement>('input[type="checkbox"]')].map((input) => input.checked)).toEqual([false, false]);
  const [volumes] = document.querySelectorAll<HTMLInputElement>('input[type="checkbox"]');
  volumes?.click();
  flushSync();

  button('Remove immich').click();
  await settle();
  expect(queue).not.toHaveBeenCalled();
  typeName();
  button('Remove immich').click();
  await settle();
  expect(queue).toHaveBeenCalledExactlyOnceWith({ applicationId: 'app-1', volumes: true, images: false });
  expect(document.body.textContent).toContain('Queued for the machine.');
});

it('HSE-026: an application that Anima did not install says how to remove it and has no Remove', async () => {
  const hosting = fakeHosting();
  mounted = mount(RemoveApplication, { target: document.body, props: { store: new HostingStore(hosting), machineId: 'm-pop', machineName: 'pop-os', row: immich(null) } });

  button('Remove').click();
  await settle();
  expect(document.body.textContent).toContain('Anima did not install immich');
  expect(document.body.textContent).toContain('in its project folder');
  expect(document.body.textContent).not.toContain('/srv/immich');
  expect([...document.querySelectorAll('button')].some((element) => element.textContent.trim() === 'Remove immich')).toBe(false);
  expect(hosting.storageAsked).toEqual([]);
});

it.each([
  { id: '' },
  { id: '  ' },
  { volumes: true },
  { images: true },
])('H88 leaves an invalid initial receipt unresolved (%j)', async (changed) => {
  const hosting = fakeHosting();
  const queue = vi.spyOn(hosting.removal, 'queue').mockResolvedValue({
    ok: true,
    value: { id: 'removal-1', applicationId: 'app-1', deviceId: 'm-pop', state: 'queued', reason: null, volumes: false, images: false, removed: null, ...changed },
  });
  const status = vi.spyOn(hosting.removal, 'status');
  mounted = mount(RemoveApplication, { target: document.body, props: { store: new HostingStore(hosting), machineId: 'm-pop', machineName: 'pop-os', row: immich('app-1') } });
  button('Remove').click();
  await settle();
  typeName();
  button('Remove immich').click();
  await settle();
  expect(document.body.textContent).toContain('The returned receipt did not match this removal request.');
  expect([...document.querySelectorAll('[role=dialog] button')].some((element) => element.textContent.trim() === 'Remove immich')).toBe(false);
  expect(queue).toHaveBeenCalledTimes(1);
  expect(status).not.toHaveBeenCalled();
});

it('H88 re-reads an existing exact receipt, then preserves the reported counts until Close', async () => {
  vi.useFakeTimers();
  const hosting = fakeHosting();
  const queue = vi.spyOn(hosting.removal, 'queue');
  const status = vi.spyOn(hosting.removal, 'status')
    .mockResolvedValueOnce({
      ok: true,
      value: { id: 'wrong-receipt', applicationId: 'app-1', deviceId: 'm-pop', state: 'done', reason: null, volumes: false, images: false, removed: null },
    })
    .mockResolvedValueOnce({
      ok: true,
      value: { id: 'removal-1', applicationId: 'app-1', deviceId: 'm-pop', state: 'done', reason: null, volumes: true, images: true, removed: null },
    });
  mounted = mount(RemoveApplication, { target: document.body, props: { store: new HostingStore(hosting), machineId: 'm-pop', machineName: 'pop-os', row: immich('app-1') } });
  button('Remove').click();
  await settle();
  typeName();
  button('Remove immich').click();
  await settle();
  button('Close').click();
  await settle();
  button('Remove').click();
  await settle();
  expect(document.body.textContent).toContain('removal-1');
  expect(queue).toHaveBeenCalledTimes(1);
  await vi.advanceTimersByTimeAsync(2500);
  await settle();
  expect(document.body.textContent).toContain('The latest state of this receipt is unavailable.');
  expect(document.body.textContent).not.toContain('wrong-receipt');
  const retry = button('Check again');
  retry.click();
  flushSync();
  expect(button('Reading receipt')).toBe(retry);
  expect(document.body.textContent).not.toContain('Check it again.');
  expect(retry.getAttribute('aria-busy')).toBe('true');
  retry.click();
  await settle();
  expect(button('Check again')).toBe(retry);
  expect(document.body.textContent).toContain('The latest state of this receipt is unavailable.');
  button('Check again').click();
  await settle();
  expect(status.mock.calls).toEqual([['removal-1'], ['removal-1'], ['removal-1']]);
  expect(queue).toHaveBeenCalledExactlyOnceWith({ applicationId: 'app-1', volumes: false, images: false });
  expect(document.body.textContent).toContain('Removed 2 containers, 1 network.');
  expect(hosting.containersAsked).toEqual([]);
  button('Close').click();
  await settle();
  expect(hosting.containersAsked).toEqual(['m-pop']);
});

it('H88 retains an unacknowledged submission when the same application is reopened on another machine', async () => {
  const hosting = fakeHosting();
  const queue = vi.spyOn(hosting.removal, 'queue')
    .mockResolvedValue({ ok: false, error: { code: 'unreachable', message: 'No response.' } });
  const status = vi.spyOn(hosting.removal, 'status');
  mounted = mount(RemoveApplication, { target: document.body, props: { store: new HostingStore(hosting), machineId: 'm-pop', machineName: 'pop-os', row: immich('app-1') } });
  button('Remove').click();
  await settle();
  typeName();
  button('Remove immich').click();
  await settle();
  expect(document.body.textContent).toContain('Check application History before submitting another removal.');
  button('Close').click();
  await settle();
  await unmount(mounted);
  mounted = mount(RemoveApplication, { target: document.body, props: { store: new HostingStore(hosting), machineId: 'm-other', machineName: 'other', row: immich('app-1') } });
  button('Remove').click();
  await settle();
  expect(document.body.textContent).toContain('Check application History before submitting another removal.');
  expect([...document.querySelectorAll('[role=dialog] button')].some((element) => element.textContent.trim() === 'Remove immich')).toBe(false);
  expect(queue).toHaveBeenCalledTimes(1);
  expect(status).not.toHaveBeenCalled();
});
