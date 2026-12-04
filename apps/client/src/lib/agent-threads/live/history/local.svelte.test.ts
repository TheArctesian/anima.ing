import { expect, it } from 'vitest';
import type { CallResult } from '../live.svelte';
import { outcomeFrom } from '../run';
import { applied, begun } from '../timeline';
import { askFrame, frame, stateFrame, THREAD } from '../tests/frames.fixture';
import { LocalHistory } from './local.svelte';

const NOW = new Date('2026-11-20T10:00:00Z');
const prompt = { change: 'prompt', source: 'person', text: 'The same prompt' };
const wire = (seq: number, change: Record<string, unknown>) => ({ thread: THREAD, seq, ...change });
const said = (seq: number, event: Record<string, unknown>) => wire(seq, { change: 'said', event });

function result(updates: readonly unknown[]): CallResult {
  const outcome = outcomeFrom({ outcome: 'earlier', updates });
  return outcome === null ? { ok: false, words: 'The thread runner did not answer.' } : { ok: true, outcome };
}

function current() {
  const state = stateFrame(120, 'working');
  if (state.change.change !== 'state') throw new Error('Needs a thread');
  return [state, frame(121, prompt), askFrame(130, 'current')].reduce((thread, update) => applied(thread, update, NOW), begun(state.change.row, NOW));
}

it('THR-218 pages through an undrawn short page and joins a tool call and its output across pages', async () => {
  const thread = current();
  const pages = [
    [said(114, { kind: 'usage', usage: {} })],
    [said(108, { kind: 'tool_output', id: 'call', output: 'The test passed', failed: false }), said(109, { kind: 'turn_ended', outcome: 'completed' })],
    [wire(103, prompt), said(104, { kind: 'tool_call', id: 'call', name: 'Bash', input: 'bun test' })],
    [],
  ];
  const cursors: number[] = [];
  const history = new LocalHistory(THREAD, (action) => {
    cursors.push(action.before);
    return Promise.resolve(result(pages.shift() ?? []));
  });
  await history.load(thread);
  expect(history.entries).toEqual([]);
  expect(history.canLoad(thread)).toBe(true);
  await history.load(thread);
  await history.load(thread);
  await history.load(thread);
  expect(cursors).toEqual([121, 114, 108, 103]);
  expect(history.exhausted).toBe(true);
  expect([...history.entries, ...thread.entries]).toEqual([
    expect.objectContaining({ kind: 'prompt', seq: 103, at: null, text: 'The same prompt' }),
    expect.objectContaining({ kind: 'tool', seq: 104, tool: expect.objectContaining({ output: 'The test passed' }) }),
    expect.objectContaining({ kind: 'turn_end', seq: 109, at: null }),
    expect.objectContaining({ kind: 'prompt', seq: 121, at: NOW, text: 'The same prompt' }),
  ]);
  expect(thread.asks.map((open) => open.request)).toEqual(['current']);
});

it('rejects a wrong-thread or overlapping reply and retries from the same selected boundary', async () => {
  const thread = current();
  const pages = [[{ ...wire(90, prompt), thread: 'other' }], [wire(121, prompt)], [wire(92, prompt), wire(91, prompt)], [wire(91, prompt)]];
  const cursors: number[] = [];
  const history = new LocalHistory(THREAD, (action) => {
    cursors.push(action.before);
    return Promise.resolve(result(pages.shift() ?? []));
  });
  for (let rejected = 0; rejected < 3; rejected++) {
    await history.load(thread);
    expect(history.problem).not.toBeNull();
    expect(history.entries).toEqual([]);
  }
  await history.load(thread);
  expect(cursors).toEqual([121, 121, 121, 121]);
  expect(history.problem).toBeNull();
  expect(history.entries).toHaveLength(1);
});

it('ignores an in-flight page after the thread selection closes', async () => {
  const page = Promise.withResolvers<CallResult>();
  const history = new LocalHistory(THREAD, () => page.promise);
  const loading = history.load(current());
  history.dispose();
  page.resolve(result([wire(110, prompt)]));
  await loading;
  expect(history.entries).toEqual([]);
});
