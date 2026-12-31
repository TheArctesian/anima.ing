import { expect, it } from 'vitest';
import { agentRows, fits } from '../list';
import { actionsOf, freeLabel, isKeyOf, labelFault, removalWords, stateWords, summary } from './account';
import { anAccount, COPY, KEY, NODES, NOW } from './accounts.fixture';

const TOLD = { nodes: NODES, vendor: 'OpenAI', now: NOW };
const every = (): boolean => true;

it('THR-345: the state says what the last use showed, and why an account needs a new sign-in', () => {
  const words = (change: Parameters<typeof anAccount>[0]) => stateWords(anAccount(change), TOLD);
  expect(words({})).toBe('Working. Last worked 12 min ago');
  expect(words({ state: 'NOT_USED' })).toBe('Not used yet');
  expect(words({ testing: true, state: 'NOT_USED' })).toBe('Testing now');
  expect(stateWords(COPY, TOLD)).toBe('OpenAI refused it 2 h ago');
  expect(stateWords({ ...COPY, failure: 'COMPUTER_SIGNED_OUT' }, TOLD)).toContain('studio-mac');
  expect(words({ state: 'NEEDS_SIGN_IN', failure: 'VALUE_MISSING', kind: 'API_KEY' })).toBe('The hub no longer has the key');
});

it('THR-342: the row of the list names an account only when there are two', () => {
  expect(summary([anAccount({ bots: ['triage'] })], NODES)).toBe('Signed in on the hub');
  expect(summary([{ ...COPY }], NODES)).toBe('Needs a new sign-in');
  expect(summary([anAccount(), COPY], NODES)).toBe('Personal needs a new sign-in');
  expect(summary([anAccount(), KEY], NODES)).toBe('2 accounts');
});

it('ITG-009: an agent whose account needs attention stays under Connected, because the hub has it', () => {
  const codex = (accounts: Parameters<typeof agentRows>[0]['accounts']) => agentRows({ signIns: null, accounts, bots: [], nodes: NODES })[1] ?? expect.fail('no Codex');
  expect(codex([COPY])).toMatchObject({ standing: 'attention', line: 'Needs a new sign-in' });
  expect(fits(codex([COPY]), 'connected')).toBe(true);
  expect(codex([])).toMatchObject({ standing: 'off' });
  expect(codex(null)).toMatchObject({ standing: 'unknown' });
});

it.each([
  ['a working account is tested, and signs in again from the menu', anAccount(), 'test', ['sign-in', 'rename', 'remove']],
  ['a refused copy is copied again', COPY, 'copy', ['sign-in', 'default', 'rename', 'remove']],
  ['a copy whose computer signed out has nothing to copy', { ...COPY, failure: 'COMPUTER_SIGNED_OUT' as const }, 'sign-in', ['default', 'rename', 'remove']],
  ['a refused key is changed, never signed in', { ...KEY, state: 'NEEDS_SIGN_IN' as const }, 'key', ['default', 'rename', 'remove']],
])('THR-348: %s', (_, account, main, more) => {
  expect(actionsOf(account, every)).toEqual({ main, more });
});

it('IT-10: an action that the hub does not have does not show', () => {
  expect(actionsOf(anAccount(), (action) => action !== 'test')).toEqual({ main: 'sign-in', more: ['rename', 'remove'] });
  expect(actionsOf(KEY, (action) => action !== 'test' && action !== 'key')).toEqual({ main: 'default', more: ['rename', 'remove'] });
});

it('THR-341: a new account gets a free name of at most 40 characters', () => {
  expect(freeLabel([anAccount()])).toBe('Account 2');
  expect(freeLabel([anAccount({ label: 'Account 2' })])).toBe('Account 3');
  expect(freeLabel([anAccount({ label: 'studio-mac' })], 'studio-mac')).toBe('studio-mac 2');
  const long = 'm'.repeat(60);
  expect(freeLabel([anAccount({ label: 'm'.repeat(40) })], long)).toBe(`${'m'.repeat(38)} 2`);
  expect(labelFault(' Personal ', [COPY])).toBe('A different account has this name.');
  expect(labelFault('m'.repeat(41), [])).toBe('Use 40 characters or fewer.');
  expect(labelFault('  ', [])).toBe('Give it a name.');
  expect(labelFault('Work', [COPY])).toBeNull();
});

it('THR-342: a removal says that the bots do not move to a different account', () => {
  expect(removalWords(COPY, 1)).toBe('The hub deletes its sign-in. 1 bot uses it. The hub stops its run, and it is Broken until you choose a different account. The sign-in on the computer does not change.');
  expect(removalWords(anAccount({ bots: ['a', 'b'] }), 0)).toContain('Broken until you connect a new account');
  expect(removalWords(KEY, 1)).toBe('The hub deletes its key. No bot uses it.');
});

it('THR-344: a paste is saved at once only when it is a key of that vendor', () => {
  const tail = 'x'.repeat(30);
  expect(isKeyOf('claude_code', ` sk-ant-api03-${tail}\n`)).toBe(true);
  expect(isKeyOf('claude_code', `sk-ant-oat01-${tail}`), 'a token of a subscription is not a key').toBe(false);
  expect(isKeyOf('codex', `sk-proj-${tail}`)).toBe(true);
  expect(isKeyOf('codex', `sk-ant-api03-${tail}`), 'the key of the other vendor').toBe(false);
  expect(isKeyOf('cursor', `sk-${tail}`)).toBe(false);
});
