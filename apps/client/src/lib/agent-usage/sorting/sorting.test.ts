import { expect, it } from 'vitest';
import { COUNT_WORDS, nextOrder, orderWords, sortRows, type SortColumn } from './sorting';

const COST: SortColumn<'cost'> = { column: 'cost', label: 'Cost', numeric: true, first: 'descending', words: COUNT_WORDS };
const rows = [
  { name: 'a', cost: 2 },
  { name: 'b', cost: null },
  { name: 'c', cost: 5 },
  { name: 'd', cost: 2 },
];
const names = (order: Parameters<typeof sortRows>[1]) => sortRows(rows, order, (row) => row.cost).map((row) => row.name);

it('a new heading starts in its first way, and the same heading turns it', () => {
  const first = nextOrder(null, COST);
  expect(first).toEqual({ column: 'cost', way: 'descending' });
  expect(nextOrder(first, COST)).toEqual({ column: 'cost', way: 'ascending' });
});

it('a row with no value stands last in both ways, and equal rows keep the order of the page', () => {
  expect(names({ column: 'cost', way: 'descending' })).toEqual(['c', 'a', 'd', 'b']);
  expect(names({ column: 'cost', way: 'ascending' })).toEqual(['a', 'd', 'c', 'b']);
  expect(names(null)).toEqual(['a', 'b', 'c', 'd']);
});

it('the order is said in words', () => {
  expect(orderWords([COST], { column: 'cost', way: 'descending' })).toBe('by Cost, largest first');
  expect(orderWords([COST], null)).toBeNull();
});
