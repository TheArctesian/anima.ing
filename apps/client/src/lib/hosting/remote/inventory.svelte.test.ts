// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { expect, it, vi } from 'vitest';
import { RoutesStore } from '$lib/application-routes/store.svelte';
import { fakeCalls, NOW } from '$lib/application-routes/tests/routes.fixture';
import { fakeHosting, MACHINES } from '../hosting.fixture';
import HostingList from '../HostingList.svelte';
import { figures } from '../overview/overview';
import { HostingStore } from '../store.svelte';
import { AndroidInventory } from './inventory.svelte';

const phone = { id: 'phone', name: 'Galaxy', state: 'UP' as const, androidNode: true, linkAddress: 'fd00::2' };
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
    expect(counts()[0]).toBe('1');
    calls.machines = async () => ({ ok: true, value: [{ ...phone, state: 'DOWN' }] });
    command.mockResolvedValueOnce(running);
    await hosting.load();
    expect(counts()[0]).toBe('0');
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

it('keeps a pending stop on refresh and reconciles a lost receipt without sending a second stop', async () => {
  const pending = Promise.withResolvers<undefined>();
  const command = vi.fn().mockResolvedValueOnce(running).mockReturnValueOnce(pending.promise)
    .mockResolvedValueOnce({ ...running, active: '' });
  const inventory = new AndroidInventory({ devices: async () => ({ ok: true, value: links }), command });
  await inventory.load([phone]);
  const host = inventory.hosts[0];
  if (!host) throw new Error('Missing Android host');
  const stop = host.run('stop-caddy');
  await inventory.load([phone]);
  await host.run('stop-caddy');
  expect(inventory.hosts[0]).toBe(host);
  expect(host.busy).toBe(true);
  pending.resolve(undefined);
  await stop;
  expect(host.status?.active).toBe('');
  expect(command.mock.calls).toEqual([['2', 'status'], ['2', 'stop-caddy'], ['2', 'status']]);
});

it('reports an unconfirmed stop if the runner is still serving the app', async () => {
  const command = vi.fn().mockResolvedValue(running);
  const inventory = new AndroidInventory({ devices: async () => ({ ok: true, value: links }), command });
  await inventory.load([phone]);
  await inventory.hosts[0]?.run('stop-caddy');
  expect(inventory.hosts[0]?.message).toContain('Stop not confirmed');
  expect(command).toHaveBeenLastCalledWith('2', 'status');
});

it('counts both services and confirms a targeted stop while its sibling stays active', async () => {
  const both = { ...running, running: ['caddy', 'valkey'] };
  const command = vi.fn().mockResolvedValueOnce({ ...running, running: ['caddy'] })
    .mockResolvedValueOnce(both).mockResolvedValueOnce(undefined).mockResolvedValueOnce({ ...running, running: ['caddy'] });
  const android = new AndroidInventory({ devices: async () => ({ ok: true, value: links }), command });
  const calls = fakeHosting();
  calls.machines = async () => ({ ok: true, value: [phone] });
  const hosting = new HostingStore(calls, android);
  await hosting.load();
  const host = android.hosts[0];
  if (!host) throw new Error('Missing Android host');
  expect(host.canStart).toBe(true);
  await host.run('start-valkey');
  expect(host.apps.every((app) => app.active)).toBe(true);
  expect(figures({ hosting, routes: { status: 'ready', problem: '', routes: [] }, now: NOW }).map((f) => f.value)).toEqual(['1', '2', '0']);
  await host.run('stop-valkey');
  expect(host.message).toBe('');
  expect(host.apps.filter((app) => app.active).map((app) => app.id)).toEqual(['caddy']);
  expect(command.mock.calls.map((call) => call[1])).toEqual(['status', 'start-valkey', 'stop-valkey', 'status']);
});

it('controls Alpine separately from installed apps and checks a lost stop receipt once', async () => {
  const disabled = { ...running, running: ['caddy'], alpineEnabled: false };
  const command = vi.fn().mockResolvedValueOnce(disabled).mockResolvedValueOnce({ ...disabled, alpineEnabled: true })
    .mockResolvedValueOnce(undefined).mockResolvedValueOnce(disabled);
  const inventory = new AndroidInventory({ devices: async () => ({ ok: true, value: links }), command });
  await inventory.load([phone]);
  const host = inventory.hosts[0];
  if (!host) throw new Error('Missing phone');
  expect(host.filtered('alpine')[0]?.active).toBe(false);
  await host.run('start-alpine');
  expect(host.filtered('alpine')[0]?.active).toBe(true);
  expect(host.apps).toHaveLength(2);
  await host.run('stop-alpine');
  expect(host.message).toBe('');
  expect(host.filtered('alpine')[0]?.active).toBe(false);
  expect(host.filtered('caddy')[0]?.active).toBe(true);
  expect(command.mock.calls.map((call) => call[1])).toEqual(['status', 'start-alpine', 'stop-alpine', 'status']);
});

it.each(['applications', 'machine', 'fleet'])('refreshes Alpine on %s without overwriting newer actions', async (view) => {
  const calls = fakeHosting();
  calls.machines = async () => ({ ok: true, value: [phone] });
  const off = { ...running, running: ['caddy'], alpineEnabled: false };
  const on = { ...off, alpineEnabled: true };
  const pending = Promise.withResolvers<typeof on>();
  const command = vi.fn().mockResolvedValueOnce(off).mockResolvedValueOnce(on)
    .mockReturnValueOnce(pending.promise).mockResolvedValueOnce(off);
  const android = new AndroidInventory({ devices: async () => ({ ok: true, value: links }), command });
  const hosting = new HostingStore(calls, android);
  if (view === 'machine') {
    hosting.only = phone;
    await android.load([phone]);
  } else await hosting.load();
  const host = android.hosts[0];
  if (!host) throw new Error('Missing phone');
  const routes = view === 'fleet' ? new RoutesStore(fakeCalls([]), false) : undefined;
  vi.useFakeTimers();
  const app = mount(HostingList, { target: document.body, props: { store: hosting, routes } });
  try {
    flushSync();
    expect(document.querySelectorAll('tbody th[scope=row]')).toHaveLength(3);
    expect(document.body.textContent).toMatch(/All\s*3/);
    await vi.advanceTimersByTimeAsync(5000);
    expect(host.status?.alpineEnabled).toBe(true);
    await vi.advanceTimersByTimeAsync(10000);
    await host.run('stop-alpine');
    pending.resolve(on);
    await vi.advanceTimersByTimeAsync(0);
    expect(host.status?.alpineEnabled).toBe(false);
    expect(command.mock.calls.map((call) => call[1])).toEqual(['status', 'status', 'status', 'stop-alpine']);
  } finally {
    await unmount(app);
    vi.useRealTimers();
  }
});

it('submits the ordered steps to the paired phone, shows output and cancels by receipt ID', async () => {
  const calls = fakeHosting();
  calls.machines = async () => ({ ok: true, value: [phone] });
  const command = vi.fn().mockResolvedValue({ ...running, alpineEnabled: true });
  const receipt = { id: 'ab', steps: ['lower', 'sort', 'unique'], completed: 1, state: 'running', output: 'YW50Cg==' };
  const jobs = vi.fn().mockResolvedValueOnce([]).mockResolvedValueOnce([receipt])
    .mockResolvedValue([{ ...receipt, state: 'cancelled' }]);
  const android = new AndroidInventory({ devices: async () => ({ ok: true, value: links }), command, jobs });
  const hosting = new HostingStore(calls, android);
  await hosting.load();
  const app = mount(HostingList, { target: document.body, props: { store: hosting } });
  try {
    flushSync();
    const panel = document.querySelector<HTMLDetailsElement>('.pipeline details');
    if (!panel) throw new Error('No Alpine panel');
    panel.open = true;
    const button = (name: string) => {
      const match = [...panel.querySelectorAll('button')].find((b) => b.textContent?.trim() === name);
      if (!match) throw new Error(name);
      return match;
    };
    await vi.waitFor(() => expect(button('Submit job').disabled).toBe(false));
    const input = panel.querySelector('textarea');
    if (!input) throw new Error('No input');
    input.value = 'ANT\n';
    input.dispatchEvent(new Event('input', { bubbles: true }));
    button('Submit job').click();
    await vi.waitFor(() => expect(panel.querySelector('pre')?.textContent).toBe('ant\n'));
    expect(jobs).toHaveBeenCalledWith('2', 'submit-job', { id: expect.any(String), steps: receipt.steps, input: 'ANT\n' });
    button('Cancel job').click();
    await vi.waitFor(() => expect(panel.textContent).toContain('cancelled'));
    expect(jobs).toHaveBeenLastCalledWith('2', 'cancel-job', { id: 'ab', steps: [], input: '' });
  } finally {
    await unmount(app);
  }
});

it('keeps paired controls and Docker applications in the same filtered fleet', async () => {
  const calls = fakeHosting();
  calls.machines = async () => ({ ok: true, value: [...MACHINES, phone] });
  const command = vi.fn().mockResolvedValue({ ...running, alpineEnabled: true });
  const android = new AndroidInventory({ devices: async () => ({ ok: true, value: links }), command });
  const store = new HostingStore(calls, android);
  const routes = new RoutesStore(fakeCalls([]), false);
  await Promise.all([store.load(), routes.load()]);
  const app = mount(HostingList, { target: document.body, props: { store, routes } });
  try {
    flushSync();
    const table = document.querySelector('table[aria-label="Applications across machines"]');
    expect(table?.textContent).toContain('Galaxy');
    expect(table?.textContent?.toLowerCase()).toContain('immich');
    expect(calls.containersAsked).not.toContain(phone.id);
    store.machine = phone.id;
    flushSync();
    expect(table?.textContent).not.toContain('No matching applications');
    expect(table?.textContent?.toLowerCase()).not.toContain('immich');
    expect(table?.querySelector('.pipeline details')).toBeTruthy();
    store.search = 'Caddy';
    flushSync();
    expect(table?.textContent).toContain('Caddy');
    expect(table?.textContent).not.toContain('Valkey');
  } finally {
    await unmount(app);
  }
});

it('M6-7: an iPad accepts jobs only while its bound device confirms foreground consent', async () => {
  const command = vi.fn().mockResolvedValueOnce({ active: 'ios', running: [], installed: [], bundled: [], paused: false }).mockResolvedValueOnce(undefined);
  const jobs = vi.fn().mockResolvedValue([]);
  const inventory = new AndroidInventory({ devices: async () => ({ ok: true, value: links }), command, jobs });
  const calls = fakeHosting();
  calls.machines = async () => ({ ok: true, value: [{ ...phone, androidNode: false, iosNode: true, name: 'iPad' }] });
  const hosting = new HostingStore(calls, inventory);
  await hosting.load();
  const host = inventory.hosts[0];
  if (!host) throw new Error("Missing iPad");
  const app = mount(HostingList, { target: document.body, props: { store: hosting } });
  try {
    expect(document.body.textContent).toContain('Foreground jobs');
    expect(document.body.textContent).not.toContain('PRoot');
    expect(calls.containersAsked).toEqual([]);
    await host.jobs('jobs');
    expect(jobs).toHaveBeenCalledWith('2', 'jobs', undefined);
    await host.refreshStatus();
    await host.jobs('jobs');
    expect(jobs).toHaveBeenCalledTimes(1);
    expect(host.rows).toEqual([]);
  } finally {
    await unmount(app);
  }
});
