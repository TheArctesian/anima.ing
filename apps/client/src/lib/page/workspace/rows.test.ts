import { expect, it } from 'vitest';
import { reconcileRows } from './rows';

it('keeps unchanged rows through moves, additions, edits and removals', () => {
  const original = [{ id: 'a', count: 1 }, { id: 'b', count: 2 }, { id: 'c', count: 3 }];
  const key = (row: { id: string }) => row.id;
  expect(reconcileRows(original, structuredClone(original), key)).toBe(original);
  const update = [{ id: 'b', count: 2 }, { id: 'a', count: 4 }, { id: 'd', count: 1 }];
  const result = reconcileRows(original, update, key);
  expect(result).toEqual(update);
  expect(result[0]).toBe(original[1]);
  expect(result[1]).toBe(update[1]);
});
