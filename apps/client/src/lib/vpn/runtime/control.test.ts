// @vitest-environment jsdom
import { afterEach, expect, it, vi } from 'vitest';
import type { Hub } from '$lib/hub/hub';
import type { LinkDevice } from '$lib/link/api';
import { controls, start } from './control';
import { fastest, read, remember, write } from './preferences';
import { cleanup, rentals, update } from './rentals';
import { settings } from './settings';

const mock = vi.hoisted(() => ({
  changeExit: vi.fn(), requestExit: vi.fn(), cloud: vi.fn(), devices: vi.fn(), trayCommands: vi.fn(() => vi.fn()),
}));
vi.mock('$lib/desktop/link/exit', () => ({ ...mock, notify: vi.fn() }));
vi.mock('$lib/desktop/link/shell', () => ({ readLink: async () => ({ ok: true, value: { publicKey: 'here' } }) }));
vi.mock('$lib/link/api', () => ({ linkApi: () => mock, requestExit: mock.requestExit }));

const origin = 'https://test.invalid';
const hub = { address: { origin } } as Hub;
const options = { ...settings({}), node: 'Tokyo', hub: origin, target: 'tokyo', session: 'first', caller: 'here' };
const connected = { options, action: 'connect', value: 'Tokyo' } as const;
const idle = { action: 'stop', value: '' } as const;
const rental = { name: 'guest', label: 'Tokyo', id: 'instance', start: Date.now(), monthly: 5, expiry: 0, onDisconnect: true };

function peers(): LinkDevice[] {
  return ['Oslo', 'Tokyo', 'Paris'].map((name) => ({
    key: name.toLowerCase(), name, fingerprint: name + '-id', streams: 1, lastPresent: new Date().toISOString(),
  })) as LinkDevice[];
}

afterEach(() => {
  localStorage.clear();
  vi.clearAllMocks();
});

it('measures recent latency per hub and ignores expired samples', () => {
  remember(origin, { ...connected, traffic: { latency: 16, seconds: 2, download: 0, upload: 0, address: '' } });
  expect(fastest(origin, peers())?.name).toBe('Tokyo');
  expect(fastest('other', peers())?.name).toBe('Oslo');
  write(origin, '.rtt.tokyo', '1/16');
  expect(fastest(origin, peers())?.name).toBe('Oslo');
});

it('only switches to an explicitly trusted backup with the live session id', async () => {
  mock.devices.mockResolvedValue({ ok: true, value: peers() });
  mock.changeExit.mockResolvedValue(connected);
  mock.requestExit.mockResolvedValue('offer');
  expect(await start(hub, connected, () => false, 'backup')).toBe(false);
  write(origin, '.profiles', JSON.stringify({ 'trust.paris': 'on' }));
  await start(hub, connected, () => false, 'backup');
  expect(mock.changeExit).toHaveBeenCalledWith('connect', 'offer', { ...options, target: 'paris', node: 'Paris' });
});

it('resumes only the paused node after the deadline', async () => {
  mock.devices.mockResolvedValue({ ok: true, value: peers() });
  mock.changeExit.mockResolvedValue(connected);
  mock.requestExit.mockResolvedValue('offer');
  const shell = controls(hub);
  write(origin, '.pause', String(Date.now() + 60000));
  write(origin, '.resume', 'tokyo');
  await shell.tick(idle);
  expect(mock.requestExit).not.toHaveBeenCalled();
  write(origin, '.pause', '1');
  await shell.tick(idle);
  expect(mock.requestExit).toHaveBeenCalledWith(hub, 'tokyo', 'here');
  expect(read(origin, '.pause')).toBe('');
  shell.stop();
});

it('names the operator only for a connection from the tray', async () => {
  mock.devices.mockResolvedValue({ ok: true, value: peers() });
  mock.changeExit.mockResolvedValue(connected);
  mock.requestExit.mockResolvedValue('offer');
  await start(hub, idle, () => false, 'tray');
  expect(mock.changeExit).toHaveBeenLastCalledWith('connect', 'offer', expect.objectContaining({ startedBy: 'operator' }));
  write(origin, '.resume', 'tokyo');
  for (const mode of ['quick', 'resume'] as const) {
    expect(await start(hub, idle, () => false, mode)).toBe(true);
    expect(mock.changeExit).toHaveBeenLastCalledWith('connect', 'offer', expect.not.objectContaining({ startedBy: 'operator' }));
  }
});

it('waits for the exact new rental outside the VPN page', async () => {
  mock.devices.mockResolvedValue({ ok: true, value: peers() });
  mock.changeExit.mockResolvedValue(connected);
  const shell = controls(hub);
  write(origin, '.pending', 'Offline');
  write(origin, '.deadline', String(Date.now() + 60000));
  await shell.tick(idle);
  expect(mock.requestExit).not.toHaveBeenCalled();
  write(origin, '.pending', 'Tokyo');
  await shell.tick(idle);
  expect(mock.requestExit).toHaveBeenCalledWith(hub, 'tokyo', 'here');
  expect(read(origin, '.pending')).toBe('');
  shell.stop();
});

it('preserves a rental during drops and only deletes its matching id after disconnect', async () => {
  update(origin, rental.id, rental);
  await cleanup(origin, idle);
  await cleanup(origin, connected);
  await cleanup(origin, { ...connected, action: 'blocked' });
  expect(mock.cloud).not.toHaveBeenCalled();
  mock.cloud.mockResolvedValue({});
  await cleanup(origin, idle);
  expect(mock.cloud).toHaveBeenCalledExactlyOnceWith({ action: 'destroy', name: 'guest', label: 'Tokyo', vault: origin, confirm: 'instance' });
  expect(rentals(origin)).toEqual([]);
});

it('retains failed expiry for retry and keeps permanent nodes', async () => {
  update(origin, rental.id, { ...rental, expiry: 1 });
  update(origin, 'other', { ...rental, id: 'other', onDisconnect: false });
  mock.cloud.mockRejectedValueOnce(new Error('offline'));
  await cleanup(origin, idle);
  expect(rentals(origin).find((r) => r.id === rental.id)?.failed).toBe(true);
  await cleanup(origin, idle);
  expect(rentals(origin).map((r) => r.id)).toEqual(['other']);
});

it('reconciles a lost reply by label before permitting expiry', async () => {
  const row = { ...rental, id: 'pending:Tokyo', start: Date.now() - 120000, expiry: 1 };
  update(origin, row.id, row);
  mock.cloud.mockResolvedValueOnce({ id: 'verified' });
  await cleanup(origin, idle);
  expect(mock.cloud).toHaveBeenCalledExactlyOnceWith({ action: 'status', name: 'guest', label: 'Tokyo', vault: origin });
  expect(rentals(origin)[0].id).toBe('verified');
  await cleanup(origin, idle);
  expect(mock.cloud).toHaveBeenLastCalledWith({ action: 'destroy', name: 'guest', label: 'Tokyo', vault: origin, confirm: 'verified' });
});

it('respects a manual disconnect on Wi-Fi until a different untrusted network appears', async () => {
  vi.useFakeTimers();
  try {
    write(origin, '.profiles', JSON.stringify({ wifi: 'on', trustedWifi: 'Home' }));
    const shell = controls(hub);
    mock.devices.mockResolvedValue({ ok: true, value: peers() });
    mock.changeExit.mockResolvedValueOnce({ value: 'Cafe' }).mockResolvedValueOnce({ value: 'Home' })
      .mockResolvedValueOnce({ value: 'Station' }).mockResolvedValue(connected);
    await shell.tick(connected);
    await shell.tick(idle);
    vi.advanceTimersByTime(16000);
    await shell.tick(idle);
    expect(mock.requestExit).not.toHaveBeenCalled();
    vi.advanceTimersByTime(16000);
    await shell.tick(idle);
    expect(mock.requestExit).toHaveBeenCalledTimes(1);
    shell.stop();
  } finally { vi.useRealTimers(); }
});
