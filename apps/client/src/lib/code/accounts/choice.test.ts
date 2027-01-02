import { expect, it } from 'vitest';
import { anAccount, COPY, KEY, NODES, NOW } from '$lib/integrations/agents/accounts.fixture';
import { accountField, accountFor, faultWords, hasChoice, inOrder, rowWords, standIn } from './choice';

const WORK = anAccount({ label: 'Work' });
const told = { nodes: NODES, vendor: 'OpenAI', now: NOW };

it('THR-342: one account shows no choice, and a start uses it also when it is not the default', () => {
  const only = { ...KEY, isDefault: false };
  expect(hasChoice([WORK], null)).toBe(false);
  expect(hasChoice([only], null)).toBe(false);
  expect(accountField([only], null)).toEqual({ account: KEY.id });
});

it('THR-342: no account takes the place of a removed one by itself', () => {
  expect(accountFor([WORK], 'gone')).toBeUndefined();
  expect(hasChoice([WORK], 'gone')).toBe(true);
  expect(accountField([WORK], 'gone')).toBeNull();
  expect(accountField([COPY, KEY], null), 'two accounts and no default').toBeNull();
});

it('a start that follows the default sends null, so that a later change of the default counts', () => {
  expect(accountField([WORK, KEY], null)).toEqual({ account: null });
  expect(accountField([WORK, KEY], WORK.id)).toEqual({ account: WORK.id });
});

it('THR-345: the accounts that need the person come last, and never stand in for a removed one', () => {
  const broken = { ...WORK, state: 'NEEDS_SIGN_IN', failure: 'REFUSED', lastFailedAt: '2026-12-31T10:00:00Z' } as const;
  expect(inOrder([broken, KEY]).map((account) => account.id)).toEqual([KEY.id, WORK.id]);
  expect(standIn([broken, KEY])).toBe(KEY);
  expect(standIn([broken])).toBeUndefined();
  expect(faultWords(broken, told)).toBe('OpenAI refused Work 2 h ago.');
});

it('THR-344: a key says that the vendor bills each request', () => {
  expect(rowWords(KEY, told)).toBe('API key. OpenAI bills each request.');
  expect(rowWords(WORK, told)).toBe('Last worked 12 min ago');
});
