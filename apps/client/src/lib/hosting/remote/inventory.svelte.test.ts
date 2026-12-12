// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { expect, it, vi } from 'vitest';
import { NOW } from '$lib/application-routes/tests/routes.fixture';
import { fakeHosting } from '../hosting.fixture';
import HostingList from '../HostingList.svelte';
import { figures } from '../overview/overview';
import { HostingStore } from '../store.svelte';
import { AndroidInventory } from './inventory.svelte';

const phone = { id: 'phone', name: 'Galaxy', state: 'UNKNOWN' as const, androidNode: true, linkAddress: 'fd00::2' };
const links = ['1', '2'].map((key) => ({
  key, address: `fd00::${key}`, name: 'Galaxy', fingerprint: key, path: 'DIRECT' as const, relay: null, expiresAt: null, streams: 0,
}));
const running = { active: 'caddy', installed: ['valkey', 'caddy'], bundled: ['valkey', 'caddy'], paused: false };

it('counts a paired server, updates after stop and drops unconfirmed controls without calling Docker', async () => {
  const calls = fakeHosting();
  calls.machines = async () => ({ ok: true, value: [phone] });
  const command = vi.fn().mockResolvedValueOnce(running).mockResolvedValueOnce({ ...running, active: '' }).mockResolvedValueOnce(undefined);
  const android = new AndroidInventory({ devices: async () => ({ ok: true, value: links }), command });
  const hosting = new HostingStore(calls, android);
  const counts = () => figures({ hosting, routes: { status: 'ready', problem: '', routes: [] }, now: NOW }).map((f) => f.value);
  await hosting.load();
  expect(command).toHaveBeenCalledWith('2', 'status');
  expect(counts()).toEqual(['1', '1', '0']);
  expect(calls.containersAsked).toEqual([]);
  const app = mount(HostingList, { target: document.body, props: { store: hosting } });
  try {
    const stop = [...document.querySelectorAll('tbody button')].find((button) => button.textContent?.trim() === 'Stop');
    expect(stop).toBeDefined();
    (stop as HTMLButtonElement).click();
    await vi.waitFor(() => expect(counts()[1]).toBe('0'));
    expect(command).toHaveBeenLastCalledWith('2', 'stop-caddy');
    hosting.search = 'valkey';
    flushSync();
    expect(document.querySelector('tbody')?.textContent).toContain('Valkey');
    expect(document.querySelector('tbody')?.textContent).not.toContain('Caddy');
    hosting.search = '';
    await hosting.load();
    flushSync();
    expect(document.querySelector('tbody')?.textContent).toContain('No confirmed result');
    expect(document.querySelector('tbody button')).toBeNull();
  } finally {
    await unmount(app);
  }
});

it('never targets a namesake, an ambiguous address or an unrelated machine', async () => {
  const command = vi.fn();
  const inventory = new AndroidInventory({ devices: async () => ({ ok: true, value: [...links, ...links] }), command });
  await inventory.load([phone, { ...phone, linkAddress: 'fd00::3' }, { ...phone, androidNode: false }]);
  expect(command).not.toHaveBeenCalled();
  expect(inventory.hosts).toHaveLength(2);
});
