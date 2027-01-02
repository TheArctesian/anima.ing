import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { Action, Outcome } from '$lib/agent-threads/live/run';
import type { SignInStep } from '$lib/agent-threads/live/wire/sign-in';
import type { CallResult } from '$lib/agent-threads/live/live.svelte';
import { LocalSignIn } from './local-sign-in.svelte';

const PAGE = 'https://github.com/login/device';
const WAITING: SignInStep = { phase: 'waiting', page: PAGE, code: 'WDJB-MJHT' };

beforeEach(() => { vi.useFakeTimers(); });
afterEach(() => { vi.useRealTimers(); });

/** A runner whose sign-in stands at the next step at each call, and stays at the last one. */
function runner(steps: SignInStep[]) {
  const calls: Action[] = [];
  const call = vi.fn((action: Action) => {
    calls.push(action);
    const step = action.call === 'cancel_sign_in' ? { phase: 'cancelled' as const } : steps.length > 1 ? steps.shift() : steps[0];
    const outcome: Outcome = { outcome: 'sign_in', signIn: step === undefined ? null : { program: 'opencode', with: 'github_copilot', ...step } };
    return Promise.resolve({ ok: true as const, outcome });
  });
  return { calls, call };
}

const visit = (opened = true) => ({ wait: vi.fn(), arrive: vi.fn(() => Promise.resolve({ copied: true, opened })), leave: vi.fn() });

it('th263: opens the page one time by itself and says when the program is signed in', async () => {
  const { call } = runner([{ phase: 'starting' }, WAITING, WAITING, { phase: 'checking' }, { phase: 'signed_in' }]);
  const done = vi.fn();
  const tab = visit();
  const signIn = new LocalSignIn(call, done);
  await signIn.start('opencode', 'github_copilot', tab);
  expect(signIn.open).toBe(true);
  await vi.advanceTimersByTimeAsync(5_000);
  expect(tab.arrive).toHaveBeenCalledExactlyOnceWith({ url: PAGE, code: 'WDJB-MJHT' });
  expect(signIn.now?.phase).toBe('signed_in');
  expect(done).toHaveBeenCalledExactlyOnceWith('opencode');
  expect(signIn.open).toBe(false);
  const asked = call.mock.calls.length;
  await vi.advanceTimersByTimeAsync(5_000);
  expect(call).toHaveBeenCalledTimes(asked);
});

it('th263: a page that did not open waits for the button, and a cancel ends the sign-in of the runner', async () => {
  const { call, calls } = runner([WAITING]);
  const signIn = new LocalSignIn(call);
  await signIn.start('opencode', 'github_copilot', visit(false));
  await vi.advanceTimersByTimeAsync(1);
  expect(signIn.arrival).toEqual({ copied: true, opened: false });
  await signIn.cancel();
  expect(signIn.now).toEqual({ program: 'opencode', with: 'github_copilot', phase: 'cancelled' });
  expect(calls.at(-1)).toEqual({ call: 'cancel_sign_in' });
});

it('th263: a refusal of the runner has its words and leaves no tab', async () => {
  const tab = visit();
  const signIn = new LocalSignIn(() => Promise.resolve({ ok: false, words: 'No.' }));
  await signIn.start('copilot', 'github_copilot', tab);
  expect(signIn.problem).toBe('No.');
  expect(tab.leave).toHaveBeenCalledOnce();
  expect(signIn.open).toBe(false);
});

it('th263: a view that opens shows the sign-in that runs', async () => {
  const { call } = runner([WAITING]);
  const signIn = new LocalSignIn(call);
  await signIn.resume('copilot');
  expect(signIn.now).toBeNull();
  await signIn.resume('opencode');
  expect(signIn.now?.phase).toBe('waiting');
  signIn.leave();
});

it('th263: a key goes to the runner one time and stays nowhere in the sign-in', async () => {
  const { call, calls } = runner([{ phase: 'starting' }, { phase: 'signed_in' }]);
  const signIn = new LocalSignIn(call);
  await signIn.save('anthropic_key', 'made-key-0001');
  await vi.advanceTimersByTimeAsync(5_000);
  expect(calls.filter((each) => JSON.stringify(each).includes('made-key'))).toEqual([{ call: 'sign_in', program: 'opencode', with: 'anthropic_key', key: 'made-key-0001' }]);
  expect(JSON.stringify(signIn.now)).not.toContain('made-key');
});

it('th263: a cancel goes to the runner after the start that it cancels', async () => {
  const calls: string[] = [];
  let answer: (result: CallResult) => void = () => undefined;
  const row = (phase: 'starting' | 'cancelled'): CallResult => ({ ok: true, outcome: { outcome: 'sign_in', signIn: { program: 'opencode', with: 'gemini_key', phase } } });
  const signIn = new LocalSignIn((action) => {
    calls.push(action.call);
    return action.call === 'sign_in' ? new Promise((done) => { answer = done; }) : Promise.resolve(row('cancelled'));
  });
  const saved = signIn.save('gemini_key', 'made-key-0002');
  const cancelled = signIn.cancel();
  expect(calls).toEqual(['sign_in']);
  answer(row('starting'));
  await Promise.all([saved, cancelled]);
  expect(calls).toEqual(['sign_in', 'cancel_sign_in']);
  expect(signIn.now?.phase).toBe('cancelled');
});
