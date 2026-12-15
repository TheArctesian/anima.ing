// @vitest-environment jsdom
import type { TypedDocumentNode } from '@graphql-typed-document-node/core';
import { parse } from 'graphql';
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import type { Connection, Hub } from '$lib/hub/hub';
import { browserClock } from '$lib/motion/loading/loading';
import { fakeHub } from '../hub.fixture';
import { endTransitionsAtOnce } from '../transitions.fixture';
import DeviceScreen from './DeviceScreen.svelte';
import { heldHub } from './held.fixture';
import { CARDS, device, devicesAnswer, url } from './screen.fixture.svelte';
import { forgetAtSignOut, forgetStandingDevices, standingDevices } from './standing.svelte';

vi.mock('motion', async (importOriginal) => ({
  ...(await importOriginal<typeof import('motion')>()),
  animate: (await import('../../motion/engine.fixture')).fakeRun,
}));

const current = vi.hoisted(() => ({ hub: undefined as unknown }));
vi.mock('$lib/hub/context', () => ({ useHub: () => current.hub }));

endTransitionsAtOnce();

const RENAME = parse('mutation Rename { renamed }') as TypedDocumentNode<unknown, Record<string, never>>;

let app: ReturnType<typeof mount> | undefined;

async function settle(): Promise<void> {
  for (let round = 0; round < 6; round += 1) await Promise.resolve();
  flushSync();
}

async function visit(hub: Hub): Promise<void> {
  current.hub = hub;
  url.query = CARDS;
  app = mount(DeviceScreen, {
    target: document.body,
    props: { get query() { return url.query; }, onQueryChange: () => undefined, onAddDevice: () => undefined, onConnect: () => undefined },
  });
  await settle();
}

async function leave(): Promise<void> {
  if (app) await unmount(app);
  app = undefined;
}

function answering(devices = [device('a'), device('b')]) {
  const answers: Record<string, unknown> = { Devices: devicesAnswer(devices), Tags: { tags: [] }, Sites: { sites: [] } };
  return { answers, fake: fakeHub(answers) };
}

const names = () => [...document.querySelectorAll('article h2')].map((node) => node.textContent.trim());
const asked = (fake: ReturnType<typeof fakeHub>) => ['Devices', 'Tags', 'Sites'].map((name) => fake.requests.filter((request) => request.operation === name).length);

afterEach(async () => {
  await leave();
  document.body.innerHTML = '';
});

/** A hub whose status the test moves: a refusal by the hub is a new `refusals` count (FND-007). */
function movableHub(hub: Hub) {
  const link = $state<{ connection: Connection; refusals: number }>({ connection: 'connected', refusals: 0 });
  const moved: Hub = { ...hub, status: { get current() { return { connection: link.connection, lastContactAt: null, refusals: link.refusals }; } } };
  return { link, hub: moved };
}

const write = (source: string, actorKind: string | null = 'USER') => ({ eventAdded: { source, actorKind } });

it('DEV-001: a return shows the held rows at once and reads only the page again behind them', async () => {
  const held = heldHub();
  await visit(held.hub);
  held.held[0]?.release([device('a'), device('b')]);
  await settle();
  await leave();
  await visit(held.hub);
  expect(names()).toEqual(['Device a', 'Device b']);
  expect(held.held).toHaveLength(2);
  held.held[1]?.release([device('a')]);
  await settle();
  expect(names()).toEqual(['Device a']);
  expect(['Tags', 'Sites'].map((name) => held.requests.filter((request) => request.operation === name).length)).toEqual([1, 1]);
});

it('DEV-002: a change by a different session reaches the shown list, and a status event of the hub reads nothing', async () => {
  const { answers, fake } = answering();
  await visit(fake.hub);
  answers['Devices'] = devicesAnswer([device('a', { name: 'Renamed' }), device('b')]);
  fake.push('DeviceWrites', write('CHECK', 'HUB'));
  await settle();
  expect(asked(fake)).toEqual([1, 1, 1]);
  fake.push('DeviceWrites', write('DEVICE', 'AGENT'));
  await settle();
  expect(names()).toEqual(['Renamed', 'Device b']);
  expect(asked(fake)).toEqual([2, 1, 1]);
});

it('DEV-002: a device deleted by a different session while the screen is away is gone on return, with the tags and the sites', async () => {
  const { answers, fake } = answering();
  await visit(fake.hub);
  await leave();
  answers['Devices'] = devicesAnswer([device('a')]);
  fake.push('DeviceWrites', write('DEVICE'));
  await settle();
  expect(asked(fake)).toEqual([1, 1, 1]);
  await visit(fake.hub);
  await settle();
  expect(names()).toEqual(['Device a']);
  expect(asked(fake)).toEqual([2, 2, 2]);
});

it('FND-007: a refusal by the hub drops the shown rows, the tags and the sites of the session at once', async () => {
  const { answers, fake } = answering();
  answers['Tags'] = { tags: ['rack'] };
  const { link, hub } = movableHub(fake.hub);
  await visit(hub);
  const before = standingDevices(hub, browserClock);
  expect([names(), before.tags.names]).toEqual([['Device a', 'Device b'], ['rack']]);
  link.refusals = 1;
  flushSync();
  expect([before.listing.list, before.tags.names, before.sites.options]).toEqual([null, [], []]);
  await settle();
  expect(names()).toEqual([]);
  expect(fake.listeners('HeartbeatAdded') + fake.listeners('DeviceWrites')).toBe(0);
  await leave();
  answers['Devices'] = { code: 'UNAUTHENTICATED', message: 'Log in again.' };
  await visit(hub);
  expect(names()).toEqual([]);
  forgetStandingDevices(hub);
});

it('DEV-001: after a write the return reads the list, the tags and the sites again', async () => {
  const { answers, fake } = answering();
  await visit(fake.hub);
  await leave();
  answers['Devices'] = devicesAnswer([device('a', { name: 'Renamed' })]);
  await fake.hub.request(RENAME, {});
  await visit(fake.hub);
  await settle();
  expect(names()).toEqual(['Renamed']);
  expect(asked(fake)).toEqual([2, 2, 2]);
});

it('DEV-002: a socket that opens again renews the subscriptions and reads the list again', async () => {
  const { answers, fake } = answering();
  const link = $state<{ connection: Connection }>({ connection: 'connected' });
  const hub: Hub = { ...fake.hub, status: { get current() { return { connection: link.connection, lastContactAt: null }; } } };
  await visit(hub);
  await leave();
  answers['Devices'] = devicesAnswer([device('a'), device('c')]);
  link.connection = 'unreachable';
  flushSync();
  link.connection = 'connected';
  flushSync();
  await settle();
  expect(fake.subscriptions.filter((subscription) => subscription.operation === 'HeartbeatAdded')).toHaveLength(2);
  expect(fake.listeners('HeartbeatAdded')).toBe(1);
  await visit(hub);
  expect(names()).toEqual(['Device a', 'Device c']);
  forgetStandingDevices(hub);
});

it('FND-007: after a sign-out the next session shows no row of the one before', async () => {
  const held = heldHub();
  await visit(held.hub);
  held.held[0]?.release([device('a')]);
  await settle();
  await leave();
  forgetStandingDevices(held.hub);
  await visit(held.hub);
  expect(names()).toEqual([]);
  expect(held.held).toHaveLength(2);
  expect(held.listeners('HeartbeatAdded')).toBe(1);
});

it('FND-007: the shell drops the held devices on a signed-out page and keeps them on any other page', async () => {
  const held = heldHub();
  await visit(held.hub);
  held.held[0]?.release([device('a')]);
  await settle();
  await leave();
  forgetAtSignOut(held.hub, false);
  expect(standingDevices(held.hub, browserClock).listing.list).not.toBeNull();
  expect(held.listeners('HeartbeatAdded')).toBe(1);
  forgetAtSignOut(held.hub, true);
  expect(held.listeners('HeartbeatAdded')).toBe(0);
  await visit(held.hub);
  expect(names()).toEqual([]);
  forgetStandingDevices(held.hub);
});
