// @vitest-environment jsdom
import { flushSync } from 'svelte';
import { expect, it, vi } from 'vitest';
import { useScreen } from '$lib/code/screen.fixture';
import { ReadingAccounts } from './reading.svelte';
import ReadingDetail from './ReadingDetail.svelte';
import type { ReadingAccount } from './providers';

vi.mock('motion', async (original) => (await import('$lib/code/screen.fixture')).fakeMotion(original));

const showScreen = useScreen();
const account = (over: Partial<ReadingAccount> = {}): ReadingAccount => ({ id: 'r1', provider: 'Goodreads', label: 'Shelf', state: 'ready', checked: null, nextRun: '', ...over });
const settled = async () => {
  await new Promise((resolve) => setTimeout(resolve, 0));
  flushSync();
};

/** A hub that holds `held` and records each change. */
async function open(service: string, held: ReadingAccount[], reply: { id: string; code: string | null } = { id: 'r1', code: null }) {
  const changes: unknown[] = [];
  const request = (_: unknown, variables: { input?: unknown }) => {
    if (variables.input === undefined) return Promise.resolve({ ok: true, value: { libraryConnections: [...held] } });
    changes.push(variables.input);
    return Promise.resolve({ ok: true, value: { manageLibraryConnection: reply } });
  };
  const reading = new ReadingAccounts({ request } as unknown as ConstructorParameters<typeof ReadingAccounts>[0]);
  await reading.load();
  showScreen(ReadingDetail, { reading, service });
  await settled();
  return { changes, held };
}

const button = (name: string) => [...document.querySelectorAll('button')].find((each) => (each.ariaLabel ?? each.textContent).trim() === name) ?? expect.fail(`no ${name}`);

function fill(label: string, value: string): HTMLInputElement {
  const field = [...document.querySelectorAll('label')].find((each) => each.textContent.trim() === label) ?? expect.fail(`no ${label}`);
  const input = document.getElementById(field.htmlFor) as HTMLInputElement;
  input.value = value;
  input.dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
  return input;
}

it('ITG-014: a feed address goes to the hub and leaves the page', async () => {
  const { changes } = await open('Goodreads', []);
  const address = fill('Goodreads RSS feed URL', ' https://feeds.example.com/a ');
  expect(address.type).toBe('password');
  fill('Account name', 'Shelf');
  button('Connect feed').click();
  await settled();
  expect(changes).toEqual([{ action: 'connect', provider: 'Goodreads', label: 'Shelf', value: 'https://feeds.example.com/a' }]);
  expect(address.value).toBe('');
});

it('ITG-014: Hardcover shows the code to enter while it waits for the approval', async () => {
  const held: ReadingAccount[] = [];
  await open('Hardcover', held, { id: 'r2', code: 'SAMPLE-CODE' });
  held.push(account({ id: 'r2', provider: 'Hardcover', label: 'Books', state: 'waiting' }));
  fill('Public OAuth client ID', 'client');
  fill('Account name', 'Books');
  button('Sign in with Hardcover').click();
  await settled();
  expect(document.querySelector('li')?.textContent).toContain('SAMPLE-CODE');
});

it('ITG-014: Audible needs no key, and its account gives the command of the companion', async () => {
  const held: ReadingAccount[] = [];
  const { changes } = await open('Audible', held);
  held.push(account({ provider: 'Audible', state: 'local-waiting' }));
  fill('Account name', 'Listening');
  button('Set up local sync').click();
  await settled();
  expect(changes).toEqual([{ action: 'browser', provider: 'Audible', label: 'Listening' }]);
  expect(document.body.textContent).toContain('companion.ts r1');
  expect(document.body.textContent).toContain('--forget');
});

it('ITG-014: Refresh and Disconnect act on the account, and Disconnect asks first', async () => {
  const { changes } = await open('Goodreads', [account(), account({ id: 'r9', provider: 'Letterboxd', label: 'Diary' })]);
  expect(document.body.textContent).not.toContain('Diary');
  button('Refresh Shelf').click();
  await settled();
  button('Disconnect Shelf').click();
  flushSync();
  expect(changes).toEqual([{ action: 'refresh', id: 'r1' }]);
  button('Disconnect').click();
  await settled();
  expect(changes.at(-1)).toEqual({ action: 'disconnect', id: 'r1' });
});
