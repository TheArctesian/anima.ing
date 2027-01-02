import { expect, it } from 'vitest';
import { groupsFor } from './location/groups';
import { settlePins } from './placements';

const pin = { name: 'Berkeley', latitude: 37.8639, longitude: -122.2655 };
const nearby = { name: 'Laptop', latitude: 37.8371, longitude: -122.2773, accuracy: 100_000, approximate: true };
const chur = { ...nearby, latitude: 46.8498, longitude: 9.5311 };

it('replaces the pin of a device that reports from elsewhere', () => {
  expect(settlePins({ a: pin }, { a: chur })).toEqual({ a: chur });
});

it('keeps a pin inside a regional report but calls it probable', () => {
  expect(settlePins({ a: pin }, { a: nearby })).toEqual({ a: { ...pin, probable: true } });
});

it('keeps the pin of a device that reports nothing and adds no unpinned device', () => {
  expect(settlePins({ a: pin }, { b: chur })).toEqual({ a: pin });
});

it('confirms a pin with a precise report at the same place and drops it a few streets away', () => {
  const precise = { ...pin, name: 'Laptop', accuracy: 10, approximate: false };
  const away = { ...precise, latitude: 37.8739 };
  expect(settlePins({ a: pin, b: pin }, { a: precise, b: away })).toEqual({ a: pin, b: away });
});

it('still groups probable pins at one place and leaves the traveller out', () => {
  const places = settlePins({ a: pin, b: pin, c: pin }, { a: nearby, b: nearby, c: chur });
  const groups = groupsFor(['a', 'b', 'c'], places, new Map());
  expect(groups.map((group) => group.ids)).toEqual([['a', 'b'], ['c']]);
  expect(groups[0]).toMatchObject({ name: 'Berkeley', probable: true });
});
