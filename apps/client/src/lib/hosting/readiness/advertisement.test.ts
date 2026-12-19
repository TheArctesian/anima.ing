// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { fakeCalls as fakeRoutes } from '$lib/application-routes/tests/routes.fixture';
import { fakeCalls as fakeCatalogue } from '$lib/containers/containers.fixture';
import type { HubResult } from '$lib/hub/hub';
import { fakeCopies } from '$lib/model-copies/tests/copies.fixture';
import type { Machine } from '../api';
import { fakeHosting, popWithWork } from '../hosting.fixture';
import { MachinePageStore } from '../machines/page.svelte';
import { LINUX_ONLY, advertisementNext } from './advertisement';
import type { ToolProbe } from './api';
import MachineReadiness from './MachineReadiness.svelte';
import { nextSteps } from './readiness.fixture';

const LISTED = { ok: true, value: [{ id: 'm-pop', name: 'pop-os' }] } as const;
const UNLISTED = { ok: true, value: [] } as const;
const REFUSED = { ok: false, error: { code: 'FORBIDDEN', message: 'No list.' } } as const;
const on = { onAtMachine: true, onInHub: true, heldOffUntil: null };
const STEP = { hubWorkOff: false, machineOwner: true, linuxOnly: false };
const NOTE = { hubWorkOff: false, machineOwner: true, linuxOnly: true };
const LIMIT = { hubWorkOff: false, machineOwner: false, linuxOnly: true };

/** The daemon's tool inventory row of pop-os, reported from `os`. */
const inventory = (os: string): HubResult<ToolProbe | null> => ({ ok: true, value: { device: { id: 'm-pop' }, foundAt: '2026-12-19T12:00:00Z', os, tools: [] } });
const recorded = (os: Machine['os']): Machine => ({ ...popWithWork(on), os });

let panel: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  if (panel !== undefined) await unmount(panel);
  panel = undefined;
  document.body.replaceChildren();
});

it('H227 without an inventory lets the record decide, and its default Other keeps the step with the note', () => {
  for (const tools of [null, { ok: true, value: null } as const, REFUSED]) {
    expect(advertisementNext(recorded('LINUX'), UNLISTED, tools)).toEqual(STEP);
    for (const os of ['MACOS', 'WINDOWS', 'ANDROID'] as const) expect(advertisementNext(recorded(os), UNLISTED, tools)).toEqual(LIMIT);
    expect(advertisementNext(recorded('OTHER'), UNLISTED, tools)).toEqual(NOTE);
  }
  expect(advertisementNext(recorded('MACOS'), REFUSED, null).linuxOnly).toBe(true);
  expect(advertisementNext(recorded('MACOS'), null, null).linuxOnly).toBe(false);
});

it('H227 lets the inventory of the daemon outrank the record, since one build sends both it and the claims', () => {
  expect(advertisementNext(recorded('OTHER'), UNLISTED, inventory('linux'))).toEqual(STEP);
  expect(advertisementNext(recorded('LINUX'), UNLISTED, inventory('macos'))).toEqual(LIMIT);
});

it('H227 gives a listed machine neither step nor limit, and keeps the Hub operator first with the switch off', () => {
  expect(advertisementNext(recorded('LINUX'), LISTED, inventory('macos'))).toEqual({ hubWorkOff: false, machineOwner: false, linuxOnly: false });
  const off = (os: Machine['os']): Machine => ({ ...popWithWork({ ...on, onInHub: false }), os });
  expect(advertisementNext(off('MACOS'), UNLISTED, null)).toEqual({ hubWorkOff: true, machineOwner: false, linuxOnly: true });
  expect(advertisementNext(off('OTHER'), UNLISTED, null)).toEqual({ hubWorkOff: true, machineOwner: false, linuxOnly: false });
});

/** The lines of the Compose advertisement row of the panel of `machine`, with the inventory row `tools`. */
async function composeLines(machine: Machine, tools: HubResult<ToolProbe | null>): Promise<string[]> {
  const hosting = fakeHosting();
  hosting.machines = () => Promise.resolve({ ok: true, value: [machine] });
  vi.spyOn(hosting.apply, 'targets').mockResolvedValue(UNLISTED);
  const metrics = { series: () => Promise.resolve({ ok: true, value: null } as const) };
  const calls = { hosting, metrics, copies: fakeCopies(), routes: fakeRoutes([]), catalogue: fakeCatalogue(), tools: () => Promise.resolve(tools) };
  const store = new MachinePageStore('m-pop', calls, false);
  await store.load();
  panel = mount(MachineReadiness, { target: document.body, props: { machine, store } });
  flushSync();
  const compose = [...document.querySelectorAll('dl > div')].find((row) => row.querySelector('dt')?.textContent === 'Compose advertisement');
  return [...(compose?.querySelectorAll('dd') ?? [])].map((line) => line.textContent.trim());
}

it('H227: the panel of a Mac recorded as Linux gives its owner no Compose step and says that Hosting takes Linux machines only', async () => {
  expect(await composeLines(recorded('LINUX'), inventory('macos'))).toEqual(['No recent advertisement', LINUX_ONLY]);
  expect(nextSteps()).toEqual([]);
});

it('H227: the panel of a machine recorded as Other with no inventory keeps the owner step, with the limit as a note', async () => {
  const owner = 'Machine owner · Check Hosting and the applications program on this machine.';
  expect(await composeLines(recorded('OTHER'), { ok: true, value: null })).toEqual(['No recent advertisement', owner, LINUX_ONLY]);
});
