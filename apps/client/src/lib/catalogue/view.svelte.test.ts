// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { fakeCalls, type FakeCalls } from '$lib/containers/containers.fixture';
import { installAnimations } from '$lib/forms/animations.fixture';
import CatalogueView from './CatalogueView.svelte';
import type { CatalogueMachine } from './runs';
import { CatalogueStore } from './store.svelte';

vi.mock('motion', async (importOriginal) => ({
  ...(await importOriginal<typeof import('motion')>()),
  animate: (await import('$lib/motion/engine.fixture')).fakeRun,
}));

let app: ReturnType<typeof mount> | undefined;
let calls: FakeCalls;

beforeEach(() => {
  installAnimations();
  calls = fakeCalls();
});

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

async function settle(): Promise<void> {
  await Promise.resolve();
  await Promise.resolve();
  flushSync();
}

const button = (label: string) => [...document.querySelectorAll<HTMLButtonElement>('button')].find((each) => (each.getAttribute('aria-label') ?? each.textContent.trim()) === label);

async function openCatalogue(machines: readonly CatalogueMachine[] = []): Promise<void> {
  const store = new CatalogueStore(calls);
  app = mount(CatalogueView, { target: document.body, props: { store, machines } });
  await store.open();
  await settle();
}

const rows = () => [...document.querySelectorAll<HTMLButtonElement>('.entries button')];
const row = (name: string) => rows().find((each) => each.querySelector('.name')?.textContent.startsWith(name));

it('H39: the catalogue is read when the operator first opens it, in groups by category, each row with its tier', async () => {
  await openCatalogue();
  expect(calls.entriesAsked).toBe(1);
  const heads = [...document.querySelectorAll('.groups h4')].map((head) => head.textContent);
  expect(heads).toEqual(['Database1', 'Location1', 'Media servers1', 'Programming1']);
  expect(row('PostgreSQL')?.textContent).toContain('Tested by Anima');
  expect(row('PostgreSQL')?.textContent).toContain('Database');
  expect(row('jellyfin')?.textContent).toContain('Generated');
  expect(row('jellyfin')?.textContent).toContain('1 stream · 1 optional part');
  const shell = row('code-server')?.textContent ?? '';
  expect(shell).toContain('Shell');
  expect(shell).toContain('Needs a password that the machine makes. It has no public route.');
  expect(shell).toContain('Not reviewed');
  row('code-server')?.click();
  flushSync();
  const about = document.querySelector('section[aria-label="About code-server"]')?.textContent ?? '';
  expect(about).toContain('No person has read the settings of this entry. Read them before you install it.');
  expect(about).toContain('Not reviewed');
  expect(row('jellyfin')?.textContent).not.toContain('Not reviewed');
  expect(row('PostgreSQL')?.textContent).not.toContain('reviewed');
});

it('H39: the choice of the tier and the search keep only the entries that match; no match offers to clear', async () => {
  await openCatalogue();
  [...document.querySelectorAll<HTMLButtonElement>('[role="radio"]')].find((each) => each.textContent.startsWith('Generated'))?.click();
  flushSync();
  expect(rows().map((each) => each.querySelector('.name')?.textContent)).toEqual(['jellyfin', 'code-serverShellNot reviewed']);
  const search = document.querySelector<HTMLInputElement>('input[type="search"]');
  if (search === null) throw new Error('no search field');
  search.value = 'nothing like it';
  search.dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
  expect(document.body.textContent).toContain('No entry matches the search');
  button('Clear filters')?.click();
  flushSync();
  expect(rows()).toHaveLength(4);
});

it('H72: class and exact tag filters narrow the list and featured links open only available recipes', async () => {
  await openCatalogue();
  const featured = document.querySelector('section[aria-label="Featured recipes"]');
  expect(featured?.querySelectorAll('button')).toHaveLength(1);
  button('View jellyfin recipe')?.click();
  await settle();
  const recipe = document.querySelector('[role="group"][aria-label="jellyfin recipe"]');
  expect(document.activeElement).toBe(recipe);
  expect(recipe?.textContent).toContain('Not tested on a machine');
  expect(recipe?.textContent).toContain('sha256:0');

  const [classPicker, tagPicker] = document.querySelectorAll<HTMLSelectElement>('select');
  if (classPicker === undefined || tagPicker === undefined) throw new Error('expected Catalogue filters');
  classPicker.value = 'SHELL';
  classPicker.dispatchEvent(new Event('change', { bubbles: true }));
  tagPicker.value = 'linuxserver';
  tagPicker.dispatchEvent(new Event('change', { bubbles: true }));
  flushSync();
  expect(rows().map((item) => item.querySelector('.name')?.textContent)).toEqual(['code-serverShellNot reviewed']);
  expect(document.querySelector('section[aria-label="Featured recipes"]')).toBeNull();
  expect(calls.entriesAsked).toBe(1);
  expect(calls.installsAsked).toEqual([]);
});

it('H39: the description gives the stream with its protocols and the optional part with its state', async () => {
  await openCatalogue();
  row('jellyfin')?.click();
  flushSync();
  const about = document.querySelector('section[aria-label="About jellyfin"]');
  expect(about?.textContent).toContain('From LinuxServer.io, data of 2026-11-17.');
  expect(about?.textContent).toContain('Reviewed by Ada Lovelace on 2026-11-21');
  expect(about?.textContent).not.toContain('No person has read');
  expect(about?.textContent).toContain('7359TCP and UDP');
  expect(about?.textContent).toContain('Off by default');
  expect(about?.textContent).toContain('Needs machine setting');
  expect(about?.querySelector('[role="switch"]')?.getAttribute('aria-disabled')).toBe('true');
});

it('H324: the description says in one line how a person first signs in, and nothing when the entry does not say', async () => {
  await openCatalogue();
  const about = (name: string) => {
    row(name)?.click();
    flushSync();
    return document.querySelector(`section[aria-label="About ${name}"]`)?.textContent ?? '';
  };
  expect(about('code-server')).toContain('Sign in with this password. It is shown once after the install.');
  expect(about('jellyfin')).toContain('The first visit makes the administrator account.');
  expect(about('jellyfin')).not.toContain('shown once');
  expect(about('PostgreSQL')).not.toMatch(/sign in|first visit/i);
});

it('H39: the arrow keys move the selection from row to row', async () => {
  await openCatalogue();
  row('PostgreSQL')?.click();
  flushSync();
  row('PostgreSQL')?.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true }));
  await settle();
  expect(document.querySelector('section[aria-label="About OwnTracks Recorder"]')).not.toBeNull();
  expect(document.activeElement).toBe(row('OwnTracks Recorder'));
});

it('H38, H60: the install button of a database is refused with the reason of the hub; a click asks nothing', async () => {
  await openCatalogue();
  row('PostgreSQL')?.click();
  flushSync();
  const install = button('Install');
  expect(install?.getAttribute('aria-disabled')).toBe('true');
  const reason = document.getElementById(install?.getAttribute('aria-describedby') ?? '');
  expect(reason?.textContent).toContain('task H6');
  install?.click();
  await settle();
  expect(calls.entriesAsked).toBe(1);
  expect(calls.installsAsked).toEqual([]);
  const about = document.querySelector('section[aria-label="About PostgreSQL"]');
  expect(about?.textContent).toContain('SECRET_KEY, PORT');
  expect(about?.querySelector('pre')?.textContent).toContain('services:');
});

it('H60: with no machine chosen, Install is off and says where to choose the machine', async () => {
  await openCatalogue();
  row('OwnTracks Recorder')?.click();
  flushSync();
  const install = button('Install');
  expect(install?.getAttribute('aria-disabled')).toBe('true');
  expect(document.getElementById('install-reason')?.textContent).toContain('Install from the catalogue in Hosting');
  install?.click();
  await settle();
  expect(calls.installsAsked).toEqual([]);
});

it('H38: a list that the hub does not give shows its reason and a retry', async () => {
  calls.fail = { code: 'UNAVAILABLE', message: 'The hub did not answer.' };
  await openCatalogue();
  expect(document.body.textContent).toContain('The hub did not answer.');
});

it('H39: an empty catalogue says what the catalogue is and reads it again on Check again', async () => {
  calls.entries = () => {
    calls.entriesAsked += 1;
    return Promise.resolve({ ok: true, value: [] });
  };
  await openCatalogue();
  expect(document.body.textContent).toContain('No apps to install yet');
  expect(document.body.textContent).toContain('The catalogue shows the apps that Anima can install on a machine.');
  button('Check again')?.click();
  await settle();
  expect(calls.entriesAsked).toBe(2);
});

it('H56: the description says on which machine the entry can run and why not, and Install names the first that fits', async () => {
  await openCatalogue([
    { id: 'm-mini', name: 'mini', state: 'DOWN', status: 'failed', problem: 'Timed out.', containers: [] },
    { id: 'm-pop', name: 'pop-os', state: 'UP', status: 'ready', problem: '', containers: [] },
  ]);
  row('PostgreSQL')?.click();
  flushSync();
  const lines = [...document.querySelectorAll('.fits li')].map((line) => [...line.children].map((part) => part.textContent));
  expect(lines).toEqual([
    ['pop-os', expect.stringContaining('Docker answered') as string, 'Can run'],
    ['mini', 'The machine is offline, so the hub cannot read it.', 'Offline'],
  ]);
  expect(button('Install on pop-os')).toBeDefined();
});

it('H315: a machine whose processor no build of an image has says Not for this processor, and Install names the next one', async () => {
  const asked: [string, readonly string[]][] = [];
  calls.platforms = (entryId, deviceIds) => {
    asked.push([entryId, deviceIds]);
    return Promise.resolve(new Map([['m-pi', { code: 'NOT_FOR_THIS_PROCESSOR' as const, platform: 'linux/arm64', services: ['postgresql'] }]]));
  };
  await openCatalogue([
    { id: 'm-pi', name: 'arm-pi', state: 'UP', status: 'ready', problem: '', containers: [] },
    { id: 'm-pop', name: 'pop-os', state: 'UP', status: 'ready', problem: '', containers: [] },
  ]);
  row('PostgreSQL')?.click();
  await settle();
  const lines = [...document.querySelectorAll('.fits li')].map((line) => [...line.children].map((part) => part.textContent));
  expect(lines).toEqual([
    ['pop-os', expect.stringContaining('Docker answered') as string, 'Can run'],
    ['arm-pi', 'No linux/arm64 build of postgresql.', 'Not for this processor'],
  ]);
  expect(asked).toEqual([['postgresql', ['m-pi', 'm-pop']]]);
  expect(button('Install on pop-os')).toBeDefined();
});

it('H224: a fit that a setup step corrects links to that step of the same machine', async () => {
  await openCatalogue([
    { id: 'm-atlas', name: 'atlas', state: 'UP', status: 'failed', problem: 'Docker was not read.', problemCode: 'CONFLICT', containers: [] },
    { id: 'm-birch', name: 'birch', state: 'UP', status: 'failed', problem: 'The hub refused this read.', problemCode: 'FORBIDDEN', containers: [] },
  ]);
  row('PostgreSQL')?.click();
  flushSync();
  const lines = [...document.querySelectorAll('.fits li')];
  expect(lines.map((line) => [line.querySelector('b')?.textContent, line.querySelector('.next')?.textContent ?? null])).toEqual([
    ['atlas', 'Hub operator · Open device connection check, then ask the machine owner to verify Docker access.'],
    ['birch', null],
  ]);
  expect(lines[0]?.querySelector('a')?.getAttribute('href')).toBe('/devices/m-atlas?tab=settings&section=test');
});

it('H146 returns focus to the featured recipe and keeps the complete evidence beside the decision', async () => {
  await openCatalogue();
  const featured = document.querySelector('section[aria-label="Featured recipes"]');
  const open = button('View jellyfin recipe');
  open?.click();
  await settle();
  expect(featured?.hasAttribute('hidden')).toBe(true);
  const details = document.querySelector<HTMLDetailsElement>('section[aria-label="About jellyfin"] details');
  expect(details?.open).toBe(false);
  details?.querySelector('summary')?.click();
  await settle();
  expect(details?.open).toBe(true);
  expect(details?.textContent).toContain('sha256:0');
  button('Close inspector')?.click();
  await settle();
  expect(featured?.hasAttribute('hidden')).toBe(false);
  expect(document.activeElement).toBe(open);
  expect(calls.installsAsked).toEqual([]);
});

it('H146 can clear a partial match without refreshing or installing', async () => {
  await openCatalogue();
  [...document.querySelectorAll<HTMLButtonElement>('[role="radio"]')].find((each) => each.textContent.startsWith('Generated'))?.click();
  flushSync();
  expect(rows()).toHaveLength(2);
  button('Clear filters')?.click();
  flushSync();
  expect(rows()).toHaveLength(4);
  expect(button('Clear filters')).toBeUndefined();
  expect(calls.entriesAsked).toBe(1);
  expect(calls.installsAsked).toEqual([]);
});
