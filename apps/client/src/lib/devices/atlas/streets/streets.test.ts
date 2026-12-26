// @vitest-environment jsdom
import { beforeEach, expect, it, vi } from 'vitest';
import { WorldwideStreets, worldwideStreets } from './streets.svelte';

const clearDetail = vi.hoisted(() => vi.fn());
vi.mock('../map/vector', () => ({ clearDetail }));

beforeEach(() => {
  localStorage.clear();
  clearDetail.mockClear();
});

it('the outside map source is off until the operator sets it on, and the choice is kept for that hub only', () => {
  const streets = new WorldwideStreets('https://one.example');
  expect(streets.on).toBe(false);
  streets.set(true);
  expect(new WorldwideStreets('https://one.example').on).toBe(true);
  expect(new WorldwideStreets('https://two.example').on).toBe(false);
});

it('the map and Settings read one choice', () => {
  worldwideStreets('https://shared.example').set(true);
  expect(worldwideStreets('https://shared.example').on).toBe(true);
});

it('switching off removes the kept tiles, with no map open', async () => {
  new WorldwideStreets('https://one.example').set(false);
  await vi.waitFor(() => { expect(clearDetail).toHaveBeenCalledOnce(); });
});

it('a map failure turns the source off and keeps the choice', () => {
  const streets = new WorldwideStreets('https://one.example');
  streets.set(true);
  streets.fail();
  expect(streets.on).toBe(false);
  expect(new WorldwideStreets('https://one.example').on).toBe(true);
});
