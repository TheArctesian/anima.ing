import { expect, it } from 'vitest';
import { addedAskers, MOST_ASKERS, removedAsker } from './askers';

it('THR-268: accounts are numeric IDs, each one time, added in order', () => {
  expect(addedAskers(['1001'], '2002, 1001\n3003')).toEqual({ ok: true, accounts: ['1001', '2002', '3003'] });
});

it('THR-268: a login is refused with words that ask for the number', () => {
  const read = addedAskers([], '@octocat');
  expect(read.ok ? '' : read.words).toContain('numeric ID');
  expect(addedAskers([], '0123').ok).toBe(false);
  expect(addedAskers([], '12;rm').ok).toBe(false);
});

it('THR-268: a bot has at most 100 accounts on the list', () => {
  const full = Array.from({ length: MOST_ASKERS }, (_, at) => String(at + 1));
  expect(addedAskers(full, '5000').ok).toBe(false);
  expect(addedAskers(full, '1').ok).toBe(true);
});

it('removes one account', () => {
  expect(removedAsker(['1', '2', '3'], '2')).toEqual(['1', '3']);
});
