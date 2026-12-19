// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { fakeCalls as fakeRoutes } from '$lib/application-routes/tests/routes.fixture';
import { fakeCalls as fakeCatalogue } from '$lib/containers/containers.fixture';
import { fakeCopies } from '$lib/model-copies/tests/copies.fixture';
import type { Machine } from '../api';
import { fakeHosting, popWithWork } from '../hosting.fixture';
import { MachinePageStore } from '../machines/page.svelte';
import { LINUX_ONLY, advertisementNext } from './advertisement';
import MachineReadiness from './MachineReadiness.svelte';
import { nextSteps } from './readiness.fixture';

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
  const compose = [...document.querySelectorAll('dl > div')].find((row) => row.querySelector('dt')?.textContent === 'Compose advertisement');
  expect([...(compose?.querySelectorAll('dd') ?? [])].map((line) => line.textContent.trim())).toEqual(['No recent advertisement', LINUX_ONLY]);
  expect(nextSteps()).toEqual([]);
});
