// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { fakeCalls as fakeRoutes } from '$lib/application-routes/tests/routes.fixture';
import { fakeCalls as fakeCatalogue } from '$lib/containers/containers.fixture';
import type { Hub, HubResult } from '$lib/hub/hub';
import { fakeCopies } from '$lib/model-copies/tests/copies.fixture';
import scenario from '../../../../../../crates/anima-cli/tests/it/hosting/readiness.json';
import { hostingApi, type Machine } from '../api';
import { fakeHosting, popWithWork } from '../hosting.fixture';
import { MachinePageStore } from '../machines/page.svelte';
import { HOSTING_LIMIT, advertisementGuidance, listedIn, reportedOs, type AdvertisementEvidence } from './advertisement';
import type { ToolProbe } from './api';
import MachineReadiness from './MachineReadiness.svelte';
import { nextSteps, rowLines } from './readiness.fixture';

const OWNER = 'Machine owner · Check Hosting and the applications program on this machine.';
const REFUSED = { ok: false, error: { code: 'FORBIDDEN', message: 'Refused.' } } as const;
const unlisted: AdvertisementEvidence = { recordOs: 'LINUX', capabilityOs: null, listed: false, hubWorkOff: false };
const roles = (change: Partial<AdvertisementEvidence>) => advertisementGuidance({ ...unlisted, ...change }).map((line) => line.role);

/** The daemon's tool inventory row of pop-os, reported from `os`. */
const inventory = (os: string): HubResult<ToolProbe | null> => ({ ok: true, value: { device: { id: 'm-pop' }, foundAt: '2026-12-19T12:00:00Z', os, tools: [] } });
const recorded = (os: Machine['os']): Machine => ({ ...popWithWork({ onAtMachine: true, onInHub: true, heldOffUntil: null }), os });

let panel: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  if (panel !== undefined) await unmount(panel);
  panel = undefined;
  document.body.replaceChildren();
});

it('H227 without an inventory lets the record decide, and its default Other keeps the step with the limit as a note', () => {
  expect(advertisementGuidance(unlisted)).toEqual([{ role: 'machine-owner', text: OWNER }]);
  expect(roles({ recordOs: 'MACOS' })).toEqual(['machine-owner']);
  for (const recordOs of ['WINDOWS', 'ANDROID'] as const) expect(roles({ recordOs })).toEqual(['limit']);
  for (const recordOs of ['OTHER', undefined] as const) {
    expect(advertisementGuidance({ ...unlisted, recordOs })).toEqual([{ role: 'machine-owner', text: OWNER }, { role: 'note', text: HOSTING_LIMIT }]);
  }
  expect(advertisementGuidance({ ...unlisted, recordOs: 'WINDOWS' })).toEqual([{ role: 'limit', text: HOSTING_LIMIT }]);
});

it('H227 leaves a system that this build does not know unknown, as the command line does', () => {
  const note = ['machine-owner', 'note'];
  expect(roles({ recordOs: 'PLAN9' as AdvertisementEvidence['recordOs'] })).toEqual(note);
  expect(roles({ recordOs: 'LINUX', capabilityOs: 'freebsd' })).toEqual(note);
  expect(roles({ recordOs: 'IPADOS' })).toEqual(['limit']);
  expect(roles({ recordOs: 'OTHER', capabilityOs: 'android' })).toEqual(['limit']);
});

it('H227 lets the inventory of the daemon outrank the record, since one build sends both it and the claims', () => {
  expect(roles({ recordOs: 'OTHER', capabilityOs: 'linux' })).toEqual(['machine-owner']);
  expect(roles({ recordOs: 'LINUX', capabilityOs: 'windows' })).toEqual(['limit']);
  expect(roles({ recordOs: 'WINDOWS', capabilityOs: 'macos' })).toEqual(['machine-owner']);
  expect(reportedOs(inventory('macos'))).toBe('macos');
  for (const unread of [null, REFUSED, { ok: true, value: null } as const]) expect(reportedOs(unread)).toBeNull();
});

it('H227 gives a listed machine no line, waits for the list, and keeps the Hub switch first', () => {
  expect(roles({ capabilityOs: 'windows', listed: true })).toEqual([]);
  expect(roles({ recordOs: 'WINDOWS', listed: null })).toEqual([]);
  expect(roles({ recordOs: 'WINDOWS', listed: 'refused' })).toEqual(['limit']);
  expect(roles({ recordOs: 'OTHER', listed: 'refused' })).toEqual([]);
  expect(roles({ recordOs: 'WINDOWS', hubWorkOff: true })).toEqual(['hub-switch', 'limit']);
  expect(roles({ recordOs: 'OTHER', hubWorkOff: true })).toEqual(['hub-switch']);
  expect([null, REFUSED, { ok: true, value: [{ id: 'm-pop', name: 'pop-os' }] } as const].map((targets) => listedIn(targets, 'm-pop'))).toEqual([null, 'refused', true]);
});

/** The lines of the Compose advertisement row of the panel of `machine`, with the inventory row `tools`. */
async function composeLines(machine: Machine, tools: HubResult<ToolProbe | null>): Promise<string[]> {
  const hosting = fakeHosting();
  hosting.machines = () => Promise.resolve({ ok: true, value: [machine] });
  vi.spyOn(hosting.apply, 'targets').mockResolvedValue({ ok: true, value: [] });
  const metrics = { series: () => Promise.resolve({ ok: true, value: null } as const) };
  const calls = { hosting, metrics, copies: fakeCopies(), routes: fakeRoutes([]), catalogue: fakeCatalogue(), tools: () => Promise.resolve(tools) };
  const store = new MachinePageStore('m-pop', calls, false);
  await store.load();
  panel = mount(MachineReadiness, { target: document.body, props: { machine, store } });
  flushSync();
  const compose = [...document.querySelectorAll('dl > div')].find((row) => row.querySelector('dt')?.textContent === 'Compose advertisement');
  return [...(compose?.querySelectorAll('dd') ?? [])].map((line) => line.textContent.trim());
}

it('H227: the panel of a Windows machine recorded as Linux gives its owner no Compose step and says which machines host', async () => {
  expect(await composeLines(recorded('LINUX'), inventory('windows'))).toEqual(['No recent advertisement', HOSTING_LIMIT]);
  expect(nextSteps()).toEqual([]);
});

it('H62: the panel of a Mac with no recent advertisement gives its owner the Compose step', async () => {
  expect(await composeLines(recorded('MACOS'), inventory('macos'))).toEqual(['No recent advertisement', OWNER]);
});

it('H227: the panel of a machine recorded as Other with no inventory keeps the owner step, with the limit as a note', async () => {
  expect(await composeLines(recorded('OTHER'), { ok: true, value: null })).toEqual(['No recent advertisement', OWNER, HOSTING_LIMIT]);
  expect(nextSteps()).toEqual([OWNER]);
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
