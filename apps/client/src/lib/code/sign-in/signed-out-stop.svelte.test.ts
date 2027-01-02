// @vitest-environment jsdom
import { flushSync } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { useScreen } from '$lib/code/screen.fixture';
import { COPILOT_PAGE, MadeRunner } from './runner.fixture';
import SignedOutStop from './SignedOutStop.svelte';

vi.mock('motion', async (original) => (await import('$lib/code/screen.fixture')).fakeMotion(original));

const showScreen = useScreen();
beforeEach(() => { vi.useFakeTimers(); });
afterEach(() => { vi.useRealTimers(); });

const text = () => document.body.textContent.replaceAll(/\s+/g, ' ');
const button = (words: string) => [...document.querySelectorAll('button')].find((each) => each.textContent.includes(words));
async function press(words: string): Promise<void> {
  (button(words) ?? expect.fail(`no button ${words} in ${text()}`)).click();
  await later(0);
}
async function later(ms: number): Promise<void> {
  await vi.advanceTimersByTimeAsync(ms);
  flushSync();
}

function show(program: 'copilot' | 'opencode') {
  const runner = new MadeRunner();
  const opened = vi.fn(() => Promise.resolve(true));
  const onopen = vi.fn();
  const sendAgain = vi.fn(() => Promise.resolve({ ok: true as const, thread: 'new' }));
  showScreen(SignedOutStop, { live: { call: runner.call, sendAgain }, thread: 'old', program, onopen, opener: () => ({ open: opened, close: vi.fn() }) });
  return { runner, opened, onopen, sendAgain };
}

it('th263: one press opens the page of GitHub, and one more sends the stopped prompt again', async () => {
  const { runner, opened, onopen, sendAgain } = show('copilot');
  expect(text()).toContain('GitHub Copilot is not signed in on this computer.');
  await press('Sign in with GitHub');
  runner.step = { phase: 'waiting', page: COPILOT_PAGE, code: null };
  await later(1_000);
  expect(opened).toHaveBeenCalledExactlyOnceWith(COPILOT_PAGE);
  expect(text()).toContain('Check that the page is from GitHub and names GitHub Copilot.');
  expect(document.body.innerHTML, 'the page stands in no attribute').not.toContain('code_challenge');
  runner.step = { phase: 'signed_in' };
  await later(1_000);
  expect(text()).toContain('Signed in to GitHub Copilot.');
  await press('Send the prompt again');
  expect(sendAgain).toHaveBeenCalledExactlyOnceWith('old');
  expect(onopen).toHaveBeenCalledExactlyOnceWith('new');
});

it('th263: a cancel and a refusal each have their words, and the button is there again', async () => {
  const { runner } = show('copilot');
  await press('Sign in with GitHub');
  await press('Cancel sign-in');
  expect(text()).toContain('Sign-in cancelled.');
  runner.step = { phase: 'refused' };
  await press('Sign in with GitHub');
  expect(text()).toContain('GitHub did not approve the sign-in.');
  expect(button('Sign in with GitHub')).toBeDefined();
  expect(runner.of('cancel_sign_in')).toHaveLength(1);
});

it('th263: OpenCode names what each sign-in covers, and a key leaves the field at the save', async () => {
  const { runner } = show('opencode');
  expect([...document.querySelectorAll('.choice .words > span')].map((each) => each.textContent)).toEqual(['OpenCode account', 'GitHub Copilot', 'A key of another provider']);
  await press('A key of another provider');
  const field = document.querySelector<HTMLInputElement>('input[type="password"]') ?? expect.fail('no field');
  const type = (value: string) => { field.value = value; field.dispatchEvent(new Event('input', { bubbles: true })); flushSync(); };
  type('two words');
  await press('Save in OpenCode');
  expect(text()).toContain('That is not an API key.');
  expect(runner.of('sign_in')).toEqual([]);
  type(' made-key-0001 ');
  runner.step = { phase: 'signed_in' };
  await press('Save in OpenCode');
  expect(runner.of('sign_in')).toEqual([{ call: 'sign_in', program: 'opencode', with: 'anthropic_key', key: 'made-key-0001' }]);
  expect(field.value).toBe('');
  expect(document.body.innerHTML).not.toContain('made-key');
  expect(text()).toContain('OpenCode keeps the key. Anima has no copy.');
});
