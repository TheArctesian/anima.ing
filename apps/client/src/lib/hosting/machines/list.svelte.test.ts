// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it } from 'vitest';
import { container } from '$lib/containers/containers.fixture';
import scenario from '../../../../../../crates/anima-cli/tests/it/hosting/readiness.json';
import { installAnimations } from '$lib/forms/animations.fixture';
import { fakeCopies, type FakeCopies } from '$lib/model-copies/tests/copies.fixture';
import { fakeHosting, MACHINES, type FakeHosting } from '../hosting.fixture';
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

it('HSE-016: lists each device by name, with the status words of the Devices page and a link to its Hosting page', async () => {
  await open();
  expect([0, 1, 2].map((row) => [words(row)[0], cells(row)[1]?.querySelector('.state')?.textContent.trim()].join(' | '))).toEqual(['mini | Down', 'nas | Up', 'pop-os | Up']);
  expect(document.querySelector('tbody a')?.getAttribute('href')).toMatch(/\/hosting\/machines\/m-mini$/);
});

it('HSE-017: each machine has the meters of the Devices list, its numbers of applications, models and volumes, and the age of its last reading', async () => {
  await open();
  const pop = cells(2);
  const meters = [...(pop[3]?.querySelectorAll('[role="meter"]') ?? [])].map((meter) => meter.getAttribute('aria-valuenow'));
  expect(meters).toEqual(['12', '40', '91']);
  // immich is one application of two containers, and watchtower one alone; two copies of models; three volumes.
  expect(words(2).slice(4, 7)).toEqual(['2', '2', '3']);
  expect(words(2)[1]).toContain('Latest reading 30 s ago');
  expect(words(1).slice(4, 7)).toEqual(['1', '1', '1']);
  expect(cells(1)[1]?.querySelector('time')?.getAttribute('datetime')).toBe('2026-12-04T09:59:30Z');
  expect(words(1)[1]).toContain('Stale metrics');
  expect([...document.querySelectorAll('thead th')].map((head) => head.textContent.trim())).toEqual(['Machine', 'Status', 'Hosting readiness', 'Load', 'Applications', 'Models', 'Volumes']);
});

it('HSE-017: a machine that is down is not asked through SSH; its numbers say Not read and why, and its models are still counted', async () => {
  await open();
  expect(words(0).slice(3, 7)).toEqual(['Waiting for metrics', 'Not read', '0', 'Not read']);
  expect(words(0)[1]).toContain('No recent reading');
  expect(words(0)[1]).toContain('Stale metrics');
  expect(cells(0)[1]?.querySelector('time')).toBeNull();
  expect(cells(0)[4]?.getAttribute('title')).toBe('The machine is offline, so the hub cannot read it.');
  expect(calls.containersAsked).not.toContain('m-mini');
});

it('HSE-017: a machine whose Docker does not answer gives the words of the hub on its numbers', async () => {
  calls.failing['m-nas'] = 'Docker was not read: the device cannot be reached over SSH.';
  await open();
  expect(words(1).slice(4, 7)).toEqual(['Not read', '1', 'Not read']);
  expect(cells(1)[6]?.getAttribute('title')).toBe('Docker was not read: the device cannot be reached over SSH.');
});

it('HSE-016: an empty device inventory says how to add one', async () => {
  calls.machines = () => Promise.resolve({ ok: true, value: [] });
  await open();
  expect(document.body.textContent).toContain('No devices to show');
  expect(document.querySelector('table')).toBeNull();
});

it('HSE-016: a failed read gives the words of the hub and a retry', async () => {
  calls.machines = () => Promise.resolve({ ok: false, error: { code: 'UNAVAILABLE', message: 'The hub did not answer.' } });
  await open();
  expect(document.body.textContent).toContain('The hub did not answer.');
  expect([...document.querySelectorAll('button')].some((button) => button.textContent.includes('Try again'))).toBe(true);
});

it('HSE-021: the toolbar counts the machines that need you, finds a machine by name and sorts by processor, and the sort stays', async () => {
  const store = await open();
  expect([...document.querySelectorAll('[role="radio"]')].map((pill) => pill.textContent.replace(/\s+/g, ' ').trim())).toEqual(['All3', 'Needs you1', 'Docker readable2']);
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


it('H66: a pasted machine ID selects its row even if a name contains the ID', async () => {
  const id = '0190a000-0000-7000-8002-000000000181';
  const fleet = MACHINES.map((machine) => {
    if (machine.id === 'm-pop') return { ...machine, name: 'Nas', id };
    if (machine.id === 'm-mini') return { ...machine, name: id };
    return machine;
  });
  calls.machines = () => Promise.resolve({ ok: true, value: fleet });
  const store = await open();
  store.sort.value = 'processor';
  store.search = 'nas';
  flushSync();
  expect([...document.querySelectorAll('tbody code')].map((node) => node.textContent)).toEqual([id, 'm-nas']);
  store.search = '0000';
  flushSync();
  expect(document.querySelectorAll('tbody tr')).toHaveLength(1);
  expect(words(0)[0]).toBe(id);
  store.search = `  ${id.toUpperCase()}  `;
  flushSync();
  expect(document.querySelectorAll('tbody tr')).toHaveLength(1);
  expect(cells(0)[0]?.querySelector('a')?.getAttribute('href')).toMatch(`/hosting/machines/${id}`);
  store.show = 'needs-you';
  flushSync();
  expect(document.querySelectorAll('tbody tr')).toHaveLength(0);
});

it('H66: a missing device ID cannot match an unrelated machine name', async () => {
  const missing = '0190a000-0000-7000-8002-000000000181';
  const fleet = MACHINES.map((machine) => ({ ...machine, name: machine.id === 'm-nas' ? missing : `host-${missing}` }));
  calls.machines = () => Promise.resolve({ ok: true, value: fleet });
  const store = await open();
  store.search = missing;
  flushSync();
  expect(document.querySelectorAll('tbody tr')).toHaveLength(0);
});

it('H68 counts online devices, Docker reads and recent Compose advertisements independently', async () => {
  calls.machines = () => Promise.resolve({ ok: true, value: scenario.machines.map(({ device }) => ({
    id: device.id, name: device.name, state: 'UP',
    setup: { enabled: device.ssh.enabled, credentialStored: device.ssh.credentialStored, acceptedHostKey: device.ssh.hostKey !== null },
  })) });
  calls.containers = (id) => {
    calls.containersAsked.push(id);
    const observation = scenario.machines.find(({ device }) => device.id === id)?.docker;
    if (observation?.state === 'observed') return Promise.resolve({ ok: true, value: (observation.value ?? 0) > 0 ? [container({})] : [] });
    return Promise.resolve({ ok: false, error: { code: 'CONFLICT', message: observation?.reason ?? 'Unexpected probe' } });
  };
  calls = { ...calls, apply: { ...calls.apply, targets: () => Promise.resolve({ ok: true, value: scenario.machines
    .filter((machine) => machine.composeAdvertisement).map(({ device }) => ({ id: device.id, name: device.name })) }) } };
  await open();
  const facts = [...document.querySelectorAll('[aria-label="Hosting readiness"] dd')].map((term) => term.textContent.trim());
  expect(facts).toEqual(['7 of 7', '2', '3']);
  expect(words(1)[2]).toContain('Docker readable');
  expect(words(1)[2]).toContain('No recent advertisement');
  expect(words(4)[2]).toContain('Docker unavailable');
  expect(words(4)[2]).toContain('Recently advertised');
  // H226: gum has a credential and no accepted host key; its daemon still advertises Compose.
  expect(words(6)[2]).toContain('Docker not checked');
  expect(words(6)[2]).toContain('Recently advertised');
  for (const name of ['cedar', 'dune', 'gum']) {
    const id = scenario.machines.find(({ device }) => device.name === name)?.device.id;
    expect(calls.containersAsked).not.toContain(id);
    expect(calls.storageAsked).not.toContain(id);
  }
});

it('M6-4: an online Android node without SSH does not need Docker setup', async () => {
  calls.machines = () => Promise.resolve({ ok: true, value: [{ id: 'phone', name: 'Galaxy', state: 'UP',
    androidNode: true, metricsSource: 'DAEMON', setup: { enabled: false, credentialStored: false, acceptedHostKey: false } }] });
  const store = await open();
  store.tallies = {
    phone: {
      applications: { kind: 'counted', count: 2 },
      models: { kind: 'reading' },
      volumes: { kind: 'reading' },
    },
  };
  flushSync();
  expect(document.querySelector('tbody td.count')?.textContent).toBe('2');
  expect(document.querySelector('[aria-label="Hosting readiness"] div:nth-child(2) dd')?.textContent).toBe('0');
  expect(document.querySelector('tbody')?.textContent).toContain('Android · On-device workloads');
  expect([...document.querySelectorAll('tbody td.count')].map((cell) => cell.getAttribute('data-label'))).toEqual(['Applications', 'Models', 'Volumes']);
  expect(document.querySelector('tbody')?.textContent).not.toContain('Docker');
  expect(calls.containersAsked).toEqual([]);
  expect(calls.storageAsked).toEqual([]);
});

it('H145 restores the fleet after an empty filtered view without losing the operator’s sort', async () => {
  const store = await open();
  store.sort.value = 'processor';
  store.show = 'needs-you';
  store.search = 'no machine by this name';
  flushSync();
  expect(document.body.textContent).toContain('No machines match these filters.');
  const reset = [...document.querySelectorAll('button')].find((button) => button.textContent.trim() === 'Clear filters');
  expect(reset).toBeDefined();
  reset?.focus();
  reset?.click();
  flushSync();
  expect(document.activeElement).toBe(document.querySelector('input[type="search"]'));
  expect(document.querySelectorAll('tbody tr')).toHaveLength(3);
  expect(store.sort.value).toBe('processor');
  expect(document.body.textContent).not.toContain('No machines match these filters.');
});

it('H162 keeps the inspector tied to a visible machine and filters by observed Docker access', async () => {
  const store = await open();
  const inspect = document.querySelector<HTMLButtonElement>('button[aria-label="Inspect nas"]');
  inspect?.click();
  flushSync();
  expect(inspect?.getAttribute('aria-pressed')).toBe('true');
  expect(document.querySelector('aside')?.textContent).toContain('Docker readable');
  expect(document.querySelector('aside a[href$="/devices/m-nas"]')).not.toBeNull();
  store.show = 'readable';
  flushSync();
  expect([words(0)[0], words(1)[0]]).toEqual(['nas', 'pop-os']);
  store.search = 'pop-os';
  flushSync();
  expect(document.querySelector('aside')).toBeNull();
});
