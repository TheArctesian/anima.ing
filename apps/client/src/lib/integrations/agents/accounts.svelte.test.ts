// @vitest-environment jsdom
import { flushSync } from 'svelte';
import { expect, it, vi } from 'vitest';
import { botsApi } from '$lib/code/bots/api';
import { BotsState } from '$lib/code/bots/bots.svelte';
import { useScreen } from '$lib/code/screen.fixture';
import type { AgentAccount } from './account';
import { AgentAccounts, type AccountsApi } from './accounts.svelte';
import { accountsHub, anAccount, COPY, KEY, NODES, NOW } from './accounts.fixture';
import AccountsPart from './AccountsPart.svelte';

const mocks = vi.hoisted(() => ({ hub: { request: () => Promise.resolve({ ok: false, error: { code: 'INTERNAL', message: 'Not asked for.' } }) } }));
vi.mock('$lib/hub/context', () => ({ useHub: () => mocks.hub }));
vi.mock('motion', async (original) => (await import('$lib/code/screen.fixture')).fakeMotion(original));

const showScreen = useScreen();
const A_KEY = `sk-proj-${'x'.repeat(30)}`;

async function open(held: readonly AgentAccount[], change: Partial<AccountsApi> = {}) {
  const hub = accountsHub(held);
  let next: () => void = () => undefined;
  const accounts = new AgentAccounts({ ...hub.api, ...change }, () => new Promise((resolve) => { next = resolve; }));
  await accounts.load();
  const bots = new BotsState(botsApi(mocks.hub as never));
  bots.nodes = NODES;
  showScreen(AccountsPart, { accounts, bots, program: 'codex' as const, now: () => NOW });
  return { ...hub, accounts, tick: async () => { next(); await settled(); } };
}

async function settled(): Promise<void> {
  await new Promise((resolve) => setTimeout(resolve, 0));
  flushSync();
}

const text = () => document.body.textContent;
const row = (label: string) => [...document.querySelectorAll('li')].find((each) => each.textContent.includes(label)) ?? expect.fail(`no row ${label}`);

async function press(words: string, within: Element = document.body): Promise<void> {
  const button = [...within.querySelectorAll<HTMLElement>('button, summary')].find((each) => each.textContent.trim() === words) ?? expect.fail(`no ${words}`);
  button.click();
  await settled();
}

async function choose(action: string, label = ''): Promise<void> {
  (row(label).querySelector<HTMLElement>('[aria-haspopup="menu"]') ?? expect.fail('no menu')).click();
  await settled();
  await press(action, row(label));
}

async function type(value: string, inputType = 'insertText'): Promise<void> {
  const input = document.querySelector<HTMLInputElement>('form input') ?? expect.fail('no field');
  input.value = value;
  input.dispatchEvent(new InputEvent('input', { bubbles: true, inputType }));
  await settled();
}

it('THR-342: one account shows no name, no default and no choice', async () => {
  await open([anAccount()]);
  expect(text()).toContain('Working. Last worked 12 min ago');
  expect(text()).not.toContain('Account 1');
  expect(text()).not.toContain('Default');
});

it('THR-342: two accounts show their names, and the person makes the other one the default', async () => {
  const { asked } = await open([anAccount({ label: 'Work' }), KEY]);
  expect(row('Work').textContent).toContain('Default');
  await choose('Make default', 'Batch jobs');
  expect(asked, 'it asks first').toEqual([]);
  await press('Make default', document.querySelector('[role="dialog"], [role="alertdialog"]') ?? document.body);
  expect(asked).toEqual([['default', 'a3']]);
  await settled();
  expect(row('Batch jobs').textContent).toContain('Default');
  expect(row('Work').textContent).not.toContain('Default');
});

it('THR-347: Test says that it uses the account, runs once, and shows the result when the hub has it', async () => {
  const { asked, put, tick } = await open([anAccount({ state: 'NOT_USED', lastWorkedAt: null })]);
  expect(text()).toContain('Test uses a little of the account.');
  await press('Test');
  await press('Testing…');
  expect(asked).toEqual([['test', 'a1']]);
  await tick();
  expect(text()).toContain('Testing now');
  put('a1', { testing: false, state: 'WORKING', lastWorkedAt: NOW.toISOString() });
  await tick();
  expect(text()).toContain('Working. Last worked 0 s ago');
});

it('THR-345: a test with no answer changes nothing, and the row says so', async () => {
  const { put, tick } = await open([anAccount()]);
  await press('Test');
  put('a1', { testing: false });
  await tick();
  expect(text()).toContain('The test got no answer, so nothing changed.');
  expect(text()).toContain('Working. Last worked 12 min ago');
});

it('THR-347: a refusal of the test shows the words of the hub', async () => {
  await open([anAccount()], { test: () => Promise.resolve({ ok: false, error: { code: 'CONFLICT', message: 'A test ran less than a minute ago.' } }) });
  await press('Test');
  expect(text()).toContain('A test ran less than a minute ago.');
});

it('THR-348: a refused copy is copied again into the same account', async () => {
  const { asked } = await open([anAccount(), COPY]);
  await press('Copy again', row('Personal'));
  await press('Copy again', document.querySelector('[role="dialog"], [role="alertdialog"]') ?? document.body);
  expect(asked).toEqual([['copy', 'codex', 'd1', { account: 'a2' }]]);
  await settled();
  expect(row('Personal').textContent).toContain('Not used yet');
});

it('THR-344: a pasted key is saved at once and leaves the page; other text waits for the button', async () => {
  const { asked } = await open([]);
  await press('Use an API key');
  await type('not a key', 'insertFromPaste');
  expect(asked).toEqual([]);
  await type(A_KEY, 'insertFromPaste');
  expect(asked).toEqual([['key', 'codex', A_KEY, {}]]);
  await settled();
  expect(document.documentElement.outerHTML).not.toContain(A_KEY);
  expect(text()).toContain('API key');
});

it('THR-348: a new key keeps the account, and a refusal stays beside the field', async () => {
  const save = vi.fn<NonNullable<AccountsApi['key']>['save']>(() => Promise.resolve({ ok: false as const, error: { code: 'VALIDATION' as const, message: 'This is not a key.', fields: [] } }));
  await open([KEY], { key: { programs: ['codex'], save } });
  await choose('Change the key');
  expect(document.activeElement).toBe(document.querySelector('form input'));
  await type(A_KEY);
  expect(save).not.toHaveBeenCalled();
  await press('Save the key');
  expect(save).toHaveBeenCalledWith('codex', A_KEY, { account: 'a3' });
  expect(text()).toContain('This is not a key.');
});

it('THR-341: a rename refuses the name of a different account', async () => {
  const { asked } = await open([anAccount({ label: 'Work' }), KEY]);
  await choose('Rename', 'Batch jobs');
  await type('Work');
  await press('Save');
  expect(text()).toContain('A different account has this name.');
  await type(' Night jobs ');
  await press('Save');
  expect(asked).toEqual([['rename', 'a3', 'Night jobs']]);
  await settled();
  expect(row('Night jobs').contains(document.activeElement), 'the focus stays in the row').toBe(true);
});

it('THR-342: with no default the page says how to choose one', async () => {
  await open([KEY]);
  expect(text()).toContain('No account is the default');
  await choose('Make default');
  await press('Make default', document.querySelector('[role="dialog"], [role="alertdialog"]') ?? document.body);
  await settled();
  expect(text()).not.toContain('No account is the default');
});

it('IT-10: a part that the hub does not have does not show', async () => {
  await open([anAccount()], { test: null, key: null });
  expect(text()).not.toContain('Test');
  expect(row('').querySelector('.split .main')?.textContent).toContain('Sign in again');
  await open([], { test: null, key: null });
  expect(text()).not.toContain('Use an API key');
});
