// The tree of threads that agents start: the parent of a row, the hold of its tree and the answer at its limit.
import { expect, it } from 'vitest';
import { madeShell, rowFrame, THREAD } from './frames.fixture';
import { LiveThreads } from '../live.svelte';
import type { LiveThread } from '../timeline';
import { runRowFrom, type Outcome } from '../run';
import { liveRow } from '../rows';

const AWAY = { front: false, chosen: null };

it('TH82 reads the parent that an agent started a thread under, and the hold of its tree, and refuses a parent that is not a runner thread', () => {
  const parent = '0190a000-0000-7000-8000-000000000002';
  const child = runRowFrom(rowFrame('idle', { parent }));
  expect(child?.parent).toBe(parent);
  expect(child?.lineage).toBeNull();
  for (const odd of [THREAD, 'foreign', 7, null]) expect(runRowFrom(rowFrame('idle', { parent: odd }))?.parent).toBeUndefined();
  const held = runRowFrom(rowFrame('idle', { tree_held: 'the letters of this tree went over 60 in 10 minutes' }));
  expect(held?.treeHeld).toContain('60');
  expect(liveRow({ row: held ?? expect.fail('a row'), asks: [], last: null } as unknown as LiveThread).tail).toBe('asks');
  expect(liveRow({ row: child ?? expect.fail('a row'), asks: [], last: null } as unknown as LiveThread).tail).toBe('turn_ended');
});

it('TH83 shows a tree that waits at its limit, and only the answer of the person goes to the runner', async () => {
  const words = 'an agent asked for more than 5 children of one thread.';
  const atLimit = runRowFrom(rowFrame('idle', { tree_held: words, tree_limit: 'children' })) ?? expect.fail('a row');
  expect(atLimit.treeLimit).toBe('children');
  for (const odd of ['more', 7, null]) expect(runRowFrom(rowFrame('idle', { tree_held: words, tree_limit: odd }))?.treeLimit).toBeUndefined();
  expect(runRowFrom(rowFrame('idle', { tree_limit: 'depth' }))?.treeLimit, 'a limit with no hold').toBeUndefined();
  const shell = madeShell((action): Outcome => (action.call === 'list' ? { outcome: 'threads', threads: [atLimit] } : { outcome: 'limits', limits: { depth: 5, children: 10, running: 15 } }));
  const live = new LiveThreads(shell, () => AWAY, () => new Date(0));
  await live.begin();
  expect(live.treeAtLimit).toEqual({ thread: THREAD, words });
  expect((await live.answerTreeLimit(THREAD, true)).ok).toBe(true);
  expect(shell.calls.at(-1)).toEqual({ call: 'answer_limit', thread: THREAD, raise: true });
});
