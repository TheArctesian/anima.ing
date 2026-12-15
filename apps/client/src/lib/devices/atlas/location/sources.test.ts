import { afterEach, expect, it, vi } from 'vitest';
import { sitePositions } from '../api';
import { fakeHub } from '../../hub.fixture';
import { device } from '../../screen/screen.fixture.svelte';
import { followComputer, SiteLocations } from './sources.svelte';

afterEach(() => {
  vi.unstubAllGlobals();
  vi.useRealTimers();
});

const city = { id: 'a', parentId: null, title: 'Dublin', latitude: 53.35, longitude: -6.26, siteIds: ['one'] };
const room = { id: 'b', parentId: 'a', title: 'Lab', latitude: null, longitude: null, siteIds: ['two', 'three'] };

it('inherits coordinates from the parent and keeps each place title', () => {
  const positions = sitePositions([room, city]);
  expect(positions.get('one')?.name).toBe('Dublin');
  expect(positions.get('two')).toEqual({ name: 'Lab', latitude: 53.35, longitude: -6.26 });
  expect(positions.get('three')).toEqual(positions.get('two'));
});

it('leaves orphaned, malformed and cyclic places unmapped', () => {
  expect(sitePositions([room]).size).toBe(0);
  expect(sitePositions([room, { ...city, parentId: 'b' }]).size).toBe(0);
  expect(sitePositions([room, { ...city, longitude: 190 }]).size).toBe(0);
});

it('discards stale fixes and ignores late updates after cleanup', () => {
  vi.useFakeTimers();
  const clearWatch = vi.fn();
  const watchPosition = vi.fn<(receive: PositionCallback) => number>().mockReturnValue(12);
  vi.stubGlobal('navigator', { geolocation: { watchPosition, clearWatch } });
  const report = vi.fn();
  const stop = followComputer(report);
  const fix = { coords: { latitude: 53, longitude: -6, accuracy: 10 } } as GeolocationPosition;
  watchPosition.mock.calls[0]?.[0](fix);
  expect(report).toHaveBeenCalledWith(expect.objectContaining({ latitude: 53 }), expect.stringContaining('10 m'));
  vi.advanceTimersByTime(300_000);
  expect(report).toHaveBeenLastCalledWith(null, expect.any(String));
  expect(clearWatch).toHaveBeenCalledWith(12);
  stop();
  watchPosition.mock.calls[0]?.[0](fix);
  expect(report).toHaveBeenCalledTimes(2);
});

it('does not invent a location when the platform has no provider', () => {
  vi.stubGlobal('navigator', {});
  const report = vi.fn();
  followComputer(report)();
  expect(report).toHaveBeenCalledWith(null, expect.stringContaining('unavailable'));
});

it('maps all devices at a site from the hub and changes only the assigned site', async () => {
  const { hub, requests } = fakeHub({ AtlasPlaces: { places: [city] }, AssignSite: { setSitePlace: { id: 'a' } } });
  const sites = new SiteLocations(hub);
  const devices = [device('mac'), device('tablet'), device('remote', { site: { id: 'one', name: 'Other' } })];
  await sites.refresh();
  expect(Object.keys(sites.inherited(devices))).toEqual(['remote']);
  await sites.assign('lab', 'a');
  expect(requests.at(-1)).toEqual({ operation: 'AssignSite', variables: { site: 'lab', place: 'a' } });
  expect(Object.keys(sites.inherited(devices))).toEqual(['mac', 'tablet', 'remote']);
  await sites.assign('lab', '');
  expect(Object.keys(sites.inherited(devices))).toEqual(['remote']);
});

it('does not change the site when a write fails', async () => {
  const { hub } = fakeHub({ AtlasPlaces: { places: [city] } });
  const sites = new SiteLocations(hub);
  await sites.refresh();
  await sites.assign('one', '');
  expect(sites.positions.get('one')?.name).toBe('Dublin');
  expect(sites.message).toContain('Could not');
});
