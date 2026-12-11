import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { HubResult } from '$lib/hub/hub';
import type { Bot, BotsApi } from './api';
import { aBot, NOW } from './bots.fixture';
import { BOTS_POLL_MS, BotsState } from './bots.svelte';

type Read = Awaited<ReturnType<BotsApi['bots']>>;

function state(reads: Read[]): { bots: BotsState; calls: () => number } {
  let calls = 0;
  const api = { bots: () => Promise.resolve(reads[Math.min(calls++, reads.length - 1)] ?? reads[0]) } as unknown as BotsApi;
  return { bots: new BotsState(api, () => NOW, 'UTC'), calls: () => calls };
}

const listed = (bots: Bot[]): Read => ({ ok: true, value: { bots, nodes: new Map() } });
const refused = (code: 'CONFLICT' | 'FORBIDDEN' | 'INTERNAL', message = 'no'): Extract<HubResult<Bot>, { ok: false }> => ({ ok: false, error: { code, message } });

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(() => {
  vi.useRealTimers();
});

it('THR-278: the list is read now and every 30 seconds until the screen stops watching', async () => {
  const { bots, calls } = state([listed([aBot()])]);
  const stop = bots.watch();
  await vi.advanceTimersByTimeAsync(0);
  expect(bots.list.map((bot) => bot.id)).toEqual(['bot-1']);
  expect(bots.loaded).toBe(true);
  await vi.advanceTimersByTimeAsync(BOTS_POLL_MS);
  expect(calls()).toBe(2);
  stop();
  await vi.advanceTimersByTimeAsync(BOTS_POLL_MS * 3);
  expect(calls()).toBe(2);
});

it('a failed read keeps the list that was read and says why', async () => {
  const { bots } = state([listed([aBot()]), { ok: false, error: { code: 'UNAVAILABLE', message: 'The hub is down' } }]);
  await bots.load();
  await bots.load();
  expect(bots.list).toHaveLength(1);
  expect(bots.problem).toBe('The hub is down');
});

it('R-768: a change puts the answer in place of the old record; a conflict reads the list again', async () => {
  const { bots, calls } = state([listed([aBot()])]);
  await bots.load();
  expect(await bots.change(() => Promise.resolve({ ok: true, value: aBot({ revision: 4, terms: null }) }))).toBeNull();
  expect(bots.list[0]?.revision).toBe(4);
  const words = await bots.change(() => Promise.resolve(refused('CONFLICT')));
  expect(words).toContain('changed on the hub');
  expect(calls()).toBe(2);
});

it('R-771: a refusal for a token that is not a person says who may do it', () => {
  const { bots } = state([listed([])]);
  expect(bots.settle(refused('FORBIDDEN'))).toContain('Only you may do it');
  expect(bots.settle(refused('INTERNAL', 'The hub failed'))).toBe('The hub failed');
});

it('a deleted bot leaves the list and closes when it was open', async () => {
  const { bots } = state([listed([aBot(), aBot({ id: 'bot-2', name: 'notes' })])]);
  await bots.load();
  bots.open('bot-1');
  expect(bots.bot?.name).toBe('triage');
  bots.removed('bot-1');
  expect(bots.chosen).toBeNull();
  expect(bots.list.map((bot) => bot.id)).toEqual(['bot-2']);
});
