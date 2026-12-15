// @vitest-environment jsdom
import type { TypedDocumentNode } from '@graphql-typed-document-node/core';
import { parse } from 'graphql';
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import type { Connection, Hub } from '$lib/hub/hub';
import { fakeHub } from '../hub.fixture';
import { endTransitionsAtOnce } from '../transitions.fixture';
import DeviceScreen from './DeviceScreen.svelte';
import { heldHub } from './held.fixture';
import { CARDS, device, devicesAnswer, url } from './screen.fixture.svelte';
import { forgetStandingDevices } from './standing';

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

it('DEV-001: a return to the screen asks the hub nothing and shows the rows at once', async () => {
  const { fake } = answering();
  await visit(fake.hub);
  await leave();
  await visit(fake.hub);
  expect(names()).toEqual(['Device a', 'Device b']);
  expect(asked(fake)).toEqual([1, 1, 1]);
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
