// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { RoutesStore } from '$lib/application-routes/store.svelte';
import { fakeCalls, NOW, route } from '$lib/application-routes/tests/routes.fixture';
import { installAnimations } from '$lib/forms/animations.fixture';
import type { HubError } from '$lib/hub/hub';
import { CONTAINERS, fakeHosting, MACHINES } from '../hosting.fixture';
import HostingList from '../HostingList.svelte';
import HostingOverview from '../overview/HostingOverview.svelte';
import { HostingStore } from '../store.svelte';

const UNSERVED: HubError = { code: 'unserved', message: 'The Hub must be updated.' };
const mounted: ReturnType<typeof mount>[] = [];

beforeEach(() => { installAnimations(); });

afterEach(async () => {
  for (const app of mounted.splice(0)) await unmount(app);
  document.body.replaceChildren();
});

async function open(hosting = fakeHosting(), routing = fakeCalls([])) {
  const store = new HostingStore(hosting);
  const routes = new RoutesStore(routing, false);
  mounted.push(mount(HostingOverview, { target: document.body, props: { hosting: store, routes, now: NOW, onshow: vi.fn() } }));
  mounted.push(mount(HostingList, { target: document.body, props: { store, routes, canReadUsage: true } }));
  await Promise.all([store.load(), routes.load()]);
  flushSync();
  return { store, routes };
}

const rows = () => [...document.querySelectorAll('tr[data-selection-id]')];
const buttons = () => [...document.querySelectorAll('button')];
const applicationCount = () => document.querySelector('.figures li:nth-child(2)')?.textContent;

it('H129: sorts across machines, opens all controls and links only matching machine and application routes', async () => {
  const calls = fakeHosting();
  calls.containers = (id) => Promise.resolve({ ok: true, value: (CONTAINERS[id] ?? []).map((c) =>
    c.composeProject ? { ...c, managedApplicationId: 'photos' } : c) });
  const routing = fakeCalls([
    route({ deviceId: 'm-pop', applicationId: 'photos', id: 'a/b', name: 'photos.test' }),
    route({ deviceId: 'm-nas', applicationId: 'photos', id: 'other-machine', name: 'other.test' }),
    route({ deviceId: 'm-pop', applicationId: 'other', id: 'other-app', name: 'wrong.test' }),
  ]);
  const { routes, store } = await open(calls, routing);
  expect(rows().map((row) => row.querySelector('th button span:last-child')?.textContent.trim())).toEqual(['immich', 'samba', 'watchtower']);
  expect(document.querySelector('tr[data-selection-id] a')?.getAttribute('href')).toBe('/hosting/routes?route=a%2Fb');
  expect(document.querySelectorAll('tr[data-selection-id] a')).toHaveLength(1);
  const trigger = document.querySelector<HTMLButtonElement>('button[aria-label="Details for samba on nas"]');
  trigger?.click();
  flushSync();
  expect(trigger?.getAttribute('aria-expanded')).toBe('true');
  expect(document.querySelector('button[aria-label="Log of samba"]')).not.toBeNull();
  expect(document.querySelector('button[aria-label="Details of samba"]')).not.toBeNull();
  routing.listFails = { code: 'CONFLICT', message: 'Routes not available.' };
  await routes.load();
  flushSync();
  expect(document.querySelector('tr[data-selection-id] a')).toBeNull();
  expect(rows()[0]?.textContent).toContain('Unavailable');
  store.view = 'containers';
  flushSync();
  expect(document.querySelectorAll('button[aria-label^="Log of"]')).toHaveLength(4);
});

it('H129: one older Hub notice identifies duplicate machine names and retries only affected reads', async () => {
  const calls = fakeHosting();
  const routing = fakeCalls([]);
  routing.listFails = UNSERVED;
  calls.machines = () => Promise.resolve({ ok: true, value: MACHINES.map((m) => ({ ...m, name: 'studio' })) });
  const original = calls.containers;
  const read = vi.fn<typeof calls.containers>((id) => id === 'm-pop' ? original(id) : Promise.resolve({ ok: false, error: UNSERVED }));
  calls.containers = read;
  await open(calls, routing);
  expect(applicationCount()).toContain('Partial');
  expect(applicationCount()).toContain('2');
  const notice = document.querySelector('summary')?.closest('details');
  expect(notice?.querySelector('summary')?.textContent).toContain('Hub update required for 2 machines');
  expect(notice?.textContent).toContain('m-mini');
  expect(notice?.textContent).toContain('m-nas');
  expect(notice?.textContent).not.toContain('m-pop');
  expect(notice?.textContent).toContain('Application routes');
  expect(document.body.textContent).not.toContain(UNSERVED.message);
  read.mockClear().mockImplementation(original);
  delete routing.listFails;
  notice?.querySelector('summary')?.click();
  notice?.querySelector('button')?.click();
  await vi.waitFor(() => expect(document.body.textContent).not.toContain('Hub update required'));
  expect(read.mock.calls.map(([id]) => id).sort()).toEqual(['m-mini', 'm-nas']);
  expect(routing.listAsked).toBe(2);
  expect(applicationCount()).not.toContain('Partial');
  expect(rows()).toHaveLength(3);
});

it('H129: unavailable inventory is never zero and other failure types remain distinct', async () => {
  const calls = fakeHosting();
  calls.containers = (id) => Promise.resolve({ ok: false, error: id === 'm-pop' ? UNSERVED : { code: 'CONFLICT', message: 'SSH refused.' } });
  await open(calls);
  expect(applicationCount()).toContain('Not read');
  expect(document.body.textContent).toContain('Hub update required for 1 machine');
  expect(document.body.textContent).toContain('SSH refused.');
  expect(buttons().some((button) => button.textContent.includes('Try again'))).toBe(true);
  expect(rows()).toHaveLength(0);
});


it('H129: a failed machine read leaves install receipts operable, without stale rows or warnings on another machine', async () => {
  const calls = fakeHosting();
  const { store } = await open(calls);
  calls.containers = () => Promise.resolve({ ok: false, error: UNSERVED });
  store.follow({ id: 'done', applicationId: 'done-app', deviceId: 'm-pop', state: 'done', reason: null, health: null }, 'Completed');
  store.follow({ id: 'a', applicationId: 'app', deviceId: 'm-pop', state: 'failed', reason: 'name_taken', health: null }, 'Pending');
  await store.refreshMachine('m-pop');
  flushSync();
  expect(document.body.textContent).not.toContain(UNSERVED.message);
  expect(document.querySelector('tr.install')?.textContent).toContain('Pending');
  expect(document.body.textContent).not.toContain('Completed');
  expect(buttons().some((button) => button.textContent.trim() === 'Log')).toBe(true);
  buttons().find((button) => button.textContent.trim() === 'Dismiss')?.click();
  flushSync();
  expect(document.querySelector('tr.install')).toBeNull();
  store.machine = 'm-nas';
  store.search = 'nothing-matches';
  flushSync();
  expect(document.querySelector('.empty')?.textContent).toContain('No matching applications');
  store.machine = '';
  store.search = '';
  store.view = 'containers';
  flushSync();
  expect(rows()).toHaveLength(1);
  expect(document.querySelector('[data-value="all"]')?.textContent).toContain('1');
});

it('HSE-021: clearing active filters restores the same view and sort and focuses its own search', async () => {
  const { store } = await open();
  store.view = 'containers';
  store.sort.value = 'state';
  store.search = 'missing';
  store.machine = 'm-pop';
  store.show = 'needs-you';
  flushSync();
  const clear = buttons().find(button => button.textContent.trim() === 'Clear filters');
  expect(clear).toBeDefined();
  clear?.click();
  flushSync();
  expect([store.search, store.machine, store.show]).toEqual(['', '', 'all']);
  expect([store.view, store.sort.value]).toEqual(['containers', 'state']);
  expect(document.activeElement).toBe(document.querySelector('input[type=search]'));
  expect(rows()).toHaveLength(4);
  expect(document.querySelector('.empty')).toBeNull();
});

it('HSE-021: an unavailable inventory is not a search miss', async () => {
  const calls = fakeHosting();
  calls.containers = () => Promise.resolve({ ok: false, error: UNSERVED });
  const { store } = await open(calls);
  store.search = 'missing';
  flushSync();
  expect(document.querySelector('.empty')?.textContent).toContain('Inventory unavailable for this selection.');
  expect(buttons().some(button => button.textContent.includes('Clear filters'))).toBe(false);
});

it('HSE-021: an empty fleet keeps the no-machines explanation even with a search', async () => {
  const calls = fakeHosting();
  calls.machines = () => Promise.resolve({ ok: true, value: [] });
  const { store } = await open(calls);
  store.search = 'missing';
  flushSync();
  expect(document.querySelector('.empty')?.textContent).toContain('No machines available.');
  expect(buttons().some(button => button.textContent.includes('Clear filters'))).toBe(false);
});
