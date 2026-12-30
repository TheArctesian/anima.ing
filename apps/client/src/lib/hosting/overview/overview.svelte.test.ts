// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it } from 'vitest';
import { RoutesStore } from '$lib/application-routes/store.svelte';
import { NOW, ROUTES, fakeCalls } from '$lib/application-routes/tests/routes.fixture';
import { fakeHosting, type FakeHosting } from '../hosting.fixture';
import { HostingStore } from '../store.svelte';
import HostingOverview from './HostingOverview.svelte';

let app: ReturnType<typeof mount> | undefined;
let calls: FakeHosting;
let shown: [string, string][];

beforeEach(() => {
  calls = fakeHosting();
  shown = [];
});

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

async function overview(routes = ROUTES, routing = fakeCalls(routes)): Promise<HostingStore> {
  const hosting = new HostingStore(calls);
  const store = new RoutesStore(routing, false, () => NOW);
  app = mount(HostingOverview, { target: document.body, props: { hosting, routes: store, now: NOW, onshow: (machine: string, row: string) => shown.push([machine, row]) } });
  await Promise.all([hosting.load(), store.load()]);
  flushSync();
  return hosting;
}

const text = (selector: string) => [...document.querySelectorAll(selector)].map((each) => each.textContent.replace(/\s+/g, ' ').trim());

it('HSE-019: each number opens its section with Needs you chosen', async () => {
  await overview();
  expect(document.querySelector('summary')?.textContent).toContain('things to check');
  expect(text('.figures a')).toEqual(['Machines online 2 1 needs you', 'Applications running 2 1 needs you', 'Routes verified 3 3 need you']);
  expect([...document.querySelectorAll('.figures a')].map((each) => each.getAttribute('href'))).toEqual(['/hosting/machines', '/hosting?show=needs-you', '/hosting/routes?show=needs-you']);
});

it('HSE-019: each thing that needs you has one line with one action', async () => {
  await overview();
  expect(text('.concerns li').slice(0, 3)).toEqual(['mini Down Open device', 'samba on nas Exited Show', 'tracks.example.com Certificate ends in 9 days Open route']);
  expect(document.querySelector('.concerns a')?.getAttribute('href')).toBe('/devices/m-mini');
  [...document.querySelectorAll<HTMLButtonElement>('.concerns button')].find((each) => each.textContent === 'Show')?.click();
  expect(shown).toEqual([['m-nas', `m-nas/container/${'d'.repeat(64)}`]]);
});

it('HSE-019: with nothing that needs you, the list is one line that says so', async () => {
  calls.machines = () => Promise.resolve({ ok: true, value: [{ id: 'm-pop', name: 'pop-os', state: 'UP' }] });
  await overview([]);
  expect(text('.concerns li')).toEqual(['Everything looks good.']);
});

it('HSE-019: a machine whose containers did not answer is read again from its line', async () => {
  calls.failing = { 'm-nas': 'SSH refused.' };
  await overview([]);
  expect(text('.concerns li')).toContain('nas SSH refused. Read again');
  calls.failing = {};
  [...document.querySelectorAll<HTMLButtonElement>('.concerns button')].find((each) => each.textContent === 'Read again')?.click();
  await Promise.resolve();
  await new Promise((done) => setTimeout(done, 0));
  flushSync();
  expect(text('.concerns li')).not.toContain('nas SSH refused. Read again');
});

it.each([
  ['machines', 'Machines online', 'Machines online 2 1 needs you'],
  ['containers', 'Applications running', 'Applications running 2 1 needs you'],
  ['routes', 'Routes verified', 'Routes verified 3 3 need you'],
])('HSE-019: a keyboard retry for %s keeps focus across a second failure and recovery', async (source, heading, recovered) => {
  const routing = fakeCalls(ROUTES);
  const machines = calls.machines;
  const error = { code: 'unreachable', message: 'The hub did not answer.' } as const;
  if (source === 'machines') calls.machines = () => Promise.resolve({ ok: false, error });
  if (source === 'containers') calls.failing = { 'm-nas': 'SSH refused.' };
  if (source === 'routes') routing.listFails = error;
  await overview(ROUTES, routing);
  const total = [...document.querySelectorAll('.figures a')].find(link => link.textContent.includes(heading));
  const retryButton = () => [...document.querySelectorAll<HTMLButtonElement>('.concerns button')]
    .find(button => button.textContent === 'Read again');
  function retry(): void {
    const button = retryButton();
    if (!button) throw new Error('Missing retry action');
    button.focus();
    button.click();
    flushSync();
    expect(retryButton()).toBeUndefined();
    expect(document.activeElement).toBe(total);
  }

  retry();
  await expect.poll(retryButton).toBeDefined();
  expect(document.activeElement).toBe(total);

  calls.machines = machines;
  calls.failing = {};
  routing.listFails = undefined;
  retry();
  await expect.poll(() => text('.figures a')).toContain(recovered);
  expect(retryButton()).toBeUndefined();
  expect(document.activeElement).toBe(total);
});
