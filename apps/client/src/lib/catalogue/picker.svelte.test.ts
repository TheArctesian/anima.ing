// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { fakeCalls, type FakeCalls } from '$lib/containers/containers.fixture';
import { installAnimations } from '$lib/forms/animations.fixture';
import CataloguePicker from './CataloguePicker.svelte';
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
  for (let turn = 0; turn < 4; turn += 1) await Promise.resolve();
  flushSync();
}

const MACHINES: readonly CatalogueMachine[] = [
  { id: 'm-pop', name: 'pop-os', state: 'UP', status: 'ready', problem: '', containers: [{ name: 'app', image: 'example/app:2', ports: [] }] },
  { id: 'm-nas', name: 'nas', state: 'UP', status: 'ready', problem: '', containers: [] },
];

async function pick(machine: string): Promise<void> {
  app = mount(CataloguePicker, { target: document.body, props: { store: new CatalogueStore(calls), machines: MACHINES, machine, open: true, onClose: () => undefined } });
  await settle();
}

const row = (name: string) => [...document.querySelectorAll<HTMLButtonElement>('.entries button')].find((each) => each.querySelector('.name')?.textContent.startsWith(name));
const key = (target: Element | null | undefined, name: string) => target?.dispatchEvent(new KeyboardEvent('keydown', { key: name, bubbles: true }));

it('HSE-022: Install here opens the catalogue with that machine chosen, and each row says where its program runs', async () => {
  await pick('m-pop');
  expect(calls.entriesAsked).toBe(1);
  expect(document.querySelector('[role="dialog"]')?.textContent).toContain('Install on pop-os');
  expect(document.querySelector<HTMLSelectElement>('select')?.value).toBe('m-pop');
  expect(row('PostgreSQL')?.textContent).toContain('Runs on pop-os');
});

it('HSE-022: the arrow keys move from the search into the list, and Enter opens the entry with Install on the chosen machine', async () => {
  await pick('m-nas');
  key(document.querySelector('input[type="search"]'), 'ArrowDown');
  await settle();
  const first = document.activeElement;
  expect(first?.getAttribute('aria-pressed')).toBe('true');
  key(first, 'ArrowDown');
  await settle();
  expect(document.activeElement).not.toBe(first);
  const name = document.activeElement?.querySelector('.name')?.textContent ?? '';
  expect(document.querySelector(`section[aria-label="About ${name}"]`)).not.toBeNull();
  const install = [...document.querySelectorAll('button')].find((each) => each.textContent.trim() === 'Install on nas');
  expect(install).not.toBeUndefined();
});

it('H60: Install queues the entry on the chosen machine and the line follows the apply until it ends', async () => {
  vi.useFakeTimers({ toFake: ['setTimeout'] });
  try {
    await pick('m-nas');
    row('OwnTracks Recorder')?.click();
    flushSync();
    const install = () => [...document.querySelectorAll('button')].find((each) => each.textContent.trim() === 'Install on nas');
    expect(install()?.getAttribute('aria-disabled')).toBe('false');
    install()?.click();
    await settle();
    expect(calls.installsAsked).toEqual([['owntracks-recorder', 'm-nas', null]]);
    const line = () => document.getElementById('install-reason')?.textContent ?? '';
    expect(line()).toContain('Queued for the device.');
    expect(install()?.getAttribute('aria-disabled')).toBe('true');
    await vi.advanceTimersByTimeAsync(2000);
    await settle();
    expect(line()).toContain('Applied. The application is healthy.');
    expect(install()?.getAttribute('aria-disabled')).toBe('false');
  } finally {
    vi.useRealTimers();
  }
});
