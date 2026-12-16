// @vitest-environment jsdom
import { flushSync } from 'svelte';
import { expect, it } from 'vitest';
import { ThreadsStore } from '../../store.svelte';
import { LiveThreads } from '../live.svelte';
import { madeShell, saidFrame, stateFrame, THREAD } from './frames.fixture';

const NOW = new Date('2026-11-20T10:05:00Z');

it('keeps shared live threads current after the view that created the store is destroyed', async () => {
  const shell = madeShell();
  const live = new LiveThreads(shell, () => ({ front: true, chosen: THREAD }), () => NOW);
  await live.begin();
  shell.emit(stateFrame(1, 'working'));
  let store!: ThreadsStore;
  let shown: string | undefined;
  const dispose = $effect.root(() => {
    store = new ThreadsStore({ list: () => Promise.resolve([]), read: () => Promise.reject(new Error('no file')) }, null, () => NOW, live);
    store.chosen = THREAD;
    $effect(() => { shown = store.liveThread?.row.state; });
  });
  flushSync();
  expect(shown).toBe('working');
  dispose();
  shell.emit(saidFrame(2, { kind: 'message', text: 'Finished', parent: null }));
  shell.emit(stateFrame(3, 'idle'));
  expect(store.liveThread?.row.state).toBe('idle');
  expect(store.listedRows?.map((row) => row.id)).toContain(THREAD);
});
