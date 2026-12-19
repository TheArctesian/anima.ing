// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it } from 'vitest';
import { fakeCalls as fakeRoutes } from '$lib/application-routes/tests/routes.fixture';
import { fakeCalls as fakeCatalogue } from '$lib/containers/containers.fixture';
import { thisComputerDevice } from '$lib/desktop/daemon/state.svelte';
import { installAnimations } from '$lib/forms/animations.fixture';
import { fakeCopies } from '$lib/model-copies/tests/copies.fixture';
import { fakeHosting } from '../hosting.fixture';
import { MachinePageStore } from '../machines/page.svelte';
import type { VersionReport } from './api';
import MachineReadiness from './MachineReadiness.svelte';

let screen: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  if (screen !== undefined) await unmount(screen);
  screen = undefined;
  thisComputerDevice.id = null;
  document.body.replaceChildren();
});

/** The lines of the version row of pop-os, whose last daemon report the Hub answers with `report`. */
async function versionRow(report: VersionReport): Promise<string[]> {
  installAnimations();
  const metrics = { series: () => Promise.resolve({ ok: true as const, value: null }) };
  const calls = { hosting: fakeHosting(), metrics, copies: fakeCopies(), routes: fakeRoutes([]), catalogue: fakeCatalogue(),
    version: () => Promise.resolve({ ok: true as const, value: report }) };
  const store = new MachinePageStore('m-pop', calls, false);
  await store.load();
  if (store.machine === null) throw new Error('The synthetic machine is required.');
  screen = mount(MachineReadiness, { target: document.body, props: { machine: store.machine, store } });
  flushSync();
  const row = [...document.querySelectorAll('dl > div')].find((each) => each.querySelector('dt')?.textContent === 'Daemon version at last check');
  return [...(row?.querySelectorAll('dd') ?? [])].map((line) => line.textContent.trim());
}

const waits = { id: 'm-pop', metricsSource: 'DAEMON', metricsStale: true, daemonVersion: '1.2.3', daemonNeed: 'KEYCHAIN' } as const;

it('H223 shows the R-364 words beside a stale version whose daemon waits in the Keychain', async () => {
  expect(await versionRow(waits)).toEqual([
    'No fresh daemon report. Refresh after the next report.',
    'DAEMON_STALE',
    'The daemon of pop-os needs you: on that Mac, macOS asks whether it may read its key in the Keychain. Allow it there.',
  ]);
});

it('H223 gives the words for this computer on the machine that waits', async () => {
  thisComputerDevice.id = 'm-pop';
  expect((await versionRow(waits)).at(-1)).toMatch(/^The daemon of this computer needs you: macOS asks/u);
});

it('H223 adds no line beside a stale version whose daemon waits for nobody', async () => {
  expect(await versionRow({ ...waits, daemonNeed: null })).toEqual(['No fresh daemon report. Refresh after the next report.', 'DAEMON_STALE']);
});
