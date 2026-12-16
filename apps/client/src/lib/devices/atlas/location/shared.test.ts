// @vitest-environment jsdom
import { afterEach, expect, it, vi } from 'vitest';
import { fakeHub } from '../../hub.fixture';
import { mobileSharing, sendPosition } from '$lib/desktop/daemon/location/position';
import { PositionReporter } from './reporter.svelte';
import { SharedMap } from './shared.svelte';

vi.mock('$lib/desktop/daemon/location/position', () => ({ mobileSharing: vi.fn(async () => undefined), sendPosition: vi.fn(async () => undefined) }));

afterEach(() => {
  vi.useRealTimers();
  vi.restoreAllMocks();
  vi.clearAllMocks();
  localStorage.clear();
});

it('expires a remote fix independently of the group and preserves rules on a rejected edit', async () => {
  const entry = { deviceId: 'remote', groupName: 'Lab', latitude: 42, longitude: -71, accuracy: 6,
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

it('samples only after consent, resumes for the same hub and withdraws on disable', async () => {
  vi.useFakeTimers();
  const origin = 'https://hub.test';
  const position = { coords: { accuracy: 4, latitude: 11, longitude: 20 }, timestamp: Date.now() };
  const sample = vi.fn((accept: (value: typeof position) => void) => { accept(position); });
  Object.defineProperty(navigator, 'geolocation', { configurable: true, value: { getCurrentPosition: sample } });
  const reporter = new PositionReporter();
  const stop = reporter.start(origin);
  expect(sample).not.toHaveBeenCalled();
  reporter.enable(origin, 'a');
  await vi.advanceTimersByTimeAsync(60_000);
  expect(sendPosition).toHaveBeenCalledTimes(2);
  expect(sendPosition).toHaveBeenLastCalledWith(origin, 'a', position);
  stop();
  reporter.start('https://another.test')();
  expect(sample).toHaveBeenCalledTimes(2);
  const end = reporter.start(origin);
  expect(sample).toHaveBeenCalledTimes(3);
  reporter.disable(origin);
  await vi.advanceTimersByTimeAsync(120_000);
  expect(sendPosition).toHaveBeenLastCalledWith(origin, 'a', null);
  expect(sample).toHaveBeenCalledTimes(3);
  end();
});

it('writes a shared category independently of the pin and restores a fresh observation', async () => {
  const entry = { deviceId: 'a', groupName: 'Home', latitude: 42, longitude: -71, accuracy: 6,
    source: 'system', observedAt: new Date().toISOString() };
  const { hub, requests } = fakeHub({ ReadDeviceMap: { deviceMap: [entry] },
    EditDevicePlacement: { setDevicePlacement: true } });
  const map = new SharedMap(hub);
  await map.refresh();
  const pin = { name: 'Shared', latitude: 48, longitude: 3 };
  expect(await map.place('a', pin, 'server')).toBe(true);
  expect(map.overrides.a).toEqual(pin);
  expect(await map.place('a', null, 'server')).toBe(true);
  expect(requests.at(-1)?.variables).toEqual({ deviceId: 'a',
    input: { category: 'server', pinName: null, pinLatitude: null, pinLongitude: null } });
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
  const entry = { deviceId: 'remote', automaticLocation: true, pinName: 'Lab', pinLatitude: 12,
    pinLongitude: 24, category: 'server', latitude: 34, longitude: 56, accuracy: 100000,
    source: 'network', observedAt: new Date().toISOString() };
  const { hub, requests } = fakeHub({ ReadDeviceMap: { deviceMap: [entry] },
    EditDevicePlacement: { setDevicePlacement: true } });
  const map = new SharedMap(hub);
  await map.refresh();
  expect(map.reports(() => 'Host').remote?.approximate).toBe(true);
  expect(await map.automatic('remote', false)).toBe(true);
  expect(requests.at(-1)?.variables).toEqual({ deviceId: 'remote', input: { automaticLocation: false } });
  expect(map.reports(() => 'Host').remote).toBeUndefined();
  expect(map.overrides.remote?.name).toBe('Lab');
  expect(map.entries[0]?.category).toBe('server');
  expect(await map.automatic('remote', true)).toBe(true);
  expect(map.entries[0]?.automaticLocation).toBe(true);
});
