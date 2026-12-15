import { expect, it } from 'vitest';
import { dragFrom, dragGain } from './drag';

it('moves further on the globe and keeps street drags at native precision', () => {
  expect(dragGain(1)).toBe(1.5);
  expect(dragGain(8)).toBeGreaterThan(dragGain(12));
  expect(dragGain(14)).toBe(1);
  expect(dragGain(19)).toBe(1);
});

it('uses the shortest arc across the date line and reverses without drift', () => {
  const start = { lng: 179, lat: 25 };
  const drag = dragFrom(start, 2);
  expect(drag({ lng: -179, lat: 29 })).toEqual({ lng: -178, lat: 31 });
  expect(drag(start)).toEqual(start);
});

it('does not compound across frames or stick at the polar limit', () => {
  const drag = dragFrom({ lng: 0, lat: 75 }, 2);
  for (let step = 1; step < 10; step++) drag({ lng: step, lat: 75 });
  expect(drag({ lng: 10, lat: 85 })).toEqual({ lng: 15, lat: 85 });
  expect(drag({ lng: 10, lat: 83 }).lat).toBe(82);
});
