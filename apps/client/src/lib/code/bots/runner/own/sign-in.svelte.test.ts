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

function open(program: 'codex' | 'claude_code', replaces = false) {
  let sink: Sink<unknown> | undefined;
  const stop = vi.fn();
  const request = vi.fn<(...sent: unknown[]) => Promise<unknown>>(() => Promise.resolve({ ok: true, value: { replyHubAgentSignIn: true } }));
  const subscribe = vi.fn((...sent: unknown[]) => { sink = sent[2] as Sink<unknown>; return stop; });
  mocks.hub = { request, subscribe };
  const onSignedIn = vi.fn(() => Promise.resolve());
  showScreen(OwnSignInFlow, { program, name: program === 'codex' ? 'Codex' : 'Claude Code', replaces, onSignedIn });
  press(replaces ? 'Sign in again' : 'Sign in');
  const say = (state: string, more: object = {}) => {
    sink?.next({ hubAgentSignIn: { session: 's-1', state, url: null, code: null, expiresAt: '2026-12-27T10:10:00Z', ...more } });
    flushSync();
  };
  return { say, stop, request, subscribe, onSignedIn, refuse: (code: string, message: string) => { sink?.error({ code, message } as never); flushSync(); } };
}

function press(name: string): void {
  const button = [...document.querySelectorAll('button')].find((each) => each.textContent.trim() === name);
  (button ?? expect.fail(`no button ${name}`)).click();
  flushSync();
}

const text = () => document.body.textContent;
const link = () => document.querySelector('a');

it('IT-3: Codex shows the page of OpenAI and the code, then says that the hub is signed in', () => {
  const { say, subscribe, onSignedIn } = open('codex');
  expect(subscribe.mock.calls[0]?.[1]).toEqual({ program: 'codex' });
  expect(subscribe.mock.calls[0]?.[3]).toEqual({ retry: false });
  say('INSTALLING');
  expect(text()).toContain('installs Codex first');
  say('CHALLENGE', { url: 'https://auth.openai.com/codex/device', code: 'AB12-CD34E' });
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
  press('Finish sign-in');
  expect(request).not.toHaveBeenCalled();
});
