// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { fakeHub } from '../../../hub.fixture';
import { SharedMap } from '../shared.svelte';
import Preview from './Preview.svelte';

function reading(deviceId: string) {
  return {
    deviceId, automaticLocation: true, locationStatus: 'current', shareLocation: false,
    confidence: 'high', inherited: false, latitude: 42, longitude: -71, accuracy: 8,
    pinName: 'Home', pinLatitude: 51, pinLongitude: 3, source: 'system', category: 'server',
    observedAt: new Date().toISOString(), expiresAt: new Date(Date.now() + 2000).toISOString(),
  };
}

afterEach(() => { vi.useRealTimers(); });

it('keeps the pin while a moving device updates and expires between polls', async () => {
  vi.useFakeTimers();
  const snapshot = { deviceMap: [reading('a')] };
  const { hub } = fakeHub({ ReadDeviceMap: snapshot });
  const shared = new SharedMap(hub);
  const target = document.createElement('div');
  const preview = mount(Preview, { target, props: { shared, device: 'a' } });
  expect(target.textContent).toContain('Loading');
  const stop = shared.watch();
  await vi.advanceTimersByTimeAsync(0);
  expect(target.textContent).toContain('Home');
  expect(target.textContent).toMatch(/42(?: deg|°)/);
  snapshot.deviceMap = [{ ...reading('a'), latitude: 43, inherited: true }];
  await shared.refresh();
  flushSync();
  expect(target.textContent).toMatch(/43(?: deg|°)/);
  expect(target.textContent).toContain('Inherited');
  await vi.advanceTimersByTimeAsync(2000);
  expect(target.textContent).not.toMatch(/43(?: deg|°)/);
  expect(target.textContent).toContain('Home');
  expect(target.textContent).toContain('expired');
  snapshot.deviceMap = [];
  await shared.refresh();
  flushSync();
  expect(target.textContent).toContain('No location report');
  stop();
  await unmount(preview);
});

it('blocks a mixed batch locally and preserves every pin when the hub rejects a fresh batch', async () => {
  const deviceMap = [reading('a'), { ...reading('b'), locationStatus: 'last-known' }];
  const answers = { ReadDeviceMap: { deviceMap }, ClearDevicePins: { clearDevicePins: false } };
  const { hub, requests } = fakeHub(answers);
  const shared = new SharedMap(hub);
  await shared.refresh();
  expect(shared.reports((id) => id).b).toMatchObject({ lastKnown: true, approximate: true });
  expect(await shared.clear(['a', 'b'])).toBe(false);
  expect(requests).toHaveLength(1);
  answers.ReadDeviceMap.deviceMap = [reading('a'), reading('b')];
  await shared.refresh();
  expect(await shared.clear(['a', 'b'])).toBe(false);
  expect(requests.at(-1)).toEqual({ operation: 'ClearDevicePins', variables: { deviceIds: ['a', 'b'] } });
  expect(Object.keys(shared.overrides)).toEqual(['a', 'b']);
  answers.ClearDevicePins.clearDevicePins = true;
  expect(await shared.clear(['b', 'a'])).toBe(true);
  expect(shared.overrides).toEqual({});
  expect(shared.byId.get('b')?.category).toBe('server');
});

it.each(['withdrawn', 'disabled', 'unsupported', 'waiting', 'unavailable'])(
  'never previews coordinates from a %s report', async (locationStatus) => {
    const deviceMap = [{ ...reading('a'), locationStatus }];
    const { hub } = fakeHub({ ReadDeviceMap: { deviceMap } });
    const shared = new SharedMap(hub);
    await shared.refresh();
    expect(shared.reports((id) => id)).toEqual({});
    expect(shared.overrides.a?.name).toBe('Home');
    expect(await shared.clear(['a'])).toBe(false);
  },
);

it('changes consent separately from manual coordinates and category', async () => {
  const deviceMap = [reading('a')];
  const { hub, requests } = fakeHub({ ReadDeviceMap: { deviceMap }, EditDevicePlacement: { setDevicePlacement: true } });
  const shared = new SharedMap(hub);
  await shared.refresh();
  expect(await shared.consent('a', { shareLocation: true })).toBe(true);
  expect(requests[1]).toEqual({ operation: 'EditDevicePlacement', variables: { deviceId: 'a', input: { shareLocation: true } } });
  expect(shared.overrides.a?.name).toBe('Home');
});

it('shows a verified site without inventing a measurement time or offering pin removal', async () => {
  const entry = { ...reading('a'), source: 'verified_site', locationStatus: 'assigned', observedAt: null, expiresAt: null };
  const { hub } = fakeHub({ ReadDeviceMap: { deviceMap: [entry] } });
  const shared = new SharedMap(hub);
  await shared.refresh();
  expect(shared.reports(() => 'Office').a?.latitude).toBe(42);
  expect(await shared.clear(['a'])).toBe(false);
});
