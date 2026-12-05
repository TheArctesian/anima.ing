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
  const found = [...document.querySelectorAll('button')].find((element) => element.textContent.trim() === label);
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

async function settle(): Promise<void> {
  for (let i = 0; i < 4; i += 1) await Promise.resolve();
  flushSync();
}

it('HSE-026: names the volumes that go and queues the removal only after the exact name is typed', async () => {
  const hosting = fakeHosting();
  const queue = vi.spyOn(hosting.removal, 'queue');
  mounted = mount(RemoveApplication, { target: document.body, props: { store: new HostingStore(hosting), machineId: 'm-pop', machineName: 'pop-os', row: immich('app-1') } });

  button('Remove').click();
  await settle();
  expect(document.body.textContent).toContain('Volumes: immich_pgdata, with their data.');
  const [volumes] = document.querySelectorAll<HTMLInputElement>('input[type="checkbox"]');
  volumes?.click();
  flushSync();
  expect(document.querySelector('dd.gone')?.textContent).toContain('immich_pgdata');

  button('Remove immich').click();
  await settle();
  expect(queue).not.toHaveBeenCalled();
  const name = document.querySelector<HTMLInputElement>('input[type="text"]');
  if (name === null) throw new Error('Missing name field');
  name.value = 'immich';
  name.dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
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
  expect(document.body.textContent).toContain('/srv/immich');
  expect([...document.querySelectorAll('button')].some((element) => element.textContent.trim() === 'Remove immich')).toBe(false);
  expect(hosting.storageAsked).toEqual([]);
});
