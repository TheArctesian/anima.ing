// @vitest-environment jsdom
import { afterEach, expect, it, vi } from 'vitest';
import { fakeHub } from '../../hub.fixture';
import { mobileSharing, sendPosition } from '$lib/desktop/daemon/location/position';
import { invoke } from '@tauri-apps/api/core';
import type { Reading } from '$lib/desktop/daemon/location/native';
import { PositionReporter } from './reporter.svelte';
import { SharedMap } from './shared.svelte';

vi.mock('$lib/desktop/daemon/location/position', () => ({ mobileSharing: vi.fn(async () => undefined), sendPosition: vi.fn(async () => undefined) }));

vi.mock('@tauri-apps/api/core', async (original) => ({
  ...await original<typeof import('@tauri-apps/api/core')>(),
  invoke: vi.fn(async () => true),
  Channel: class { onmessage?: (reading: Reading) => void; },
}));

afterEach(() => {
  vi.useRealTimers();
  vi.restoreAllMocks();
  vi.clearAllMocks();
  localStorage.clear();
});

it('expires a remote fix independently of the group and preserves rules on a rejected edit', async () => {
  const entry = { deviceId: 'remote', groupName: 'Lab', latitude: 42, longitude: -71, accuracy: 6,
    automaticLocation: true, locationStatus: 'current', expiresAt: new Date(Date.now() + 300_000).toISOString(),
    observedAt: new Date().toISOString() };
  const { hub } = fakeHub({ ReadDeviceMap: { deviceMap: [entry] } });
  const map = new SharedMap(hub);
  await map.refresh();
  expect(map.reports(() => 'Laptop').remote?.latitude).toBe(42);
  map.now += 300_000;
  expect(map.reports(() => 'Laptop').remote).toBeUndefined();
  expect(await map.save(['remote'], '')).toBe(false);
  expect(map.rules.get('remote')).toBe('Lab');
});

it('sends each grouping action to the hub including an explicit null for automatic', async () => {
  const { hub, requests } = fakeHub({ EditDeviceGroup: { setDeviceGroup: true } });
  const map = new SharedMap(hub);
  for (const name of ['Lab', '', undefined]) {
    expect(await map.save(['a', 'b'], name)).toBe(true);
    expect(requests.at(-1)?.variables).toEqual({ deviceIds: ['a', 'b'], name: name ?? null });
    expect(map.rules.get('a')).toBe(name);
  }
  expect(localStorage.length).toBe(0);
});

function latestWatch(): { ask: boolean; events: { onmessage: (reading: Reading) => void } } {
  const args = vi.mocked(invoke).mock.calls.at(-1)?.[1];
  return (args as { update: { watch: ReturnType<typeof latestWatch> } }).update.watch;
}

it('resumes only for its hub, wakes without prompting, and ignores late fixes after withdrawal', async () => {
  vi.useFakeTimers();
  const origin = 'https://hub.test';
  const reporter = new PositionReporter();
  const stop = reporter.start(origin);
  expect(invoke).not.toHaveBeenCalled();
  reporter.enable(origin, 'a');
  await vi.advanceTimersByTimeAsync(0);
  const initial = latestWatch();
  expect(initial.ask).toBe(true);
  initial.events.onmessage({ sent: 4 });
  expect(reporter.status).toContain('±4 m');
  stop();
  reporter.start('https://another.test')();
  await vi.advanceTimersByTimeAsync(0);
  expect(invoke).toHaveBeenCalledTimes(2);
  const end = reporter.start(origin);
  await vi.advanceTimersByTimeAsync(0);
  const resumed = latestWatch();
  expect(resumed.ask).toBe(false);
  window.dispatchEvent(new Event('focus'));
  expect(invoke).toHaveBeenLastCalledWith('daemon_location', expect.objectContaining({
    update: { wake: { session: expect.any(String) } },
  }));
  reporter.disable(origin);
  resumed.events.onmessage({ sent: 1 });
  await vi.advanceTimersByTimeAsync(120_000);
  expect(sendPosition).toHaveBeenLastCalledWith(origin, 'a', null);
  expect(localStorage.length).toBe(0);
  expect(reporter.device).toBeNull();
  end();
});

it('stops after revocation and requires explicit consent to recover', async () => {
  vi.useFakeTimers();
  const origin = 'https://hub.test';
  const reporter = new PositionReporter();
  reporter.enable(origin, 'a');
  await vi.advanceTimersByTimeAsync(0);
  const { events } = latestWatch();
  events.onmessage({ sent: 3 });
  events.onmessage('denied');
  expect(reporter.device).toBeNull();
  expect(reporter.status).toContain('system settings');
  await vi.advanceTimersByTimeAsync(0);
  vi.clearAllMocks();
  reporter.start(origin)();
  await vi.advanceTimersByTimeAsync(120_000);
  expect(invoke).not.toHaveBeenCalled();
  reporter.enable(origin, 'a');
  await vi.advanceTimersByTimeAsync(0);
  expect(latestWatch().ask).toBe(true);
  reporter.disable(origin);
  await vi.advanceTimersByTimeAsync(0);
});

it('writes a shared category independently of the pin and restores a fresh observation', async () => {
  const entry = { deviceId: 'a', groupName: 'Home', latitude: 42, longitude: -71, accuracy: 6,
    source: 'system', automaticLocation: true, locationStatus: 'current', expiresAt: new Date(Date.now() + 300_000).toISOString(),
    observedAt: new Date().toISOString() };
  const { hub, requests } = fakeHub({ ReadDeviceMap: { deviceMap: [entry] },
    EditDevicePlacement: { setDevicePlacement: true }, ClearDevicePins: { clearDevicePins: true } });
  const map = new SharedMap(hub);
  await map.refresh();
  const pin = { name: 'Shared', latitude: 48, longitude: 3 };
  expect(await map.place('a', pin, 'server')).toBe(true);
  expect(map.overrides.a).toEqual(pin);
  expect(await map.place('a', null, 'server')).toBe(false);
  expect(await map.clear(['a'])).toBe(true);
  expect(requests.at(-1)).toEqual({ operation: 'ClearDevicePins', variables: { deviceIds: ['a'] } });
  expect(map.byId.get('a')?.category).toBe('server');
  expect(map.overrides.a).toBeUndefined();
  expect(map.rules.get('a')).toBe('Home');
  expect(map.reports(() => 'Device').a?.latitude).toBe(42);
  expect(localStorage.length).toBe(0);
});

it.each(['Android', 'iPhone'])('binds native background consent to the enrolled device on %s', async (agent) => {
  vi.spyOn(navigator, 'userAgent', 'get').mockReturnValue(agent);
  const origin = 'https://hub.test';
  const reporter = new PositionReporter();
  const cleanup = reporter.start(origin);
  expect(mobileSharing).not.toHaveBeenCalled();
  reporter.enable(origin, 'phone');
  await Promise.resolve();
  expect(mobileSharing).toHaveBeenCalledWith(origin, 'phone', true);
  expect(sendPosition).not.toHaveBeenCalled();
  cleanup();
  expect(mobileSharing).toHaveBeenLastCalledWith(origin, 'phone', false);
  const stop = reporter.start(origin);
  expect(mobileSharing).toHaveBeenLastCalledWith(origin, 'phone', true);
  expect(mobileSharing).toHaveBeenCalledTimes(3);
  reporter.disable(origin);
  expect(mobileSharing).toHaveBeenLastCalledWith(origin, 'phone', false);
  expect(localStorage.length).toBe(0);
  stop();
  expect(mobileSharing).toHaveBeenCalledTimes(4);
});

it('switches off remote estimates without replacing the pin or category', async () => {
  const entry = { deviceId: 'remote', pinName: 'Lab', pinLatitude: 12,
    pinLongitude: 24, category: 'server', latitude: 34, longitude: 56, accuracy: 100000,
    source: 'network', automaticLocation: true, locationStatus: 'current', expiresAt: new Date(Date.now() + 300_000).toISOString(),
    observedAt: new Date().toISOString() };
  const { hub, requests } = fakeHub({ ReadDeviceMap: { deviceMap: [entry] },
    EditDevicePlacement: { setDevicePlacement: true } });
  const map = new SharedMap(hub);
  await map.refresh();
  expect(map.reports(() => 'Host').remote?.approximate).toBe(true);
  entry.automaticLocation = false;
  expect(await map.consent('remote', { automaticLocation: false })).toBe(true);
  expect(requests.find(({ operation }) => operation === 'EditDevicePlacement')?.variables).toEqual({ deviceId: 'remote', input: { automaticLocation: false } });
  expect(map.reports(() => 'Host').remote).toBeUndefined();
  expect(map.overrides.remote?.name).toBe('Lab');
  expect(map.entries[0]?.category).toBe('server');
  entry.automaticLocation = true;
  expect(await map.consent('remote', { automaticLocation: true })).toBe(true);
  expect(map.entries[0]?.automaticLocation).toBe(true);
});

it('keeps mobile consent while policy is unavailable and cancels a retry on disable', async () => {
  vi.useFakeTimers();
  vi.spyOn(navigator, 'userAgent', 'get').mockReturnValue('iPhone');
  const origin = 'https://hub.test';
  const reporter = new PositionReporter();
  localStorage.setItem('anima.share-machine-position.' + origin, 'phone');
  vi.mocked(mobileSharing).mockRejectedValueOnce('Location policy unavailable');
  reporter.start(origin);
  await vi.advanceTimersByTimeAsync(0);
  expect(localStorage.length).toBe(1);
  expect(mobileSharing).toHaveBeenCalledTimes(1);
  expect(mobileSharing).toHaveBeenLastCalledWith(origin, 'phone', true);
  await vi.advanceTimersByTimeAsync(60_000);
  expect(reporter.status).toContain('Sharing');
  expect(mobileSharing).toHaveBeenCalledTimes(2);
  reporter.disable(origin);
  vi.mocked(mobileSharing).mockRejectedValueOnce('Location policy unavailable');
  reporter.enable(origin, 'phone');
  await vi.advanceTimersByTimeAsync(0);
  reporter.disable(origin);
  vi.clearAllMocks();
  await vi.advanceTimersByTimeAsync(120_000);
  expect(mobileSharing).not.toHaveBeenCalled();
});
