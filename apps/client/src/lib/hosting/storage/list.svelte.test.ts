// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import { fakeHosting, type FakeHosting } from '../hosting.fixture';
import { VolumeStore } from './store.svelte';
import VolumeList from './VolumeList.svelte';

let app: ReturnType<typeof mount> | undefined;
let calls: FakeHosting;

beforeEach(() => {
  installAnimations();
  localStorage.clear();
  calls = fakeHosting();
});

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

async function open(machineDetail = false): Promise<VolumeStore> {
  const store = new VolumeStore(calls);
  app = mount(VolumeList, { target: document.body, props: { store, machineDetail } });
  await store.load();
  flushSync();
  return store;
}

const text = (selector: string) => [...document.querySelectorAll(selector)].map((each) => each.textContent.replace(/\s+/g, ' ').trim());
const cells = () => [...document.querySelectorAll('tbody tr:not(.group)')].map((row) => [...row.children].map((cell) => cell.textContent.replace(/\s+/g, ' ').trim()).join(' | '));

it('HSE-015: reads the volumes of each machine and shows one group for each, with Compose display names where available and a mark on a volume that nothing uses', async () => {
  await open();
  expect(calls.storageAsked.toSorted()).toEqual(['m-mini', 'm-nas', 'm-pop']);
  expect(calls.containersAsked.toSorted()).toEqual(['m-mini', 'm-nas', 'm-pop']);
  expect(text('tr.group th .name')).toEqual(['mini', 'nas', 'pop-os']);
  expect(text('tr.group th .summary')).toEqual(['Down', 'Up', '1 volume, 1 not used', 'Up', '3 volumes, 1 not used']);
  expect(cells()).toEqual([
    'samba-shares | Not used | 0B',
    'immich_pgdata | immich | 1.2GB',
    'old-photos | Not used | 38.4GB',
    'watchtower-cache Driver nfs | watchtower | 12kB',
  ]);
});

it('H104: Storage links to the machine and shows Docker-reported zero separately from an absent category', async () => {
  const storage = calls.storage;
  calls.storage = async (id) => {
    const result = await storage(id);
    if (id === 'm-pop' && result.ok) {
      result.value.usage.push({ type: 'Containers', totalCount: 0, activeCount: 0, size: '0B', reclaimable: '0B' });
    }
    return result;
  };
  await open();
  const machine = document.querySelector('a[href="/hosting/machines/m-pop"]')?.closest('th');
  const usage = machine?.querySelector('details');
  expect(usage?.open).toBe(false);
  usage?.querySelector('summary')?.click();
  expect(usage?.open).toBe(true);
  expect([...usage?.querySelectorAll('.categories div') ?? []].map((category) => [...category.children].map((entry) => entry.textContent))).toEqual([
    ['Images', 'Not reported'],
    ['Containers', '0B', 'Reclaimable 0B', '0 total, 0 active'],
    ['Local Volumes', '39.6GB', 'Reclaimable 38.4GB (96%)', '3 total, 2 active'],
    ['Build Cache', 'Not reported'],
  ]);
});

it('H105: the Not used filter excludes unknown and mismatched observations', async () => {
  const storage = calls.storage;
  calls.storage = async (id) => {
    const result = await storage(id);
    if (id === 'm-pop' && result.ok) {
      return { ok: true, value: { ...result.value, volumes: [
        ...result.value.volumes,
        { name: 'unknown', driver: 'local', size: 'N/A', containerCount: null, containers: [] },
        { name: 'changed', driver: 'local', size: '12kB', containerCount: 0, containers: ['observed'] },
      ] } };
    }
    return result;
  };
  const store = await open();
  expect(cells()).toContain('unknown | Not known | N/A');
  expect(cells()).toContain('changed | Reports disagree | 12kB');
  store.show = 'not-used';
  flushSync();
  expect(text('tbody tr:not(.group) th')).toEqual(['samba-shares', 'old-photos']);
});

it('HSE-015: a machine that does not answer shows why in its group, and the other machines still show their volumes', async () => {
  calls.failing['m-nas'] = 'The device has no SSH credential.';
  await open();
  expect(text('tr.group th')).toContain('nas Up Retry storage The device has no SSH credential.');
  expect(text('tr.group .problem')).toEqual(['The device has no SSH credential.']);
  expect(text('tbody tr:not(.group) th')).toEqual(['immich_pgdata', 'old-photos', 'watchtower-cache Driver nfs']);
});

it('HSE-015: the field finds a volume by its name or by what uses it, on all machines', async () => {
  const store = await open();
  store.search = 'immich';
  flushSync();
  expect(text('tr.group th .name')).toEqual(['pop-os']);
  expect(text('tbody tr:not(.group) th')).toEqual(['immich_pgdata']);
  store.search = 'shares';
  flushSync();
  expect(text('tbody tr:not(.group) th')).toEqual(['samba-shares']);
});

it('HSE-021: the pill Not used, Machine and the sort by size narrow and order the volumes, and the sort stays for the next list', async () => {
  const store = await open();
  expect(text('[role="radio"]')).toEqual(['All4', 'Not used2']);
  store.show = 'not-used';
  flushSync();
  expect(text('tbody tr:not(.group) th')).toEqual(['samba-shares', 'old-photos']);
  store.show = 'all';
  store.machine = 'm-pop';
  store.sort.value = 'size';
  flushSync();
  expect(text('tr.group th .name')).toEqual(['pop-os']);
  expect(text('tbody tr:not(.group) th')).toEqual(['old-photos', 'immich_pgdata', 'watchtower-cache Driver nfs']);
  expect(new VolumeStore(calls).sort.value).toBe('size');
});

it('H149: a filter miss keeps failed reports visible and offers a reset', async () => {
  calls.failing['m-nas'] = 'No report.';
  const store = await open();
  store.search = 'name-not-present';
  flushSync();
  expect(document.body.textContent).toContain('No resources match in the available reports.');
  expect(document.body.textContent).toContain('Machine reports unavailable across the fleet');
  const clear = [...document.querySelectorAll('button')].find((button) => button.textContent.includes('Clear filters'));
  clear?.click();
  flushSync();
  expect(store.search).toBe('');
  expect(cells().length).toBeGreaterThan(0);
});

it('H149: review needs a fresh storage report and excludes Android and known setup failures', async () => {
  calls.failing['m-nas'] = 'No report.';
  const store = new VolumeStore(calls);
  const unexpected = async (): Promise<never> => { throw new Error('No cleanup calls expected'); };
  const cleanUp = { pending: () => undefined, queue: unexpected, storage: unexpected, status: unexpected };
  app = mount(VolumeList, { target: document.body, props: { store, cleanUp } });
  await store.load();
  const shown = () => {
    flushSync();
    return [...document.querySelectorAll('.review button')].map((node) => node.getAttribute('aria-label'));
  };
  // Storage normally omits setup fields. Only the operator review opens after a successful read.
  expect(shown()).toContain('Review cleanup on pop-os');
  expect(shown()).not.toContain('Review cleanup on nas');
  const reload = store.load();
  expect(shown()).toEqual([]);
  await reload;
  store.places = store.places.map((place) => place.id === 'm-pop' ? { ...place, androidNode: true }
    : { ...place, setup: { enabled: false, credentialStored: false, acceptedHostKey: false } });
  expect(shown()).toEqual([]);
});

it('H166: links unique image sizes to the table, filters and full detail without double counting tags', async () => {
  const storage = calls.storage;
  calls.storage = async (id) => {
    const result = await storage(id);
    const image = { id: 'one', repository: 'example/image', tag: 'v1', size: '7GB', sharedSize: '6GB', uniqueSize: '1GB', created: '', containerCount: 1, containers: ['app'] };
    if (id === 'm-pop' && result.ok) result.value.images.push(image, { ...image, tag: 'latest' });
    return result;
  };
  const store = await open();
  store.show = 'images';
  flushSync();
  const tiles = document.querySelectorAll<HTMLButtonElement>('.chart button');
  expect(tiles).toHaveLength(1);
  expect(tiles[0]?.textContent).toContain('1GB');
  expect(cells()).toHaveLength(2);
  tiles[0]?.click();
  flushSync();
  expect(text('.inspect[aria-pressed=true]')).toEqual(['example/image:latest']);
  document.querySelector<HTMLButtonElement>('.full-link')?.click();
  flushSync();
  expect(text('.report')).toEqual([expect.stringContaining('6GB')]);
  store.show = 'volumes';
  flushSync();
  expect(text('.report')).toEqual([]);
});

it('H166: unknown, malformed and zero sizes stay in the table without invented areas', async () => {
  const storage = calls.storage;
  calls.storage = async (id) => {
    const result = await storage(id);
    if (id === 'm-pop' && result.ok) for (const [index, volume] of result.value.volumes.entries()) volume.size = ['N/A', '2..1GB', '0B'][index] ?? '';
    return result;
  };
  const store = await open();
  store.machine = 'm-pop';
  flushSync();
  expect(text('.chart button')).toEqual([]);
  expect(cells()).toHaveLength(3);
  document.querySelector<HTMLButtonElement>('.inspect')?.click();
  flushSync();
  expect(document.querySelector('.report a')?.getAttribute('href')).toContain('?volume=immich_pgdata');
});
