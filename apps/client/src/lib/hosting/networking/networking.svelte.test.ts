// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import type { Container, ContainerNetwork, ImageUpdate } from '$lib/containers/api';
import type { HubResult } from '$lib/hub/hub';
import inventory from '../../../../../../crates/anima-cli/tests/it/containers/network_inventory.json';
import HostingList from '../HostingList.svelte';
import { fakeHosting } from '../hosting.fixture';
import { HostingStore } from '../store.svelte';

let screen: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  if (screen !== undefined) await unmount(screen);
  document.body.replaceChildren();
});

it('H83 discovers only the selected machine and joins its reported network names without protected details', async () => {
  installAnimations();
  const target = inventory.machines[0];
  if (target === undefined) throw new Error('The synthetic target is required.');
  const calls = fakeHosting();
  const updates = vi.fn(() => Promise.resolve({ ok: true as const, value: inventory.updates as ImageUpdate[] }));
  const networks = vi.fn<(id: string) => Promise<HubResult<readonly ContainerNetwork[]>>>()
    .mockResolvedValueOnce({ ok: false, error: { code: 'CONFLICT', message: 'Synthetic network read refusal.' } })
    .mockResolvedValue({ ok: true, value: inventory.networks });
  const store = new HostingStore({
    ...calls, updates,
    machine: (id) => ({ ...calls.logs, networks: () => networks(id) }),
    machines: () => Promise.resolve({ ok: true, value: inventory.machines.map((machine) => ({ ...machine, state: 'UP' })) }),
    containers: (id) => Promise.resolve({ ok: true, value: id === target.id ? inventory.containers as Container[] : [] }),
  });
  store.view = 'containers';
  store.machine = target.id;
  screen = mount(HostingList, { target: document.body, props: { store, showConnections: true } });
  await store.load();
  flushSync();
  expect(updates).not.toHaveBeenCalled();
  expect(networks).not.toHaveBeenCalled();
  await store.checkUpdates();
  expect(updates).toHaveBeenCalledExactlyOnceWith(target.id);
  flushSync();
  const table = document.querySelector('table')?.textContent;
  for (const mark of ['Newer image', 'Registry did not answer', 'Up to date']) expect(table).toContain(mark);
  document.querySelector<HTMLButtonElement>('button[aria-label="Ports and networks for paper-web"]')?.click();
  flushSync();
  await Promise.resolve();
  flushSync();
  expect(networks).toHaveBeenCalledExactlyOnceWith(target.id);
  const dialog = document.querySelector('[role="dialog"]');
  expect(dialog?.textContent).toContain('Synthetic network read refusal.');
  [...(dialog?.querySelectorAll('button') ?? [])].find((button) => button.textContent.trim() === 'Read again')?.click();
  await Promise.resolve();
  flushSync();
  expect(networks.mock.calls).toEqual([[target.id], [target.id]]);
  expect(dialog?.textContent).toContain('0.0.0.0:8080->80/tcp');
  const ports = dialog?.querySelectorAll('[aria-label="Reported ports"] code') ?? [];
  expect([...ports].map(port => port.textContent)).toEqual(['0.0.0.0:8080->80/tcp', '443/tcp']);
  expect(dialog?.textContent).toContain('paper_front');
  expect(dialog?.textContent).not.toContain('paper_shadow');
  expect(calls.logs.detailsAsked).toEqual([]);
  expect(calls.logs.logsAsked).toEqual([]);
});
