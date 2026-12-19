// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { fakeCalls as fakeRoutes } from '$lib/application-routes/tests/routes.fixture';
import { fakeCalls as fakeCatalogue } from '$lib/containers/containers.fixture';
import type { Hub } from '$lib/hub/hub';
import { fakeCopies } from '$lib/model-copies/tests/copies.fixture';
import scenario from '../../../../../../crates/anima-cli/tests/it/hosting/readiness.json';
import { hostingApi, type Machine } from '../api';
import { fakeHosting, popWithWork } from '../hosting.fixture';
import { MachinePageStore } from '../machines/page.svelte';
import { LINUX_ONLY, advertisementNext } from './advertisement';
import MachineReadiness from './MachineReadiness.svelte';
import { nextSteps, rowLines } from './readiness.fixture';

const LISTED = { ok: true, value: [{ id: 'm-pop', name: 'pop-os' }] } as const;
const UNLISTED = { ok: true, value: [] } as const;
const on = { onAtMachine: true, onInHub: true, heldOffUntil: null };

let panel: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  if (panel !== undefined) await unmount(panel);
  panel = undefined;
  document.body.replaceChildren();
});

it('H227 gives the machine-owner Compose step only for a Linux record, and the limit for each other record', () => {
  expect(advertisementNext(popWithWork(on), UNLISTED)).toEqual({ hubWorkOff: false, machineOwner: true, linuxOnly: false });
  for (const os of ['MACOS', 'WINDOWS', 'ANDROID', 'OTHER'] as const) {
    expect(advertisementNext({ ...popWithWork(on), os }, UNLISTED)).toEqual({ hubWorkOff: false, machineOwner: false, linuxOnly: true });
  }
  const refused = { ok: false, error: { code: 'FORBIDDEN', message: 'No list.' } } as const;
  expect(advertisementNext({ ...popWithWork(on), os: 'MACOS' }, refused).linuxOnly).toBe(true);
  expect(advertisementNext({ ...popWithWork(on), os: 'MACOS' }, null).linuxOnly).toBe(false);
});

it('H227 trusts the Compose list over the record: only a claim from Linux is listed', () => {
  expect(advertisementNext({ ...popWithWork(on), os: 'OTHER' }, LISTED)).toEqual({ hubWorkOff: false, machineOwner: false, linuxOnly: false });
});

it('H227 keeps the Hub operator first for a Mac whose Hub switch is off, beside the limit', () => {
  const mac: Machine = { ...popWithWork({ ...on, onInHub: false }), os: 'MACOS' };
  expect(advertisementNext(mac, UNLISTED)).toEqual({ hubWorkOff: true, machineOwner: false, linuxOnly: true });
});

it('H227: the panel of a Mac gives its owner no Compose step and says that Hosting takes Linux machines only', async () => {
  const hosting = fakeHosting();
  const mac: Machine = { ...popWithWork(on), os: 'MACOS' };
  hosting.machines = () => Promise.resolve({ ok: true, value: [mac] });
  vi.spyOn(hosting.apply, 'targets').mockResolvedValue(UNLISTED);
  const metrics = { series: () => Promise.resolve({ ok: true, value: null } as const) };
  const store = new MachinePageStore('m-pop', { hosting, metrics, copies: fakeCopies(), routes: fakeRoutes([]), catalogue: fakeCatalogue() }, false);
  await store.load();
  panel = mount(MachineReadiness, { target: document.body, props: { machine: mac, store } });
  flushSync();
  expect(rowLines('Compose advertisement')).toEqual(['No recent advertisement', LINUX_ONLY]);
  expect(nextSteps()).toEqual([]);
});

// H226, T8 of H176: gum of the CLI scenario, as the Hub answers it. SSH is on and a credential is stored, but the Hub has
// accepted no host key; its daemon is on the Compose list.
it('H226: a machine with a credential and no accepted host key gets the SSH step of the Hub operator and no Docker read', async () => {
  const gum = scenario.machines.find(({ device }) => device.name === 'gum')?.device;
  if (gum === undefined) throw new Error('The scenario needs gum.');
  const page = { devices: { pageInfo: { hasNextPage: false, endCursor: null }, edges: [{ node: { ...gum, host: 'gum.example', readings: null } }] } };
  const hosting = fakeHosting();
  hosting.machines = hostingApi({ request: (() => Promise.resolve({ ok: true, value: page })) as Hub['request'] }).machines;
  vi.spyOn(hosting.apply, 'targets').mockResolvedValue({ ok: true, value: [{ id: gum.id, name: gum.name }] });
  const metrics = { series: () => Promise.resolve({ ok: true, value: null } as const) };
  const store = new MachinePageStore(gum.id, { hosting, metrics, copies: fakeCopies(), routes: fakeRoutes([]), catalogue: fakeCatalogue() }, false);
  await store.load();
  if (store.machine === null) throw new Error(store.problem);
  panel = mount(MachineReadiness, { target: document.body, props: { machine: store.machine, store } });
  flushSync();
  expect(rowLines('Saved SSH setup')).toEqual(['Anima has no accepted SSH host key for this device.', 'Hub operator · Open SSH settings']);
  expect(rowLines('Docker access')).toEqual(['Not checked']);
  expect(rowLines('Compose advertisement')).toEqual(['Recently advertised']);
  expect(nextSteps()).toEqual(['Hub operator · Open SSH settings']);
  // The same path as the step ssh_host_key_unaccepted of `anima hosting setup`.
  expect(document.querySelector('dd.next a')?.getAttribute('href')).toBe(`/devices/${gum.id}?tab=settings&section=ssh`);
  expect(hosting.containersAsked).toEqual([]);
  expect(hosting.storageAsked).toEqual([]);
});
