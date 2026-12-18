/**
 * The Code page over a runner of this computer that lists one thread Anima started, `local`, and one imported session,
 * `imported`: the harness of `local-sessions.svelte.test.ts`. It is a Svelte module, as that test is: Svelte's compile of
 * its `await`s gives `settle` the turns that the side-chat refusal of THR-067 needs to show.
 */
import { flushSync, mount, tick, unmount } from 'svelte';
import { expect, vi } from 'vitest';
import { LiveThreads } from '$lib/agent-threads/live/live.svelte';
import { outcomeFrom, type Action } from '$lib/agent-threads/live/run';
import { ThreadsStore } from '$lib/agent-threads/store.svelte';
import type { Thread } from '$lib/agent-threads/thread';
import CodePage from '../CodePage.svelte';

// eslint-disable-next-line svelte/prefer-svelte-reactivity -- the fixed time of the fixture, never changed
export const NOW = new Date('2026-11-23T12:00:00Z');
let app: ReturnType<typeof mount> | undefined;

/** Takes the page away, if one is open. */
export async function close(): Promise<void> {
  if (app) await unmount(app);
  app = undefined;
}

export async function settle(): Promise<void> { flushSync(); await tick(); await tick(); flushSync(); }
function thread(id: string, folder = `/projects/${id}`): Thread {
  return { id, program: 'codex', title: `${id} title`, folder, branch: null, model: null, started: NOW, last: NOW, tail: 'turn_ended', prompts: 1, dropped: id === 'local' ? 12 : 0, entries: [{ kind: 'reply', at: NOW, text: `${id} private conversation` }] };
}
export type SideChatCall = Extract<Action, { call: 'side_chat' }>;

export interface LocalFixture {
  readonly running?: readonly unknown[];
  readonly listings?: readonly unknown[];
  readonly localFolder?: string;
  readonly sideChat?: (action: SideChatCall) => Promise<unknown>;
}

export async function open(chosen: string | null = null, native: LocalFixture = {}) {
  const rows = [thread('local', native.localFolder), thread('imported')];
  const read = vi.fn(async (id: string) => rows.find((row) => row.id === id) ?? expect.fail('Unknown fixture thread'));
  const live = new LiveThreads({ call: async (action) => {
    const reply = action.call === 'side_chat' ? await native.sideChat?.(action) : action.call === 'list'
      ? { outcome: 'threads', threads: native.running ?? [] }
      : { outcome: 'listings', listings: [{ thread: 'local', started_by_anima: true }, ...(native.listings ?? [])] };
    const result = outcomeFrom(reply);
    if (result === null) throw new Error('Invalid fixture');
    return result;
  }, watch: async () => () => undefined, notify: async () => undefined }, () => ({ front: true, chosen: null }));
  await live.readListings();
  await live.readRows();
  const store = new ThreadsStore({ list: async () => rows, read }, localStorage, () => NOW, live);
  await store.loadList();
  if (chosen !== null) await store.open(chosen);
  app = mount(CodePage, { target: document.body, props: { store } });
  await settle();
  return { store, read, live };
}
