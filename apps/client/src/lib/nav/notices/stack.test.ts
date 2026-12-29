import { expect, it } from 'vitest';
import { travel, visibleCount } from './stack';

it('counts whole cards from the bottom, including space between them', () => {
  expect(visibleCount([], 8, 250)).toBe(0);
  expect(visibleCount([100, 80, 120], 8, 188)).toBe(2);
  expect(visibleCount([100, 80, 120], 8, 187)).toBe(1);
});

it('leaves a long notice accessible and caps a large stack at three', () => {
  expect(visibleCount([350, 90], 8, 150)).toBe(1);
  expect(visibleCount([80, 90, 100, 110], 8, 800)).toBe(3);
});

it('moves rows together when a bottom warning enters or leaves, without moving them for offers above', () => {
  const single = new Map([['installed', 0]]);
  const pair = new Map([['network', 0], ['installed', -108]]);
  const offers = new Map([...pair, ['offer', -220] as const]);
  expect(travel(new Map(), single, 8)).toBe(8);
  expect(travel(single, pair, 8)).toBe(108);
  expect(travel(pair, single, 8)).toBe(-108);
  expect(travel(pair, offers, 8)).toBe(0);
  expect(travel(offers, pair, 8)).toBe(0);
  expect(travel(single, new Map(), 8)).toBe(0);
});
