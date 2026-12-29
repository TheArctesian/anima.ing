import { expect, test } from 'vitest';
import { facing } from './facing';

const place = (longitude: number, latitude: number) => ({ name: 'Lab', longitude, latitude });

test('the world view faces the middle of the places', () => {
  const side = facing([place(-74, 40), place(-9, 38), place(13, 52)]);
  expect(side?.longitude).toBeGreaterThan(-40);
  expect(side?.longitude).toBeLessThan(-10);
});

test('places on both sides of the date line face the Pacific, not Africa', () => {
  const side = facing([place(170, 0), place(-170, 0)]);
  expect(Math.abs(side?.longitude ?? 0)).toBeCloseTo(180);
});

test('a place near a pole does not tip the globe over', () => {
  expect(facing([place(15, 78)])?.latitude).toBe(40);
});

test('no places, or places on opposite sides, have no common side', () => {
  expect(facing([])).toBeNull();
  expect(facing([place(0, 0), place(180, 0)])).toBeNull();
});
