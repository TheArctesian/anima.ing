// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { fakeAdd } from '$lib/application-routes/adding/tests/adding.fixture';
import { fakeCalls as fakeRoutes, route } from '$lib/application-routes/tests/routes.fixture';
import { fakeCalls as fakeCatalogue } from '$lib/containers/containers.fixture';
import { WORK_CARD } from '$lib/devices/work/place';
import { installAnimations } from '$lib/forms/animations.fixture';
import type { HubResult } from '$lib/hub/hub';
import type { DeviceMetricsView, MetricRange } from '$lib/metrics/api';
import { NVIDIA, point, series } from '$lib/metrics/metrics.fixture';
import { fakeCopies, type FakeCopies } from '$lib/model-copies/tests/copies.fixture';
import { fakeHosting, popWithWork, type FakeHosting } from '../hosting.fixture';
import type { ComputePolicyCalls } from '../policy/api';
import { nextSteps } from '../readiness/readiness.fixture';
import MachinePage from './MachinePage.svelte';
import { MachinePageStore, NOT_A_MACHINE, type MachinePageCalls } from './page.svelte';

vi.mock('motion', async (importOriginal) => ({
  ...(await importOriginal<typeof import('motion')>()),
  animate: (await import('$lib/motion/engine.fixture')).fakeRun,
}));

const NOW = Date.parse('2026-12-04T10:00:00Z');
const at = (minutes: number) => new Date(NOW - minutes * 60_000).toISOString();

/** The last hour of pop-os: the processor peaked at 64 % twenty minutes ago; the disk of the reading is `/`. */
const HOUR: DeviceMetricsView = {
  metricsSource: 'DAEMON',
  gpus: [NVIDIA],
  series: [
    series('CPU_PERCENT', 'cpu', [{ ...point(at(20), 60), max: 64 }, point(at(1), 12)]),
    series('MEMORY_PERCENT', 'memory', [point(at(1), 40)]),
    series('DISK_PERCENT', '/data', [point(at(1), 20)]),
    series('DISK_PERCENT', '/', [point(at(1), 91)]),
    series('VRAM_PERCENT', 'GPU 0', [point(at(1), 33)], 0),
  ],
  drives: [],
  readings: { at: at(1), cpuPercent: 12, memoryPercent: 40, diskPercent: 91, diskMount: '/', otherDrives: 1, vramPercent: 33, vramGpu: NVIDIA },
  batteries: [],
};

let app: ReturnType<typeof mount> | undefined;
let hosting: FakeHosting;
let copies: FakeCopies;
let hour: HubResult<DeviceMetricsView | null>;
const asked: string[] = [];
const ranges: MetricRange[] = [];

beforeEach(() => {
  installAnimations();
  hosting = fakeHosting();
  copies = fakeCopies();
  hour = { ok: true, value: HOUR };
  asked.length = 0;
  ranges.length = 0;
});

afterEach(async () => {
  vi.restoreAllMocks();
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

async function settle(): Promise<void> {
  for (let turn = 0; turn < 6; turn += 1) await Promise.resolve();
  flushSync();
}

async function open(id = 'm-pop', tools?: MachinePageCalls['tools']): Promise<MachinePageStore> {
  const metrics = {
    series: (deviceId: string, range: MetricRange) => {
      asked.push(deviceId);
      ranges.push(range);
      return Promise.resolve(hour);
    },
  };
  const routes = fakeRoutes([route({ id: 'r-photos', name: 'photos.example.com', deviceId: 'm-pop' }), route({ id: 'r-wiki', name: 'wiki.example.com', deviceId: 'm-nas' })]);
  const store = new MachinePageStore(id, { hosting, metrics, copies, routes, ...(tools ? { tools } : {}), catalogue: fakeCatalogue() }, false, () => NOW);
  const policy: ComputePolicyCalls = {
    show: () => Promise.resolve({ ok: true, value: null }),
    set: () => Promise.resolve({ ok: false, error: { code: 'FORBIDDEN', message: 'No policy.' } }),
  };
  app = mount(MachinePage, { target: document.body, props: { store, adder: fakeAdd(), policy } });
  await store.load();
  await settle();
  return store;
}

const section = (name: string) => document.querySelector(`section[aria-labelledby="machine-${name}"]`);
const tiles = () => [...document.querySelectorAll('ul[aria-label="The last hour"] > li')].map((tile) => [...tile.querySelectorAll('.title, b, .peak')].map((part) => part.textContent.trim()).join(' | '));
const button = (word: string) => [...document.querySelectorAll('button')].find((each) => each.textContent.trim() === word);

it('HSE-018: the header has the name, the status words of the Devices page, the age of the reading and a link to the device page', async () => {
  await open();
  const head = document.querySelector('header.head');
  expect(head?.querySelector('h2')?.textContent).toBe('pop-os');
  expect(head?.querySelector('code')?.textContent).toBe('m-pop');
  expect(head?.textContent).toContain('Up');
  expect(head?.textContent).toContain('Latest reading 30 s ago');
  expect(head?.querySelector('time')?.getAttribute('datetime')).toBe('2026-12-04T09:59:30Z');
  expect(head?.textContent).not.toContain('Stale metrics');
  expect([...(head?.querySelectorAll('a') ?? [])].find((link) => link.textContent === 'Device page')?.getAttribute('href')).toMatch(/\/devices\/m-pop$/);
});

it('H66: a selected machine can be Up and still have stale readings', async () => {
  await open('m-nas');
  const head = document.querySelector('header.head');
  expect(head?.querySelector('h2')?.textContent).toBe('nas');
  expect(head?.textContent).toContain('Up');
  expect(head?.textContent).toContain('Stale metrics');
  expect(asked).toEqual(['m-nas']);
});

it('HSE-018: the tiles give processor, memory, the disk of the reading and VRAM now, with the peak of the last hour', async () => {
  await open();
  expect(asked).toEqual(['m-pop']);
  expect(tiles()).toEqual([
    'Processor | 12 % | Peak in the last hour · 64 %',
    'Memory | 40 % | Peak in the last hour · 43 %',
    'Disk / | 91 % | Peak in the last hour · 94 %',
    'VRAM | 33 % | Peak in the last hour · 36 %',
  ]);
});

it('H67: range changes use the selected machine, expose the aggregation bucket and keep missing readings unknown', async () => {
  await open();
  hour = { ok: true, value: { ...HOUR, series: [
    series('NETWORK_IN_BPS', 'eth0', [point(at(70), 5_000), point(at(1), 8_000)]),
    series('GPU_POWER_W', 'GPU 0', [point(at(70), 125), point(at(1), 140)], 0),
  ] } };
  button('24 hours')?.click();
  await settle();
  expect(asked).toEqual(['m-pop', 'm-pop']);
  expect(ranges).toEqual(['HOUR', 'DAY']);
  const metrics = document.querySelector('[aria-labelledby="hosting-machine-metrics"]');
  expect(metrics?.textContent).toContain('10-minute buckets');
  expect(metrics?.textContent).toContain('Network eth0');
  expect(metrics?.textContent).toContain('140 W');
  expect(metrics?.textContent).toContain('Disk usage unavailable');
  expect(metrics?.textContent).not.toContain('GPU power unavailable');
});

it('HSE-018: a machine with no metrics says so in place of the tiles, and a failed read gives the words of the hub', async () => {
  hour = { ok: true, value: { ...HOUR, series: [] } };
  await open();
  expect(document.body.textContent).toContain('No metrics in the last hour.');
  hour = { ok: false, error: { code: 'UNAVAILABLE', message: 'The hub did not answer.' } };
  await open();
  expect(document.body.textContent).toContain('The hub did not answer.');
});

it('HSE-018: the applications, models, volumes and routes are those of this machine only, in the rows of their sections', async () => {
  await open();
  // Applications and Volumes each read the containers of the machine, as their sections do.
  expect(new Set([...hosting.containersAsked, ...hosting.storageAsked])).toEqual(new Set(['m-pop']));
  expect(section('applications')?.textContent).toContain('watchtower');
  expect(section('applications')?.textContent).not.toContain('samba');
  expect(section('models')?.textContent).toContain('gemma3:4b-q8_0');
  expect(section('models')?.textContent).not.toContain('checksum');
  expect(section('volumes')?.textContent).toContain('old-photos');
  expect(section('volumes')?.textContent).not.toContain('samba-shares');
  expect(section('routes')?.textContent).toContain('photos.example.com');
  expect(section('routes')?.textContent).not.toContain('wiki.example.com');
});

it('H83 opens ports, image availability and networks for the Hosting machine only', async () => {
  const store = await open();
  await store.applications.checkUpdates();
  const control = section('applications')?.querySelector<HTMLButtonElement>('[aria-label="Ports and networks for watchtower"]');
  expect(control).not.toBeNull();
  expect(hosting.logs.networksAsked).toBe(0);
  control?.click();
  await settle();
  const dialog = document.querySelector('[role="dialog"]');
  expect(dialog?.textContent).toContain('watchtower on pop-os');
  expect(dialog?.textContent).toContain('Published and exposed ports');
  expect(dialog?.textContent).toContain('containrrr/watchtower');
  expect(dialog?.textContent).toContain('Docker reported this name on no network.');
  expect(hosting.logMachines).toEqual(['m-pop']);
  expect(hosting.logs.networksAsked).toBe(1);
});

it('HSE-018, HSE-022: Install here opens the catalogue picker with this machine chosen', async () => {
  await open();
  button('Install here')?.click();
  await settle();
  expect(document.querySelector('[role="dialog"]')?.textContent).toContain('Install on pop-os');
});

it('H224: Install here on a machine that SSH blocks links its fit to the SSH step of the same machine', async () => {
  hosting.machines = () => Promise.resolve({ ok: true, value: [{ id: 'm-pop', name: 'pop-os', state: 'UP',
    setup: { enabled: true, credentialStored: false, acceptedHostKey: true } }] });
  await open();
  button('Install here')?.click();
  await settle();
  const dialog = document.querySelector('[role="dialog"]');
  [...(dialog?.querySelectorAll<HTMLButtonElement>('.entries button') ?? [])].find((each) => each.textContent.includes('PostgreSQL'))?.click();
  await settle();
  const fit = dialog?.querySelector('.fits li');
  expect(fit?.querySelector('.why')?.textContent).toBe('Anima holds no SSH credential for this device.Hub operator · Open SSH settings');
  expect(fit?.querySelector('a')?.getAttribute('href')).toBe('/devices/m-pop?tab=settings&section=ssh');
});

it('HSE-018, PULL-001: Pull a model here opens the pull dialog with this machine chosen, and pulls to it', async () => {
  await open();
  button('Pull a model here')?.click();
  await settle();
  const [machine, variant] = [...document.querySelectorAll<HTMLSelectElement>('[role="dialog"] select')];
  expect(machine?.value).toBe('m-pop');
  if (variant !== undefined) {
    variant.value = 'qwen3:8b-q4_k_m';
    variant.dispatchEvent(new Event('change', { bubbles: true }));
  }
  await settle();
  button('Pull')?.click();
  await settle();
  expect(copies.pulls).toEqual([['m-pop', 'qwen3:8b-q4_k_m']]);
});

it('HSE-018: a device that cannot host says why, and nothing else is read', async () => {
  await open('m-unknown');
  expect(document.body.textContent).toContain(NOT_A_MACHINE);
  expect(asked).toEqual([]);
  expect(hosting.containersAsked).toEqual([]);
});


it('H68 describes disabled SSH on the exact machine without probing Docker', async () => {
  hosting.machines = () => Promise.resolve({ ok: true, value: [{ id: 'm-pop', name: 'pop-os', state: 'UP',
    setup: { enabled: false, credentialStored: false, acceptedHostKey: false } }] });
  await open();
  const readiness = document.querySelector('section[aria-labelledby="readiness"]');
  expect(readiness?.textContent).toContain('SSH is turned off for this device.');
  expect(readiness?.querySelector('a[href$="/devices/m-pop?tab=settings&section=ssh"]')?.textContent).toBe('Open SSH settings');
  expect(nextSteps()).toEqual(['Hub operator · Open SSH settings']);
  expect(readiness?.textContent).toContain('Not checked');
  expect(readiness?.textContent).toContain('Recently advertised');
  expect(hosting.containersAsked).toEqual([]);
  expect(hosting.storageAsked).toEqual([]);
  expect(document.querySelector('a[href$="/devices/m-pop"]')).not.toBeNull();
});

// H176: the fake Hub assumes that an off Hub work switch lists no Compose advertisement, which the Hub test
// h176_the_advertisement_follows_the_hub_switch_and_not_the_build_switch proves.
it('H176 asks the Hub operator first when the Hub work switch withholds the Compose advertisement', async () => {
  hosting.machines = () => Promise.resolve({ ok: true, value: [popWithWork({ onAtMachine: true, onInHub: false, heldOffUntil: null })] });
  vi.spyOn(hosting.apply, 'targets').mockResolvedValue({ ok: true, value: [] });
  await open();
  const readiness = document.querySelector('section[aria-labelledby="readiness"]');
  expect(readiness?.textContent).toContain('No recent advertisement');
  expect(readiness?.textContent).toContain('The Hub lists no advertisement while its work setting for this device is off.');
  expect(nextSteps()).toEqual(['Hub operator · Review device work settings']);
  // H229: the device page test "opened at #overview-work ..." proves that this target holds the switch Takes work.
  expect(readiness?.querySelector(`a[href$="/devices/m-pop#${WORK_CARD}"]`)?.textContent).toBe('Review device work settings');
});

it('H176 gives the machine owner no Hosting step for a build switch that is off on the machine', async () => {
  hosting.machines = () => Promise.resolve({ ok: true, value: [popWithWork({ onAtMachine: false, onInHub: true, heldOffUntil: null })] });
  await open();
  const readiness = document.querySelector('section[aria-labelledby="readiness"]');
  expect(readiness?.textContent).toContain('Device off · Hub on');
  expect(readiness?.textContent).toContain('Recently advertised');
  expect(nextSteps()).toEqual([]);
});

it('H176 names the owner of each step for a failed Docker read and a missing advertisement', async () => {
  hosting.failing = { 'm-pop': 'docker did not succeed on the device.' };
  vi.spyOn(hosting.apply, 'targets').mockResolvedValue({ ok: true, value: [] });
  await open();
  expect(nextSteps()).toEqual([
    'Hub operator · Open device connection check, then ask the machine owner to verify Docker access.',
    'Machine owner · Check Hosting and the applications program on this machine.',
  ]);
});

it('H68 reads Docker once for an explicitly selected down machine with saved SSH setup', async () => {
  hosting.machines = () => Promise.resolve({ ok: true, value: [{ id: 'm-pop', name: 'pop-os', state: 'DOWN',
    setup: { enabled: true, credentialStored: true, acceptedHostKey: true } }] });
  await open();
  const readiness = document.querySelector('section[aria-labelledby="readiness"]');
  expect(readiness?.textContent).toContain('Docker readable');
  expect(hosting.containersAsked).toEqual(['m-pop']);
  expect(hosting.storageAsked).toEqual(['m-pop']);
  expect(section('applications')?.textContent).toContain('watchtower');
  expect(section('volumes')?.textContent).toContain('old-photos');
});

it('H57/H68 shares one selected-machine read when switching resource use and refreshing', async () => {
  const requests = vi.spyOn(hosting, 'containers');
  await open();
  expect(requests.mock.calls).toEqual([['m-pop', false]]);

  const usage = button('Resource use');
  usage?.click();
  await settle();
  expect(usage?.getAttribute('aria-pressed')).toBe('true');
  expect(requests.mock.calls).toEqual([['m-pop', false], ['m-pop', true]]);
  expect(section('volumes')?.textContent).toContain('old-photos');

  usage?.click();
  await settle();
  expect(usage?.getAttribute('aria-pressed')).toBe('false');
  expect(requests).toHaveBeenCalledTimes(2);
  const refresh = [...(section('applications')?.querySelectorAll('button') ?? [])]
    .find((control) => control.textContent.trim() === 'Refresh');
  refresh?.click();
  await settle();
  expect(requests.mock.calls).toEqual([['m-pop', false], ['m-pop', true], ['m-pop', false]]);
});

it('H70 links workloads to their exact section, and carries the selected machine into model fit', async () => {
  await open();
  const workloads = document.querySelector('nav[aria-labelledby="machine-workloads"]');
  expect(workloads?.querySelector('a[href$="?device=m-pop"]')?.textContent).toBe('Check model fit here');
  const links = [...(workloads?.querySelectorAll('li a') ?? [])];
  expect(links.map((link) => link.getAttribute('href'))).toEqual(['#machine-applications', '#machine-models', '#machine-volumes', '#machine-routes']);
  expect(links.at(-1)?.querySelector('strong')?.textContent).toBe('1');
  expect(document.querySelector('#machine-routes')?.getAttribute('tabindex')).toBe('-1');
});

it('H70 distinguishes unreadable storage from an observed empty machine workload', async () => {
  hosting.storage = () => Promise.resolve({ ok: false, error: { code: 'FORBIDDEN', message: 'Volume inventory refused.' } });
  hosting.containers = () => Promise.resolve({ ok: true, value: [] });
  await open();
  const workloads = document.querySelector('nav[aria-labelledby="machine-workloads"]');
  expect(workloads?.querySelector('a[href="#machine-applications"] strong')?.textContent).toBe('0');
  expect(workloads?.querySelector('a[href="#machine-volumes"] strong')?.textContent).toBe('Unavailable');
  expect(section('volumes')?.textContent).toContain('Volume inventory refused.');
});

it.each([true, false])('M6-4: Android reports PRoot from inventory only (%s) and skips Docker', async (available) => {
  hosting.machines = () => Promise.resolve({ ok: true, value: [{ id: 'phone', name: 'Galaxy', state: 'UP',
    androidNode: true, metricsSource: 'DAEMON', setup: { enabled: false, credentialStored: false, acceptedHostKey: false } }] });
  const store = await open('phone', (id) => Promise.resolve({ ok: true, value: {
    device: { id }, foundAt: at(2), os: 'android',
    tools: available ? [{ name: 'proot', usable: true, version: '5.1.107.95', reason: null }] : [],
  } }));
  await store.readDocker();
  const body = document.body.textContent;
  expect(body).toContain(available ? 'PRoot 5.1.107.95 reported' : 'PRoot not reported');
  expect(body).not.toContain('Install here');
  expect(body).not.toContain('Open SSH settings');
  expect(asked).toEqual(['phone']);
  expect(hosting.containersAsked).toEqual([]);
  expect(hosting.storageAsked).toEqual([]);
});
