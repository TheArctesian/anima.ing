import { expect, it } from 'vitest';
import { visibleCount } from './stack';

it('counts whole cards from the bottom, including space between them', () => {
  expect(visibleCount([], 8, 250)).toBe(0);
  expect(visibleCount([100, 80, 120], 8, 188)).toBe(2);
  expect(visibleCount([100, 80, 120], 8, 187)).toBe(1);
});

it('leaves a long notice accessible and caps a large stack at three', () => {
  expect(visibleCount([350, 90], 8, 150)).toBe(1);
  expect(visibleCount([80, 90, 100, 110], 8, 800)).toBe(3);
});
