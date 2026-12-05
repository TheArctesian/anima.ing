import { expect, it } from 'vitest';
import { between, imagePoint, validRegion } from './region';

it('projects a scaled drag into the exact original pixels and clamps at the image boundaries', () => {
  const image = { width: 640, height: 360 };
  const bounds = { left: 80, top: 60, width: 320, height: 180 };
  const from = imagePoint({ x: 280, y: 180 }, bounds, image);
  const to = imagePoint({ x: 60, y: 260 }, bounds, image);
  const selected = between(from, to);
  expect(selected).toEqual({ x: 0, y: 240, width: 400, height: 120 });
  expect(validRegion(selected, image)).toBe(true);
});

it('refuses empty, fractional and out-of-bounds input rather than changing chosen coordinates', () => {
  const image = { width: 100, height: 100 };
  expect(validRegion({ x: 0, y: 0, width: 0, height: 20 }, image)).toBe(false);
  expect(validRegion({ x: 0.5, y: 0, width: 20, height: 20 }, image)).toBe(false);
  expect(validRegion({ x: 95, y: 80, width: 6, height: 20 }, image)).toBe(false);
  expect(validRegion({ x: 95, y: 80, width: 5, height: 20 }, image)).toBe(true);
});
