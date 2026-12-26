// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import inventory from '../../../../../../crates/anima-cli/tests/it/containers/routes.json';
import type { ApplicationRoute } from '../api';
import { fakeAdd } from '../adding/tests/adding.fixture';
import RoutesSection from '../RoutesSection.svelte';
import { RoutesStore } from '../store.svelte';
import { KEY_REFUSED, NO_SECOND_FACTOR, NOT_LINUX_ERROR, NOW, fakeCalls, route, type FakeCalls } from './routes.fixture';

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

const text = () => document.body.textContent;
const button = (label: string) => [...document.querySelectorAll<HTMLButtonElement>('button')].find((each) => (each.getAttribute('aria-label') ?? each.textContent.trim()) === label);
const row = (name: string) => [...document.querySelectorAll<HTMLButtonElement>('ul[aria-label="Routes"] button')].find((each) => each.textContent.includes(name));
const reasonOf = (control: Element | undefined) => document.getElementById(control?.getAttribute('aria-describedby') ?? '')?.textContent ?? '';

async function open(hosted = true, now = NOW): Promise<RoutesStore> {
  const store = new RoutesStore(calls, hosted, () => now);
  app = mount(RoutesSection, { target: document.body, props: { store, adder: fakeAdd(), now: () => now } });
  flushSync();
  await settle();
  return store;
}

it('H21: the list has a row for each route with its kind, access, target, proof, certificate and traffic', async () => {
  await open();
  expect(calls.listAsked).toBe(1);
  expect(text()).toContain('0 serving, 5 waiting');
  expect(row('vault.example.com')?.textContent).toContain('Web · Private');
  expect(row('vault.example.com')?.textContent).toContain('On atlas');
  expect(row('tracks.example.com')?.textContent).toContain('Certificate ends in 9 days');
  expect(row('wiki.example.com')?.textContent).toContain('Waits for TXT record');
  expect(row('media.example.org')?.textContent).toContain('Name lost');
  expect(row('media.example.org')?.textContent).toContain('12 refused');
  expect(row('code.example.com')?.textContent).toContain('Redirect to');
  expect(text()).toContain('Streams of TCP and UDP need a hub that you host');
});

it('H21: a hub that a person hosts has no note about streams', async () => {
  await open(false);
  expect(text()).not.toContain('Streams of TCP and UDP need a hub that you host');
});

it('H21: Needs you keeps only the routes that need the operator', async () => {
  await open();
  [...document.querySelectorAll<HTMLButtonElement>('[role="radio"]')].find((each) => each.textContent.startsWith('Needs you'))?.click();
  flushSync();
  expect(row('vault.example.com')).toBeUndefined();
  expect(row('wiki.example.com')).toBeDefined();
});

it('H21: no routes shows the empty state, which says that a new route is private', async () => {
  calls.routes = [];
  await open();
  expect(text()).toContain('No routes yet');
  expect(text()).toContain('A new route is private');
});

it('H21: the loading state shows while the hub answers, and a failed list shows its reason and a retry', async () => {
  calls.listFails = { code: 'unreachable', message: 'The hub did not answer.' };
  const store = new RoutesStore(calls, true, () => NOW);
  app = mount(RoutesSection, { target: document.body, props: { store, adder: fakeAdd() } });
  flushSync();
  expect(document.querySelector('[aria-label="Loading the routes"]')).not.toBeNull();
  await settle();
  expect(text()).toContain('The hub did not answer.');
  calls.listFails = undefined;
  button('Try again')?.click();
  await settle();
  expect(calls.listAsked).toBe(2);
  expect(row('vault.example.com')).toBeDefined();
});

it('R-366: a hub that is not on Linux shows its sentence in place of the list after Check all', async () => {
  await open();
  calls.checkFails = NOT_LINUX_ERROR;
  button('Check all')?.click();
  await settle();
  expect(text()).toContain('Routing needs a hub on Linux.');
  expect(document.querySelector('ul[aria-label="Routes"]')).toBeNull();
});

it('H21: the page of a route gives its state, its checks, its traffic and Make public off with the reason of OD-HOST-43', async () => {
  await open();
  row('vault.example.com')?.click();
  flushSync();
  expect(document.querySelector('aside h2')?.textContent).toBe('vault.example.com');
  expect(text()).toContain('Waits for consent at the machine');
  const checks = document.querySelector('ul[aria-label="Checks"]')?.textContent ?? '';
  expect(checks).toContain('The name is proven');
  expect(checks).toContain('Not needed while the route is private');
  expect(checks).toContain('Valid');
  const makePublic = document.querySelector('section[aria-label="Make public"] button');
  expect(makePublic?.getAttribute('aria-disabled')).toBe('true');
  expect(reasonOf(makePublic ?? undefined)).toContain('Consent at atlas is not given');
  expect(document.querySelector('section[aria-label="Traffic"]')?.textContent).toContain('9 MB');
  expect(document.querySelector('section[aria-label="DNS records"]')).toBeNull();
  button('Close inspector')?.click();
  flushSync();
  expect(row('vault.example.com')).toBeDefined();
});

it('H21: a public route has no Make public', async () => {
  await open();
  row('media.example.org')?.click();
  flushSync();
  expect(document.querySelector('section[aria-label="Make public"]')).toBeNull();
});

it('H21: a name that is not proven shows the TXT record with Copy, and says that the address of the door is not given', async () => {
  await open();
  row('wiki.example.com')?.click();
  flushSync();
  const records = document.querySelector('section[aria-label="DNS records"]')?.textContent ?? '';
  expect(document.querySelector('[aria-label="Checks"]')?.textContent).toContain('No DNS proof check recorded.');
  expect(records).toContain('_anima.wiki.example.com');
  expect(records).toContain('anima-route=hub_1.wiki');
  expect(records).toContain('The hub does not give it to this screen yet');
  expect([...document.querySelectorAll('section[aria-label="DNS records"] button')].filter((each) => each.textContent.trim() === 'Copy')).toHaveLength(3);
});

it('H21: on a hub that a person hosts the record is the name at the address of the hub, with no token', async () => {
  calls.routes = [route({ proof: 'WAITING', waitsFor: 'PROOF', proofRecordName: null, proofRecordValue: null })];
  await open(false);
  row('vault.example.com')?.click();
  flushSync();
  const record = document.querySelector('section[aria-label="DNS record"]')?.textContent ?? '';
  expect(record).toContain('Point the name at this hub');
  expect(record).toContain('the public address of this hub');
});

it('H108: a failed batch keeps previous proof and marks each route until its own check succeeds', async () => {
  const store = await open();
  calls.checkFails = NO_SECOND_FACTOR;
  await store.checkAll();
  flushSync();
  expect(document.querySelectorAll('[role="alert"]')).toHaveLength(1);
  expect(document.querySelector('[role="alert"]')?.textContent).toContain('5 route checks failed');
  expect(row('wiki.example.com')?.textContent).toContain('Check failed');
  expect(row('wiki.example.com')?.textContent).toContain('Waits for TXT record');
  calls.checkFails = undefined;
  await store.check('route-wiki');
  flushSync();
  expect(row('wiki.example.com')?.textContent).not.toContain('Check failed');
  expect(row('vault.example.com')?.textContent).toContain('Check failed');
  expect(document.querySelector('[role="alert"]')?.textContent).toContain('4 route checks failed');
});

it('SF-232: Check now shows the refusal of the hub on the page of the route', async () => {
  await open();
  row('vault.example.com')?.click();
  flushSync();
  calls.checkFails = NO_SECOND_FACTOR;
  button('Check now')?.click();
  await settle();
  expect(calls.checked).toEqual(['route-vault']);
  expect(document.querySelector('[role="alert"]')?.textContent).toContain('Turn on the second factor');
});

it('H21: Remove asks first, then removes the route and shows the list; a refusal stays in the dialog', async () => {
  await open();
  row('vault.example.com')?.click();
  flushSync();
  button('Remove route')?.click();
  flushSync();
  const dialog = () => document.querySelector('[role="dialog"]');
  expect(dialog()?.textContent).toContain('You cannot undo this.');
  expect(dialog()?.textContent).toContain('vault.example.com loses its route');
  expect(dialog()?.textContent).toContain('DNS and tunnel configuration stay in place');
  expect(dialog()?.textContent).toContain('app-vaultwarden stays on atlas');
  calls.removeFails = KEY_REFUSED;
  [...(dialog()?.querySelectorAll<HTMLButtonElement>('button') ?? [])].find((each) => each.textContent.trim() === 'Remove route')?.click();
  await settle();
  expect(dialog()?.textContent).toContain('This token cannot do that.');
  calls.removeFails = undefined;
  [...(dialog()?.querySelectorAll<HTMLButtonElement>('button') ?? [])].find((each) => each.textContent.trim() === 'Remove route')?.click();
  await settle();
  expect(calls.removed).toEqual(['route-vault', 'route-vault']);
  expect(row('vault.example.com')).toBeUndefined();
  expect(row('wiki.example.com')).toBeDefined();
});


it('H108 groups observed expiry without treating a stream or an unissued route as a certificate', async () => {
  calls.routes = inventory.routes as ApplicationRoute[];
  const first = inventory.routes[0];
  if (first === undefined) throw new Error('The synthetic lost route is required.');
  const store = await open(false, new Date(inventory.now));
  button('Certificates')?.click();
  flushSync();
  const expired = document.querySelector<HTMLButtonElement>('ul[aria-label="Expired certificates"] button');
  expect(expired?.textContent).toContain(first.name);
  expect(expired?.textContent).toContain('Certificate ended');
  expect(expired?.textContent).toContain('Name lost');
  expect(document.querySelector('ul[aria-label="Not issued certificates"]')?.textContent).toContain('go.example.test');
  expect(text()).not.toContain('stream.example.test');
  expired?.click();
  flushSync();
  expect(store.selected).toBe(first.id);
  const identifiers = document.querySelector('[aria-label="Target identifiers"]')?.textContent;
  for (const id of [first.id, first.applicationId, first.deviceId]) expect(identifiers).toContain(id);
  expect(document.querySelector('[aria-label="DNS records"]')?.textContent).toContain(first.proofRecordValue);
  const traffic = document.querySelector('[aria-label="Traffic"]');
  expect(traffic?.querySelector(`b[title="${String(first.bytesOut)} bytes"]`)).not.toBeNull();
  expect(traffic?.textContent).toContain('Refused9');
  expect(calls.checked).toEqual([]);
  expect(calls.removed).toEqual([]);
  button('Close inspector')?.click();
  flushSync();
  expect(document.querySelector('ul[aria-label="Expired certificates"]')).not.toBeNull();
  expect(text()).toContain('0 serving, 2 waiting');
});


it('H108 an unavailable route selection never substitutes another route detail', async () => {
  const store = await open();
  store.select('opaque-unavailable-route');
  flushSync();
  expect(text()).toContain('Route unavailable');
  expect(document.querySelector('[aria-label="Target identifiers"]')).toBeNull();
  button('Back to routes')?.click();
  flushSync();
  expect(row('vault.example.com')).toBeDefined();
});

it('H167: DNS proof, machine selection and serving are independent, and inspection sends no request', async () => {
  const store = await open();
  const vault = calls.routes.find((entry) => entry.id === 'route-vault');
  if (!vault) throw new Error('Missing vault fixture');
  store.machine = vault.deviceId;
  store.filter = 'PROVEN';
  flushSync();
  expect(row('wiki.example.com')).toBeUndefined();
  expect(row('code.example.com')).toBeUndefined();
  expect(row('tracks.example.com')).toBeUndefined();
  store.machine = '';
  flushSync();
  row(vault.name)?.click();
  flushSync();
  expect(row(vault.name)?.getAttribute('aria-pressed')).toBe('true');
  expect(document.querySelector('aside')?.textContent).toContain('Not serving');
  button('Full details')?.click();
  flushSync();
  expect(document.querySelector('.detail h2')?.textContent).toBe(vault.name);
  button('Previous')?.click();
  flushSync();
  expect(store.shown?.name).toBe('tracks.example.com');
  button('Back to list')?.click();
  flushSync();
  expect(store.machine).toBe('');
  store.machine = vault.deviceId;
  flushSync();
  expect(text()).toContain('Check all includes hidden routes');
  expect(text()).toContain('This route is outside the current list filters.');
  expect(store.filter).toBe('PROVEN');
  expect(calls.checked).toEqual([]);
  expect(calls.removed).toEqual([]);
});
