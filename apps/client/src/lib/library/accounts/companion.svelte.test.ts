// @vitest-environment jsdom
import { flushSync, tick } from 'svelte';
import { expect, it, vi } from 'vitest';
import { useScreen } from '$lib/code/screen.fixture';
import Companion from './Companion.svelte';
import type { ReadingAccount } from './providers';

vi.mock('motion', async (original) => (await import('$lib/code/screen.fixture')).fakeMotion(original));
const show = useScreen();
const command = 'node --experimental-strip-types apps/client/browser/library/companion.ts sample';

function open(provider: string, state: string) {
  const account: ReadingAccount = { id: 'sample', provider, state, label: 'Books', checked: null, nextRun: '' };
  const writeText = vi.fn<(text: string) => Promise<void>>().mockResolvedValue(undefined);
  vi.stubGlobal('navigator', { clipboard: { writeText } });
  show(Companion, { account });
  const toggle = document.querySelector<HTMLButtonElement>('button[aria-controls]') ?? expect.fail('Missing setup disclosure');
  const region = document.getElementById(toggle.getAttribute('aria-controls') ?? '') ?? expect.fail('Missing setup panel');
  return { toggle, region, writeText };
}

function group(label: string) {
  const element = [...document.querySelectorAll('[role="group"]')].find(node =>
    document.getElementById(node.getAttribute('aria-labelledby') ?? '')?.textContent === label
  ) ?? expect.fail(`Missing ${label}`);
  const copy = element.querySelector('button') ?? expect.fail('Missing copy button');
  return { copy, text: element.querySelector('code')?.textContent, status: element.querySelector('[role="status"]') };
}

it('ITG-014: an active Audible account keeps setup collapsed until requested and offers its profile option', async () => {
  const { toggle, region, writeText } = open('Audible', 'local-ready');
  expect(toggle.getAttribute('aria-expanded')).toBe('false');
  expect(region.hidden).toBe(true);
  toggle.click();
  await tick();
  flushSync();
  expect(toggle.getAttribute('aria-expanded')).toBe('true');
  expect(region.hidden).toBe(false);
  expect(region.textContent).toContain('--audible PROFILE');
  expect(group('Setup command').text).toBe(command);
  expect(writeText).not.toHaveBeenCalled();
});

it('ITG-014: a retry adds login only to setup and copies the separate removal command on request', async () => {
  const { toggle, writeText } = open('Goodreads', 'local-retry');
  expect(toggle.getAttribute('aria-expanded')).toBe('true');
  expect(document.body.textContent).not.toContain('--audible');
  const setup = group('Setup command');
  const remove = group('Command that removes the local profile');
  expect(setup.text).toBe(command + ' --login');
  expect(remove.text).toBe(command + ' --forget');
  remove.copy.click();
  await vi.waitFor(() => expect(remove.status?.textContent).toBe('Copied.'));
  expect(writeText).toHaveBeenCalledExactlyOnceWith(command + ' --forget');
  expect(setup.status?.textContent).toBe('');
});

it('LOG-007: expired sign-in leaves the setup command available after a refused copy', async () => {
  const { toggle, writeText } = open('Letterboxd', 'local-expired');
  expect(toggle.textContent.trim()).toBe('Sign in again');
  expect(toggle.getAttribute('aria-expanded')).toBe('true');
  const setup = group('Setup command');
  writeText.mockRejectedValueOnce(new DOMException('Denied', 'NotAllowedError'));
  setup.copy.click();
  await vi.waitFor(() => expect(setup.status?.textContent).toBe('Could not copy. Select the text and copy it.'));
  expect(group('Setup command').text).toBe(command);
  expect(writeText).toHaveBeenCalledExactlyOnceWith(command);
  expect(group('Command that removes the local profile').status?.textContent).toBe('');
});
