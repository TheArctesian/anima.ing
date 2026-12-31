// @vitest-environment jsdom
import { flushSync } from 'svelte';
import { expect, it, vi } from 'vitest';
import { useScreen } from '$lib/code/screen.fixture';
import type { Sink } from '$lib/hub/hub';
import OwnSignInFlow from './OwnSignInFlow.svelte';

const mocks = vi.hoisted(() => ({ hub: undefined as unknown }));
vi.mock('$lib/hub/context', () => ({ useHub: () => mocks.hub }));
vi.mock('motion', async (original) => (await import('$lib/code/screen.fixture')).fakeMotion(original));

const showScreen = useScreen();
const CLAUDE = 'https://claude.com/cai/oauth/authorize?code=true&redirect_uri=https%3A%2F%2Fplatform.claude.com%2Foauth%2Fcode%2Fcallback';

function open(program: 'codex' | 'claude_code', replaces = false, tabs = true) {
  let sink: Sink<unknown> | undefined;
  const stop = vi.fn();
  const request = vi.fn<(...sent: unknown[]) => Promise<unknown>>(() => Promise.resolve({ ok: true, value: { replyHubAgentSignIn: true } }));
  const subscribe = vi.fn((...sent: unknown[]) => { sink = sent[2] as Sink<unknown>; return stop; });
  mocks.hub = { request, subscribe };
  const onSignedIn = vi.fn(() => Promise.resolve());
  const opened: string[] = [];
  const close = vi.fn();
  const opener = vi.fn(() => ({ open: (url: string) => { opened.push(url); return Promise.resolve(tabs); }, close }));
  showScreen(OwnSignInFlow, { program, name: program === 'codex' ? 'Codex' : 'Claude Code', replaces, opener, onSignedIn });
  press(replaces ? 'Sign in again' : `Sign in with ${program === 'codex' ? 'OpenAI' : 'Anthropic'}`);
  const say = (state: string, more: object = {}) => {
    sink?.next({ hubAgentSignIn: { session: 's-1', state, url: null, code: null, expiresAt: '2026-12-27T10:10:00Z', ...more } });
    flushSync();
  };
  return { say, stop, opened, opener, close, request, subscribe, onSignedIn, refuse: (code: string, message: string) => { sink?.error({ code, message } as never); flushSync(); } };
}

function press(name: string): void {
  const button = [...document.querySelectorAll('button')].find((each) => each.textContent.trim() === name);
  (button ?? expect.fail(`no button ${name}`)).click();
  flushSync();
}

/** jsdom has no clipboard: `takes` is what the browser answers. */
function clipboard(takes: boolean): string[] {
  const copied: string[] = [];
  vi.stubGlobal('navigator', { ...navigator, clipboard: { writeText: (value: string) => (takes ? Promise.resolve(void copied.push(value)) : Promise.reject(new Error('refused'))) } });
  return copied;
}

async function settled(): Promise<void> {
  await new Promise((resolve) => setTimeout(resolve, 0));
  flushSync();
}

function paste(input: HTMLInputElement, value: string): void {
  input.value = value;
  input.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertFromPaste' }));
  flushSync();
}

const text = () => document.body.textContent;
const link = () => document.querySelector('a');

it('IT-3: Codex shows the page of OpenAI and the code, then says that the hub is signed in', async () => {
  const { say, subscribe, onSignedIn } = open('codex');
  expect(subscribe.mock.calls[0]?.[1]).toEqual({ program: 'codex' });
  expect(subscribe.mock.calls[0]?.[3]).toEqual({ retry: false });
  say('INSTALLING');
  expect(text()).toContain('installs Codex first');
  say('CHALLENGE', { url: 'https://auth.openai.com/codex/device', code: 'AB12-CD34E' });
  await settled();
  expect(link()?.href).toBe('https://auth.openai.com/codex/device');
  expect(link()?.rel).toBe('noopener noreferrer');
  expect(text()).toContain('AB12-CD34E');
  say('SUCCEEDED');
  expect(text()).not.toContain('AB12-CD34E');
  expect(text()).toContain('The hub is signed in to Codex.');
  expect(onSignedIn).toHaveBeenCalledOnce();
});

it('IT-3: Claude Code takes the code of the page once, and the page forgets it', async () => {
  const { say, request } = open('claude_code');
  say('CHALLENGE', { url: CLAUDE });
  const input = document.querySelector('input') ?? expect.fail('no field');
  expect(input.type).toBe('password');
  input.value = ' abc#state ';
  input.dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
  press('Finish sign-in');
  await vi.waitFor(() => expect(request).toHaveBeenCalledOnce());
  expect(request.mock.calls[0]?.[1]).toEqual({ session: 's-1', code: 'abc#state' });
  flushSync();
  expect(document.querySelector('input')).toBeNull();
  expect(text()).toContain('Checking with Anthropic');
});

it.each([
  ['codex', 'https://auth.openai.com.evil.example/codex/device'],
  ['codex', CLAUDE],
  ['claude_code', 'https://claude.com.evil.example/cai/oauth/authorize'],
] as const)('IT-3: %s shows no link to an address that is not the page of its vendor: %s', (program, url) => {
  const { say, stop } = open(program);
  say('CHALLENGE', { url, code: 'AB12-CD34E' });
  expect(link()).toBeNull();
  expect(text()).toContain('not the page of the vendor');
  expect(stop).toHaveBeenCalledOnce();
});

it('IT-3: Cancel ends it at the hub, and a late step changes nothing', () => {
  const { say, stop, onSignedIn } = open('codex');
  say('CHALLENGE', { url: 'https://auth.openai.com/codex/device', code: 'AB12-CD34E' });
  press('Cancel sign-in');
  expect(stop).toHaveBeenCalledOnce();
  say('SUCCEEDED');
  expect(text()).toContain('Sign-in cancelled.');
  expect(onSignedIn).not.toHaveBeenCalled();
});

it('IT-3: a refusal shows the words of the hub, and a failure says that the old sign-in stays', () => {
  const { refuse } = open('codex', true);
  refuse('UNAVAILABLE', 'Update the runner of this hub, then sign in again.');
  expect(text()).toContain('The hub keeps the sign-in that it had.');
  expect(text()).toContain('Update the runner of this hub');
  press('Sign in again');
  expect(text()).toContain('Starting the sign-in');
});

it('IT-3: a new challenge cannot reuse a response typed before a failed sign-in', () => {
  const { say, request } = open('claude_code', true);
  say('CHALLENGE', { url: CLAUDE });
  const input = document.querySelector('input') ?? expect.fail('no field');
  input.value = 'synthetic-old';
  input.dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
  say('FAILED');
  expect(text()).toContain('The hub keeps the sign-in that it had.');
  press('Sign in again');
  say('CHALLENGE', { session: 's-2', url: CLAUDE });
  expect(document.querySelector('input')?.value).toBe('');
  document.querySelector('form')?.requestSubmit();
  expect(request).not.toHaveBeenCalled();
});

it('IT-9: one click copies the code of Codex and then opens the page of OpenAI', async () => {
  const copied = clipboard(true);
  const { say, opened, opener } = open('codex');
  expect(opener, 'an empty tab would take the focus, and the browser would refuse the copy').not.toHaveBeenCalled();
  say('CHALLENGE', { url: 'https://auth.openai.com/codex/device', code: 'AB12-CD34E' });
  await settled();
  expect(copied).toEqual(['AB12-CD34E']);
  expect(opened).toEqual(['https://auth.openai.com/codex/device']);
  expect(text()).toContain('Copied');
  expect(link()?.textContent).toBe('Open the page again');
});

it('IT-9: when the browser refuses the copy, the page stays closed and its button carries the code', async () => {
  clipboard(false);
  const { say, opened } = open('codex');
  say('CHALLENGE', { url: 'https://auth.openai.com/codex/device', code: 'AB12-CD34E' });
  await settled();
  expect(opened).toEqual([]);
  expect(link()?.textContent).toBe('Open the OpenAI page');
  const copied = clipboard(true);
  link()?.addEventListener('click', (event) => { event.preventDefault(); });
  link()?.click();
  await settled();
  expect(copied).toEqual(['AB12-CD34E']);
});

it('IT-9: one click opens the page of Anthropic, and a paste of the whole code finishes', async () => {
  const { say, opened, request } = open('claude_code');
  say('CHALLENGE', { url: CLAUDE });
  await settled();
  expect(opened).toEqual([CLAUDE]);
  const input = document.querySelector('input') ?? expect.fail('no field');
  expect(document.activeElement).toBe(input);
  paste(input, 'an address from somewhere');
  expect(request, 'a different paste waits for the person').not.toHaveBeenCalled();
  paste(input, `${'a'.repeat(40)}#${'b'.repeat(40)}`);
  await vi.waitFor(() => expect(request).toHaveBeenCalledOnce());
  expect(text()).toContain('Checking with Anthropic');
});

it('IT-9: no empty tab waits while the hub installs the program, and a browser that opens none leaves the button', async () => {
  const { say, close } = open('claude_code', false, false);
  say('INSTALLING');
  expect(close).toHaveBeenCalled();
  say('CHALLENGE', { url: CLAUDE });
  await settled();
  expect(link()?.textContent).toBe('Open the Anthropic page');
});

it('IT-9: an address that is not the page of the vendor opens nothing', async () => {
  const { say, opened, close } = open('claude_code');
  say('CHALLENGE', { url: 'https://claude.com.evil.example/cai/oauth/authorize' });
  await settled();
  expect(opened).toEqual([]);
  expect(close).toHaveBeenCalled();
});
