// @vitest-environment jsdom
import { flushSync, mount, tick, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import { ThreadsStore } from '$lib/agent-threads/store.svelte';
import { LiveThreads } from '$lib/agent-threads/live/live.svelte';
import { outcomeFrom, updateFrom, type Action } from '$lib/agent-threads/live/run';
import type { Thread } from '$lib/agent-threads/thread';
import CodePage from '../CodePage.svelte';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$app/paths', () => ({ resolve: (path: string) => path }));
const NOW = new Date('2026-11-23T12:00:00Z');
let app: ReturnType<typeof mount> | undefined;
beforeEach(() => {
  vi.setSystemTime(NOW);
  installAnimations();
  Element.prototype.getAnimations = () => [];
  localStorage.clear();
  vi.stubGlobal('matchMedia', (media: string) => ({ media, matches: false, addEventListener: vi.fn(), removeEventListener: vi.fn() }));
  vi.stubGlobal('ResizeObserver', class { observe = vi.fn(); disconnect = vi.fn(); unobserve = vi.fn(); });
  Element.prototype.scrollIntoView = vi.fn();
  Element.prototype.scrollTo = vi.fn();
  CSS.escape ??= (value) => value;
});
afterEach(async () => {
  if (app) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
  vi.unstubAllGlobals();
  vi.useRealTimers();
});
async function settle(): Promise<void> { flushSync(); await tick(); await tick(); flushSync(); }
function thread(id: string, folder = `/projects/${id}`): Thread {
  return { id, program: 'codex', title: `${id} title`, folder, branch: null, model: null, started: NOW, last: NOW, tail: 'turn_ended', prompts: 1, dropped: id === 'local' ? 12 : 0, entries: [{ kind: 'reply', at: NOW, text: `${id} private conversation` }] };
}
type SideChatCall = Extract<Action, { call: 'side_chat' }>;

interface LocalFixture {
  readonly running?: readonly unknown[];
  readonly listings?: readonly unknown[];
  readonly localFolder?: string;
  readonly sideChat?: (action: SideChatCall) => Promise<unknown>;
}

async function open(chosen: string | null = null, native: LocalFixture = {}) {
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
it('does not reveal a previously selected imported session when Code reopens', async () => {
  const { store } = await open('imported');
  expect(store.rows?.map((row) => row.id)).toEqual(['local', 'imported']);
  expect(document.body.textContent).not.toContain('imported title');
  expect(document.body.textContent).not.toContain('imported private conversation');
  expect(document.querySelector('[data-thread="local"]')).not.toBeNull();
});
it('keeps persisted Anima sessions visible after reopening without an active runner thread', async () => {
  const { store } = await open('local');
  expect(store.live?.threads.size).toBe(0);
  expect(document.body.textContent).toContain('local private conversation');
  expect(document.querySelector('[aria-label="Conversation"]')?.textContent).toMatch(/12 earlier entries are not shown\..*local private conversation/s);
  expect(document.body.textContent).not.toContain('imported title');
  expect(store.needsYou).toBe(0);
  if (app) await unmount(app);
  app = undefined;
  await open('local');
  expect(document.body.textContent).toContain('local private conversation');
});
it('offers no imported-history entry and excludes imported projects and search hits', async () => {
  const { store } = await open();
  expect(store.needsYou).toBe(1);
  document.querySelector<HTMLButtonElement>('[aria-label="Filter threads by project"]')?.click();
  await settle();
  expect(document.body.textContent).not.toContain('Browse imported history');
  expect(document.body.textContent).not.toContain('imported');
  window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
  const search = document.querySelector<HTMLInputElement>('[aria-label="Search threads"]') ?? expect.fail('No search');
  search.value = 'imported'; search.dispatchEvent(new Event('input', { bubbles: true }));
  await settle();
  expect(document.querySelector('[data-thread="imported"]')).toBeNull();
  expect(document.body.textContent).not.toContain('imported title');
});

it('keeps imported sessions out of palette search and recent chats', async () => {
  await open();
  window.dispatchEvent(new KeyboardEvent('keydown', { key: 'k', altKey: true, shiftKey: true, bubbles: true, cancelable: true }));
  await settle();
  const palette = document.querySelector('[aria-label="Command palette"]') ?? expect.fail('No palette');
  expect(palette.textContent).toContain('local title');
  expect(palette.textContent).not.toContain('imported title');
  const input = palette.querySelector('input') ?? expect.fail('No palette input');
  input.value = 'imported'; input.dispatchEvent(new Event('input', { bubbles: true }));
  await settle();
  expect(palette.textContent).not.toContain('imported title');
});

const lineageId = (last: number): string => `0190a000-0000-7000-8000-${String(last).padStart(12, '0')}`;

function run(id: string, title: string, state: string, parent?: string) {
  return { id, title, state, mode: 'ask', program: 'codex', folder: '/projects/sample', started: NOW.toISOString(), open: [], ...(parent === undefined ? {} : { lineage: { parent, source_turn: 'exact-provider-turn' } }) };
}

function sidebarThread(id: string): HTMLElement {
  return document.querySelector<HTMLElement>(`[data-thread="${id}"]`) ?? expect.fail(`Missing row ${id}`);
}

it('TH152 keeps a build, test and interrupted review distinguishable after local Code replay', async () => {
  const thread = lineageId(30);
  const row = run(thread, 'Build, test and review', 'stopped');
  const { live } = await open(thread, { running: [row] });
  const events = [
    { kind: 'tool_call', id: 'build', name: 'command', input: 'bun run build' },
    { kind: 'tool_output', id: 'build', output: '', failed: false },
    { kind: 'tool_call', id: 'test', name: 'command', input: 'bun test' },
    { kind: 'tool_output', id: 'test', output: 'One test failed', failed: true },
    { kind: 'tool_call', id: 'review', name: 'command', input: 'git diff --check' },
    { kind: 'tool_output_delta', id: 'review', text: 'Partial review output' },
    { kind: 'turn_ended', outcome: 'interrupted' },
  ];
  const replay = async () => {
    for (const [index, event] of events.entries()) {
      const update = updateFrom({ thread, seq: index + 1, change: 'said', event });
      if (update === null) expect.fail('Invalid runner receipt fixture');
      live.take(update);
    }
    await settle();
  };
  await replay();
  const evidence = document.querySelector<HTMLDetailsElement>('details[aria-label="Execution evidence"]') ?? expect.fail('Execution evidence is unavailable');
  evidence.open = true;
  await settle();
  const steps = [...evidence.querySelectorAll('li')].map((step) => step.textContent);
  expect(evidence.textContent).toContain('/projects/sample');
  expect(evidence.textContent).toContain('Codex');
  expect(steps).toHaveLength(3);
  expect(steps[0]).toMatch(/bun run build.*Provider reported success/s);
  expect(steps[1]).toMatch(/bun test.*Provider reported failure.*One test failed/s);
  expect(steps[2]).toMatch(/git diff --check.*Effects unconfirmed.*Partial review output/s);
  await replay();
  expect(evidence.querySelectorAll('li')).toHaveLength(3);
});

it('THR-066 shows a nested waiting thread under its renamed ancestor and lets the person collapse and follow that branch', async () => {
  const [parent, child, grandchild] = [lineageId(1), lineageId(2), lineageId(3)];
  const listings = [{ thread: parent, title: 'Renamed ancestor', settled_at: NOW.toISOString() }];
  const { store, live } = await open(grandchild, { listings, running: [run(child, 'Side chat', 'stopped', parent), run(grandchild, 'Waiting descendant', 'needs_you', child), run(parent, 'Old ancestor', 'stopped')] });
  const trail = document.querySelector('[aria-label="Thread breadcrumb"]') ?? expect.fail('Missing breadcrumb');
  expect(trail.textContent).toContain('Renamed ancestor');
  expect(trail.textContent).toContain('Side chat');
  expect(sidebarThread(parent).textContent).toContain('1 child needs you');
  expect(sidebarThread(parent).nextElementSibling).toBe(sidebarThread(child));
  expect(sidebarThread(child).nextElementSibling).toBe(sidebarThread(grandchild));
  const branch = sidebarThread(parent).querySelector<HTMLButtonElement>('button[aria-expanded]') ?? expect.fail('Missing branch toggle');
  branch.click();
  await settle();
  expect(branch.getAttribute('aria-expanded')).toBe('false');
  expect(document.querySelector(`[data-thread="${grandchild}"]`)).toBeNull();
  expect(trail.querySelector<HTMLButtonElement>('button[aria-label="Open parent thread: Side chat"]')).not.toBeNull();
  trail.querySelector<HTMLButtonElement>('button[aria-label="Open parent thread: Side chat"]')?.click();
  await settle();
  expect(store.chosen).toBe(child);
  const details = document.querySelector<HTMLButtonElement>('[aria-label="Toggle thread details"]') ?? expect.fail('Missing details toggle');
  details.click();
  await settle();
  expect(document.querySelector('section[aria-label="Lineage"]')?.textContent).toContain('Renamed ancestor');
  expect(document.querySelector('section[aria-label="Side chats"]')?.textContent).toContain('Waiting descendant');
  Object.assign(listings[0] ?? expect.fail('Missing listing'), { archived: true });
  await live.readListings();
  await settle();
  expect(document.body.textContent).not.toContain('Renamed ancestor');
  expect(sidebarThread(child).textContent).not.toContain('Child of');
  expect(sidebarThread(child).textContent).toContain('1 child needs you');
});

it('TH85 shows measured use and coverage in the visible lineage', async () => {
  const [root, child, grandchild, hidden] = [lineageId(26), lineageId(27), lineageId(28), lineageId(29)];
  const measured = { input: 1_000, output: 42, session_total: true };
  const rootRow = { ...run(root, 'Measured root', 'idle'), session: 'provider-root', usage: measured };
  const args = {
    listings: [{ thread: hidden, archived: true }],
    running: [
      rootRow,
      { ...run(child, 'Repeated title', 'idle', root), session: 'provider-child', usage: { ...measured, input: 9999 } },
      run(grandchild, 'Repeated title', 'idle', child),
      run(hidden, 'Archived child', 'idle', root),
    ],
  };
  const { live } = await open(root, args);
  document.querySelector<HTMLButtonElement>('[aria-label="Toggle thread details"]')?.click();
  await settle();
  const details = document.querySelector('section[aria-label="Thread usage"]') ?? expect.fail('Missing thread usage');
  expect(details.textContent).toContain('1,042 tokens');
  expect(details.textContent).toContain('Measured on 1 of 3 visible threads.');
  expect(details.textContent).toContain('Cost estimate unavailable.');
  expect(details.textContent).not.toContain('10,041');
  const state = { thread: root, change: 'state', state: 'idle', row: { ...rootRow, usage: { ...measured, input: 2_000 } } };
  const stale = { ...state, row: rootRow };
  for (const update of [{ ...state, seq: 2 }, { ...stale, seq: 1 }, { ...state, seq: 2 }]) {
    live.take(updateFrom(update) ?? expect.fail('Invalid state fixture'));
  }
  await settle();
  expect(details.textContent).toContain('2,042 tokens');
  expect(details.textContent).not.toContain('4,084');
});

it('THR-066 renders invalid cycles as independent roots and hides the title of a missing parent', async () => {
  const [first, second, missing] = [lineageId(1), lineageId(2), lineageId(3)];
  await open(first, { running: [run(first, 'First root', 'needs_you', second), run(second, 'Second root', 'needs_you', first), run(lineageId(4), 'Missing-parent root', 'needs_you', missing)] });
  expect(document.querySelector('[aria-label="Thread breadcrumb"]')?.textContent).not.toContain('Second root');
  expect(sidebarThread(first).querySelector('button[aria-expanded]')).toBeNull();
  expect(sidebarThread(second).querySelector('button[aria-expanded]')).toBeNull();
  expect(sidebarThread(lineageId(4)).textContent).not.toContain('Child of');
});

it('opens a scratch draft from a selected Anima scratch thread', async () => {
  await open('local', { localFolder: '/Users/example/Anima Scratch/2026-11-23' });
  const newThread = document.querySelector<HTMLButtonElement>('button[aria-label="New thread"]') ?? expect.fail('No new thread button');
  newThread.click();
  await settle();
  expect(document.querySelector('h1')?.textContent.trim()).toBe('What should we work on?');
});

function turn(live: LiveThreads, thread: string, start: number, { outcome, source, prompt = 'Inspect this result' }: { outcome: string; source?: string; prompt?: string }): void {
  const raw = [
    { thread, seq: start, change: 'prompt', text: prompt, source: 'person' },
    { thread, seq: start + 1, change: 'said', event: { kind: 'message', text: 'Same response', parent: null } },
    { thread, seq: start + 2, change: 'said', event: { kind: 'turn_ended', outcome, source_turn: source } },
  ];
  for (const update of raw) live.take(updateFrom(update) ?? expect.fail('Invalid turn fixture'));
}

function sideChats(): HTMLButtonElement[] {
  return [...document.querySelectorAll<HTMLButtonElement>('button[aria-label="Side Chat from this turn"]')];
}

it('THR-067 forks the selected completed local turn, reports a refusal without retrying, and opens the read-only child only after success', async () => {
  const [parent, child] = [lineageId(11), lineageId(12)];
  const running: unknown[] = [{ ...run(parent, 'Source', 'idle'), side_chat_capable: true, preview_files: true }];
  const reply = Promise.withResolvers<unknown>();
  const calls: SideChatCall[] = [];
  const { store, live } = await open(parent, { running, sideChat: async (action) => {
    calls.push(action);
    if (calls.length === 1) return reply.promise;
    running.push({ ...run(child, 'Read-only child', 'idle', parent), lineage: { parent, source_turn: action.source_turn }, mode: 'plan', preview_files: true, local_terminal_capable: true, workspace: { kind: 'worktree', top: '/projects/sample', branch: 'side' } });
    return { outcome: 'started', thread: child, folder: '/projects/sample' };
  } });
  turn(live, parent, 1, { outcome: 'completed', source: 'provider-older', prompt: 'Review the older\n\ncheckpoint.' });
  turn(live, parent, 4, { outcome: 'completed', source: 'provider-newer', prompt: 'Review the newer checkpoint.' });
  turn(live, parent, 7, { outcome: 'interrupted', source: 'fake-interrupted-anchor' });
  turn(live, parent, 10, { outcome: 'completed' });
  await settle();
  expect(document.querySelector('button[aria-label="Toggle files"]')).not.toBeNull();
  expect(sideChats()).toHaveLength(2);
  const older = sideChats()[0] ?? expect.fail('Missing older completed turn');
  older.click();
  await settle();
  expect(older.textContent).toContain('Starting Side Chat');
  sideChats()[0]?.click();
  expect(calls).toEqual([{ call: 'side_chat', parent, source_turn: 'provider-older' }]);
  expect(store.chosen).toBe(parent);
  reply.resolve({ outcome: 'refused', why: { refusal: 'cannot_change', said: 'The source was not available.' } });
  await settle();
  expect([...document.querySelectorAll('[role="alert"]')].some((alert) => alert.textContent === 'The source was not available.')).toBe(true);
  expect(calls).toHaveLength(1);
  older.click();
  await settle();
  expect(calls).toEqual([{ call: 'side_chat', parent, source_turn: 'provider-older' }, { call: 'side_chat', parent, source_turn: 'provider-older' }]);
  expect(store.chosen).toBe(parent);
  await vi.waitFor(() => expect(live.threads.has(child)).toBe(true));
  await settle();
  expect(sidebarThread(child).textContent).toContain('Ready');
  expect(sidebarThread(parent).textContent).not.toContain('child needs you');
  const pane = document.querySelector('[aria-label="Side Chat pane"]') ?? expect.fail('Missing Side Chat pane');
  expect(pane.textContent).toContain('Read-only Side Chat');
  const disclosure = pane.querySelector('details:has(summary)') ?? expect.fail('Missing source turn disclosure');
  expect(disclosure.querySelector('summary')?.textContent).toContain('Source turn');
  disclosure.querySelector('summary')?.click();
  await vi.waitFor(() => expect(disclosure.textContent).toContain('Review the older checkpoint.'));
  expect(disclosure.textContent).not.toContain('Review the newer checkpoint.');
  expect(document.querySelector('button[aria-label="Toggle files"]')).not.toBeNull();
  expect(pane.querySelector('button[aria-label="Toggle terminal drawer"]')).toBeNull();
  expect(pane.querySelector('button[aria-label="Default model"]')?.getAttribute('aria-disabled')).toBe('true');
  expect(sideChats()).toHaveLength(2);
  vi.setSystemTime(new Date(NOW.getTime() + 1000));
  const finished = { ...run(child, 'Read-only child', 'idle', parent), mode: 'plan', last_turn: 'done' };
  live.take(updateFrom({ thread: child, seq: 1, change: 'state', state: 'idle', row: finished }) ?? expect.fail('Invalid finished child'));
  await settle();
  expect(sidebarThread(child).textContent).not.toContain('Ready');
  expect(sidebarThread(parent).textContent).toContain('1 child needs you');
  pane.querySelector<HTMLButtonElement>('button[aria-label="Close Side Chat pane"]')?.click();
  await settle();
  expect(document.querySelector('[aria-label="Side Chat pane"]')).toBeNull();
  expect(store.chosen).toBe(parent);
});

it('THR-067 hides fork actions without capability or Codex and keeps a newer selection on a late fork reply', async () => {
  const [parent, legacy, claude, child] = [lineageId(11), lineageId(12), lineageId(13), lineageId(14)];
  const reply = Promise.withResolvers<unknown>();
  const { live, store } = await open(parent, {
    running: [run(legacy, 'Old local row', 'idle'), { ...run(claude, 'Claude', 'idle'), program: 'claude_code', side_chat_capable: true }, { ...run(parent, 'Source', 'idle'), side_chat_capable: true }],
    sideChat: () => reply.promise,
  });
  for (const id of [parent, legacy, claude]) turn(live, id, 1, { outcome: 'completed', source: 'provider-older' });
  await settle();
  (sideChats()[0] ?? expect.fail('Missing permitted Side Chat')).click();
  await store.open(legacy);
  await settle();
  expect(sideChats()).toHaveLength(0);
  reply.resolve({ outcome: 'started', thread: child, folder: '/projects/sample' });
  await settle();
  expect(store.chosen).toBe(legacy);
  await store.open(claude);
  await settle();
  expect(sideChats()).toHaveLength(0);
});
