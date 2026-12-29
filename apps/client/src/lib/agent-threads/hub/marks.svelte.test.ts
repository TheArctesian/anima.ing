import { expect, it } from 'vitest';
import type { HubResult } from '$lib/hub/hub';
import type { ThreadSummary } from './api';
import { ThreadMarks } from './marks.svelte';

const NOW = new Date('2026-12-23T12:00:00Z');
const LATER = '2026-12-23T12:00:05.000Z';
const NONE = { settledAt: null, unsettledAt: null, snoozedAt: null, snoozedUntil: null, wokeAt: null };
const THREAD: ThreadSummary = {
  id: 'a', deviceId: 'd', onHub: false, program: 'grok', state: 'idle', title: 'A', activityAt: '2026-12-23T11:00:00Z',
  promptedAt: '2026-12-23T10:00:00Z', repository: null, question: null, marks: NONE,
};
const FAILED: HubResult<ThreadSummary> = { ok: false, error: { code: 'FORBIDDEN', message: 'Sign in to settle threads.' } };
const settledBy = (at: string): HubResult<ThreadSummary> => ({ ok: true, value: { ...THREAD, marks: { ...NONE, settledAt: at } } });

/** The hub, which answers each change when the test says so. */
function hub() {
  const answers: ((result: HubResult<ThreadSummary>) => void)[] = [];
  const marks = new ThreadMarks(() => new Promise((done) => { answers.push(done); }), () => NOW);
  const answer = async (result: HubResult<ThreadSummary>): Promise<void> => {
    await Promise.resolve();
    answers.shift()?.(result);
  };
  return { marks, answer, settledAt: () => marks.shown(THREAD).marks?.settledAt };
}

it('shows a settle before the hub answers, and puts the thread back with the reason when it refuses', async () => {
  const { marks, answer, settledAt } = hub();
  const sent = marks.change(THREAD, { change: 'settle', on: true });
  expect(settledAt()).toBe(NOW.toISOString());
  await answer(FAILED);
  expect(await sent).toBe('Sign in to settle threads.');
  expect(settledAt()).toBeNull();
});

it('keeps the answer of the hub over a list that was read before it, until a newer list comes', async () => {
  const { marks, answer, settledAt } = hub();
  const read = marks.begun();
  const sent = marks.change(THREAD, { change: 'settle', on: true });
  await answer(settledBy(LATER));
  expect(await sent).toBeNull();
  marks.finished(read);
  expect(settledAt()).toBe(LATER);
  marks.finished(marks.begun());
  expect(settledAt()).toBeNull();
});

it('goes back to the last change the hub took when a later one fails', async () => {
  const { marks, answer, settledAt } = hub();
  const first = marks.change(THREAD, { change: 'settle', on: true });
  const second = marks.change(THREAD, { change: 'settle', on: false });
  expect(settledAt()).toBeNull();
  await answer(settledBy(LATER));
  await first;
  expect(settledAt()).toBeNull();
  await answer(FAILED);
  expect(await second).toBe('Sign in to settle threads.');
  expect(settledAt()).toBe(LATER);
});
