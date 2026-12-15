// @vitest-environment jsdom
import { expect, it } from 'vitest';
import { clustersFor, editRules, groupsFor } from './groups';

const a = { name: 'Office', latitude: 37.86, longitude: -122.26 };
const b = { ...a, name: 'Laptop', latitude: 37.8602 };
const c = { ...a, latitude: 37.863 };
const ids = ['a', 'b', 'c'];

it('groups by physical distance regardless of display name, inventory order or camera', () => {
  const groups = groupsFor(ids, { a, b, c }, new Map());
  expect(groups.map((group) => group.ids)).toEqual([['a', 'b'], ['c']]);
  expect(groupsFor(['c', 'b', 'a'], { a, b, c }, new Map())).toEqual(groups);
  expect(clustersFor(groups, 2)[0]?.ids).toEqual(ids);
  expect(clustersFor(groups, 15)).toHaveLength(2);
  expect(clustersFor(groups, 19)[0]?.ids).toEqual(['a', 'b']);
});

it('regroups a travelling computer and skips unknown devices', () => {
  expect(groupsFor([...ids, 'unknown'], { a, b: c, c }, new Map()).map((group) => group.ids)).toEqual([['a'], ['b', 'c']]);
});

it('keeps coincident groups independently selectable behind one pin', () => {
  const groups = groupsFor(ids, { a, b: a, c: a }, new Map([['b', '']]));
  const pins = clustersFor(groups, 19);
  expect(pins).toHaveLength(1);
  expect(pins[0]?.groups.map((group) => group.ids)).toEqual([['a', 'c'], ['b']]);
});

it('combines named devices locally but does not pull a distant traveller back', () => {
  const rules = new Map(ids.map((id) => [id, 'Campus']));
  const groups = groupsFor(ids, { a, b: { ...b, latitude: 52 }, c }, rules);
  expect(groups[0]).toMatchObject({ name: 'Campus', ids: ['a', 'c'] });
  expect(groups[1]?.ids).toEqual(['b']);
});

it('uses the short path around the date line and accounts for latitude', () => {
  const groups = groupsFor(['a', 'b'], {
    a: { ...a, latitude: 80, longitude: 179.999 },
    b: { ...b, latitude: 80, longitude: -179.999 },
  }, new Map());
  expect(groups).toHaveLength(1);
  expect(Math.abs(groups[0]?.longitude ?? 0)).toBeCloseTo(180);
});

it('restores automatic grouping without changing other rules', () => {
  const named = editRules(new Map(), ['a', 'c'], 'Campus');
  const rules = editRules(named, ['b'], '');
  const restored = editRules(rules, ['a', 'c']);
  expect([...restored]).toEqual([['b', '']]);
  expect(groupsFor(ids, { a, b, c }, editRules(restored, ['b']))[0]?.ids).toEqual(['a', 'b']);
});

it('keeps a shared network centroid distinct from a confirmed site and clusters it visually', () => {
  const groups = groupsFor(['a', 'b'], { a, b: { ...a, approximate: true } }, new Map());
  expect(groups).toHaveLength(2);
  expect(clustersFor(groups, 5)[0]).toMatchObject({ approximate: true, ids: ['a', 'b'] });
});
