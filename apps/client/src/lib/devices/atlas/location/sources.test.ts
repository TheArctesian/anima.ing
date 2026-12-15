import { expect, it } from 'vitest';
import { sitePositions } from '../api';
import { fakeHub } from '../../hub.fixture';
import { device } from '../../screen/screen.fixture.svelte';
import { SiteLocations } from './sources.svelte';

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
