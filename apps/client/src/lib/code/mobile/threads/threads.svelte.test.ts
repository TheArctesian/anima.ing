import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { MobileCodeApi, ThreadEntry, ThreadSummary } from '$lib/agent-threads/hub/api';
import type { HubResult } from '$lib/hub/hub';
import { PhoneInbox } from './inbox.svelte';
import { ThreadReader } from './reader.svelte';

const summary = (id: string, title = id, activityAt = '2026-12-23T11:00:00Z'): ThreadSummary => ({
  id, deviceId: 'd', onHub: false, program: 'grok', state: 'needs_you', title, activityAt, repository: null, question: null,
});
const prompt = (sequence: number): ThreadEntry => ({ sequence: String(sequence), content: { change: 'prompt', text: `Prompt ${String(sequence)}` } });
const range = (from: number, to: number): ThreadEntry[] => Array.from({ length: to - from + 1 }, (_, index) => prompt(from + index));

/** The listeners of the page: the state is read here with no DOM. */
beforeEach(() => {
  const target = { addEventListener: () => undefined, removeEventListener: () => undefined };
  vi.stubGlobal('document', { ...target, visibilityState: 'visible' });
  vi.stubGlobal('window', target);
});
afterEach(() => { vi.unstubAllGlobals(); });

function api(history: (before: number) => HubResult<readonly ThreadEntry[]>, first: number): MobileCodeApi {
  return {
    snapshot: () => Promise.resolve({ ok: true, value: { summary: summary('a'), entries: range(first, first + 1), lastSequence: String(first + 1) } }),
    history: (_id: string, before: string) => Promise.resolve(history(Number(before))),
    follow: () => () => undefined,
  } as unknown as MobileCodeApi;
}

async function opened(source: MobileCodeApi) {
  const reader = new ThreadReader(source, 'a');
  const stop = reader.watch();
  await vi.waitFor(() => { expect(reader.summary).not.toBeNull(); });
  return { reader, stop, texts: () => reader.conversation.messages.map((message) => (message.role === 'bot_draft' ? '' : message.text)) };
}

it('puts each earlier page before the messages until the start of the thread', async () => {
  const asked: number[] = [];
  const { reader, stop, texts } = await opened(api((before) => {
    asked.push(before);
    return { ok: true, value: range(Math.max(1, before - 2), before - 1) };
  }, 4));
  expect(reader.hasEarlier).toBe(true);
  const placed = vi.fn(() => { expect(texts()[0]).toBe('Prompt 4'); });
  await reader.loadEarlier(placed);
  expect(placed).toHaveBeenCalledTimes(1);
  await reader.loadEarlier(() => undefined);
  await reader.loadEarlier(() => undefined);
  expect(asked).toEqual([4, 2]);
  expect(texts()).toEqual(['Prompt 1', 'Prompt 2', 'Prompt 3', 'Prompt 4', 'Prompt 5']);
  expect(reader.hasEarlier).toBe(false);
  expect(reader.conversation.state).toBe('needs_you');
  stop();
});

it('keeps the messages and says why when an earlier page fails', async () => {
  const { reader, stop, texts } = await opened(api(() => ({ ok: false, error: { code: 'unreachable', message: 'The hub did not answer.' } }), 4));
  await reader.loadEarlier(() => undefined);
  expect(reader.earlierProblem).toBe('The hub did not answer.');
  expect(reader.earlierUnserved).toBe(false);
  expect(texts()).toEqual(['Prompt 4', 'Prompt 5']);
  stop();
});

it('a refresh reads each loaded page again, so a thread that left or changed is right in all of them', async () => {
  let pages = [[summary('a'), summary('b')], [summary('c')]];
  const inbox = new PhoneInbox({
    inbox: (after: string | null) => {
      const at = Number(after ?? '0');
      return Promise.resolve({ ok: true, value: { nodes: pages[at] ?? [], pageInfo: { hasNextPage: at + 1 < pages.length, endCursor: String(at + 1) } } });
    },
  } as unknown as MobileCodeApi);
  await inbox.refresh();
  expect(inbox.threads.map(({ id }) => id)).toEqual(['a', 'b']);
  await inbox.older();
  expect(inbox.threads.map(({ id }) => id)).toEqual(['a', 'b', 'c']);
  pages = [[summary('c', 'Renamed'), summary('a')], []];
  await inbox.quietly();
  expect(inbox.threads.map(({ title }) => title)).toEqual(['Renamed', 'a']);
  expect(inbox.more).toBeNull();
});

it('the clock reads only the newest pages again and keeps the older threads as they are', async () => {
  const at = (id: string, hour: number, title = id): ThreadSummary => summary(id, title, `2026-12-23T${String(hour).padStart(2, '0')}:00:00Z`);
  let pages = [[at('a', 9)], [at('gone', 9), at('b', 8)], [at('c', 6)], [at('d', 5)], [at('e', 4)]];
  const asked: number[] = [];
  const settled = { ...at('d', 5), marks: { settledAt: '2026-12-23T10:00:00Z' } };
  const inbox = new PhoneInbox({
    inbox: (after: string | null) => {
      const page = Number(after ?? '0');
      asked.push(page);
      return Promise.resolve({ ok: true, value: { nodes: pages[page] ?? [], pageInfo: { hasNextPage: page + 1 < pages.length, endCursor: String(page + 1) } } });
    },
    mark: () => Promise.resolve({ ok: true, value: settled }),
  } as unknown as MobileCodeApi);
  await inbox.refresh();
  for (let more = 0; more < 3; more += 1) await inbox.older();
  expect(await inbox.change(at('d', 5), { change: 'settle', on: true })).toBeNull();
  asked.length = 0;
  pages = [[at('c', 10, 'Renamed')], [at('a', 9), at('b', 8)], [at('d', 5)], [at('e', 4)]];
  await inbox.quietly();
  expect(asked).toEqual([0, 1]);
  expect(inbox.threads.map(({ title }) => title)).toEqual(['Renamed', 'a', 'b', 'd']);
  expect(inbox.threads.at(-1)?.marks?.settledAt).toBe('2026-12-23T10:00:00.000Z');
  expect(inbox.more).toBe('4');
});
