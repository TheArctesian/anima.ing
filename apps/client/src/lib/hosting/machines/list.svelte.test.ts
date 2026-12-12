// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import { fakeCopies, type FakeCopies } from '$lib/model-copies/tests/copies.fixture';
import { fakeHosting, type FakeHosting } from '../hosting.fixture';
import MachineList from './MachineList.svelte';
import { MachineStore } from './store.svelte';

let app: ReturnType<typeof mount> | undefined;
let calls: FakeHosting;
let copies: FakeCopies;

beforeEach(() => {
  installAnimations();
  localStorage.clear();
  calls = fakeHosting();
  copies = fakeCopies();
});

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

async function open(): Promise<MachineStore> {
  const store = new MachineStore(calls, copies, () => Date.parse('2026-12-04T10:00:00Z'));
  app = mount(MachineList, { target: document.body, props: { store } });
  await store.load();
  flushSync();
  return store;
}

const cells = (row: number) => [...(document.querySelectorAll('tbody tr')[row]?.children ?? [])];
const words = (row: number) => cells(row).map((cell) => cell.textContent.trim());

it('HSE-016: lists each machine that can host by name, with the status words of the Devices page and a link to its Hosting page', async () => {
  await open();
  expect([0, 1, 2].map((row) => words(row).slice(0, 2).join(' | '))).toEqual(['mini | Down', 'nas | Up', 'pop-os | Up']);
  expect(document.querySelector('tbody a')?.getAttribute('href')).toMatch(/\/hosting\/machines\/m-mini$/);
});

it('HSE-017: each machine has the meters of the Devices list, its numbers of applications, models and volumes, and the age of its last reading', async () => {
  await open();
  const pop = cells(2);
  const meters = [...(pop[2]?.querySelectorAll('[role="meter"]') ?? [])].map((meter) => meter.getAttribute('aria-valuenow'));
  expect(meters).toEqual(['12', '40', '91']);
  // immich is one application of two containers, and watchtower one alone; two copies of models; three volumes.
  expect(words(2).slice(3)).toEqual(['2', '2', '3', '30 s ago']);
  expect(words(1).slice(3, 6)).toEqual(['1', '1', '1']);
  expect(cells(1)[6]?.querySelector('time')?.getAttribute('datetime')).toBe('2026-12-04T09:59:30Z');
  expect(words(1)[6]).toContain('Stale metrics');
  expect([...document.querySelectorAll('thead th')].map((head) => head.textContent.trim())).toEqual(['Machine', 'Status', 'Load', 'Applications', 'Models', 'Volumes', 'Latest reading']);
});

it('HSE-017: a machine that is down is not asked through SSH; its numbers say Not read and why, and its models are still counted', async () => {
  await open();
  expect(words(0).slice(2, 6)).toEqual(['Waiting for metrics', 'Not read', '0', 'Not read']);
  expect(words(0)[6]).toContain('No recent reading');
  expect(words(0)[6]).toContain('Stale metrics');
  expect(cells(0)[6]?.querySelector('time')).toBeNull();
  expect(cells(0)[3]?.getAttribute('title')).toBe('The machine is offline, so the hub cannot read it.');
  expect(calls.containersAsked).not.toContain('m-mini');
});

it('HSE-017: a machine whose Docker does not answer gives the words of the hub on its numbers', async () => {
  calls.failing['m-nas'] = 'Docker was not read: the device cannot be reached over SSH.';
  await open();
  expect(words(1).slice(3, 6)).toEqual(['Not read', '1', 'Not read']);
  expect(cells(1)[5]?.getAttribute('title')).toBe('Docker was not read: the device cannot be reached over SSH.');
});

it('HSE-016: a hub with no machine that can host says how to add one', async () => {
  calls.machines = () => Promise.resolve({ ok: true, value: [] });
  await open();
  expect(document.body.textContent).toContain('No devices with SSH enabled');
  expect(document.querySelector('table')).toBeNull();
});

it('HSE-016: a failed read gives the words of the hub and a retry', async () => {
  calls.machines = () => Promise.resolve({ ok: false, error: { code: 'UNAVAILABLE', message: 'The hub did not answer.' } });
  await open();
  expect(document.body.textContent).toContain('The hub did not answer.');
  expect([...document.querySelectorAll('button')].some((button) => button.textContent.includes('Retry'))).toBe(true);
});

it('HSE-021: the toolbar counts the machines that need you, finds a machine by name and sorts by processor, and the sort stays', async () => {
  const store = await open();
  expect([...document.querySelectorAll('[role="radio"]')].map((pill) => pill.textContent.replace(/\s+/g, ' ').trim())).toEqual(['All3', 'Needs you1']);
  store.sort.value = 'processor';
  flushSync();
  expect([0, 1, 2].map((row) => words(row)[0])).toEqual(['pop-os', 'nas', 'mini']);
  await store.load();
  flushSync();
  expect(store.sort.value).toBe('processor');
  expect(new MachineStore(calls, copies).sort.value).toBe('processor');
  store.search = 'NA';
  flushSync();
  expect(document.querySelectorAll('tbody tr')).toHaveLength(1);
  store.search = '';
  store.show = 'needs-you';
  flushSync();
  expect(words(0)[0]).toBe('mini');
});
