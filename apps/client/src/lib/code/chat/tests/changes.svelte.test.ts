// @vitest-environment jsdom
import { flushSync, mount, tick, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { LiveThreads } from '$lib/agent-threads/live/live.svelte';
import { outcomeFrom, updateFrom, type Outcome } from '$lib/agent-threads/live/run';
import type { Viewable } from '$lib/agent-threads/workspace/changes';
import { ThreadsStore } from '$lib/agent-threads/store.svelte';
import type { Thread } from '$lib/agent-threads/thread';
import { RunnerShellError, type RunnerShell } from '$lib/desktop/agent-threads/runner';
import { installAnimations } from '$lib/forms/animations.fixture';
import CodePage from '../CodePage.svelte';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$app/paths', () => ({ resolve: (path: string) => path }));

const NOW = new Date('2026-11-23T12:00:00Z');
const FIRST = '00000000-0000-0000-0000-000000000001';
const SECOND = '00000000-0000-0000-0000-000000000002';

let app: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
  vi.unstubAllGlobals();
});

async function settle(): Promise<void> {
  flushSync();
  await tick();
  await tick();
  flushSync();
}

function shown(value: unknown): Outcome {
  return outcomeFrom(value) ?? expect.fail('Invalid runner frame');
}

function thread(id: string, title: string): Thread {
  return {
    id, program: 'codex', title, folder: '/projects/work', branch: null, model: null, started: NOW, last: NOW, tail: 'turn_ended',
    prompts: 1, dropped: 0, entries: [{ kind: 'reply', at: NOW, text: 'A previous reply' }],
  };
}

async function open(call: RunnerShell['call']): Promise<ThreadsStore> {
  installAnimations();
  Element.prototype.getAnimations = () => [];
  Element.prototype.scrollIntoView = vi.fn();
  Element.prototype.scrollTo = vi.fn();
  CSS.escape ??= (value) => value;
  localStorage.clear();
  vi.stubGlobal('matchMedia', (media: string) => ({ media, matches: false, addEventListener: vi.fn(), removeEventListener: vi.fn() }));
  vi.stubGlobal('ResizeObserver', class { observe = vi.fn(); disconnect = vi.fn(); unobserve = vi.fn(); });
  const rows = [thread(FIRST, 'First local thread'), thread(SECOND, 'Second local thread')];
  const live = new LiveThreads({ call, watch: async (_update, linked) => { linked(true); return () => undefined; }, notify: async () => undefined }, () => ({ front: true, chosen: null }));
  await live.readListings();
  const store = new ThreadsStore({ list: async () => rows, read: async (id) => rows.find((row) => row.id === id) ?? expect.fail('Unknown thread') }, localStorage, () => NOW, live);
  await store.loadList();
  await store.open(FIRST);
  app = mount(CodePage, { target: document.body, props: { store } });
  await settle();
  return store;
}

function clickChanges(): void {
  const button = document.querySelector<HTMLButtonElement>('button[aria-label="Toggle changes"]') ?? expect.fail('Changes action available');
  button.click();
}

function patch(path: string, line: string, viewed: readonly Viewable[] = [], truncated = false): Outcome {
  return shown({
    outcome: 'workspace_changes',
    result: {
      result: 'ready', turns: [1], viewed,
      changes: {
        files: [
          { path, kind: 'added', additions: 1, deletions: 0, binary: false, patch: `@@ -0,0 +1 @@\n+${line}` },
          { path: 'other.txt', kind: 'added', additions: 1, deletions: 0, binary: false, patch: '@@ -0,0 +1 @@\n+another file patch' },
        ],
        additions: 2, deletions: 0, truncated,
      },
    },
  });
}

it('keeps Changes scoped to the selected thread and turns, with an explicit older-runner state', async () => {
  const first = Promise.withResolvers<Outcome>();
  const call = vi.fn<RunnerShell['call']>(async (action) => {
    if (action.call === 'listings') {
      return shown({ outcome: 'listings', listings: [FIRST, SECOND].map((id) => ({ thread: id, started_by_anima: true })) });
    }
    if (action.call === 'version') return shown({ outcome: 'version', version: '0.1.0' });
    if (action.call !== 'workspace_changes') return { outcome: 'ok' };
    if (action.thread === FIRST) return first.promise;
    if (action.scope.scope === 'turn') throw new RunnerShellError('not_running');
    return patch('second.txt', 'selected thread patch');
  });

  const store = await open(call);
  clickChanges();
  await settle();
  expect(document.body.textContent).toContain('Loading changes');
  expect(document.querySelector<HTMLSelectElement>('[aria-label="Changes"] select')?.disabled).toBe(true);
  expect(call).toHaveBeenCalledWith({ call: 'workspace_changes', thread: FIRST, scope: { scope: 'uncommitted' } });

  await store.open(SECOND);
  await settle();
  const panel = document.querySelector('[aria-label="Changes"]') ?? expect.fail('Changes panel is open');
  const files = [...panel.querySelectorAll<HTMLButtonElement>('article button[aria-expanded]')];
  const [primary, other] = files;
  expect(files.map((button) => button.getAttribute('aria-expanded'))).toEqual(['false', 'false']);
  expect(panel.textContent).not.toContain('selected thread patch');
  expect(panel.textContent).not.toContain('another file patch');
  primary?.click();
  await settle();
  expect(panel.textContent).toContain('selected thread patch');
  other?.click();
  await settle();
  expect(files.map((button) => button.getAttribute('aria-expanded'))).toEqual(['false', 'true']);
  expect(panel.textContent).not.toContain('selected thread patch');
  expect(panel.textContent).toContain('another file patch');

  const search = panel.querySelector<HTMLButtonElement>('header button[aria-expanded]') ?? expect.fail('Changes Find is available');
  search.click();
  await settle();
  const input = panel.querySelector<HTMLInputElement>('input[aria-label="Find in changes"]') ?? expect.fail('Find input is available');
  input.value = 'PATCH';
  input.dispatchEvent(new Event('input', { bubbles: true }));
  await settle();
  expect(primary?.getAttribute('aria-expanded')).toBe('true');
  expect(panel.querySelector('mark')?.textContent).toBe('patch');
  input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }));
  await settle();
  expect(document.activeElement).toBe(search);
  expect(other?.getAttribute('aria-expanded')).toBe('true');

  first.resolve(patch('first.txt', 'stale patch from first thread'));
  await settle();
  expect(panel.textContent).not.toContain('first.txt');
  expect(panel.textContent).toContain('another file patch');

  const scope = panel.querySelector('select') ?? expect.fail('Changes scope is selectable');
  scope.value = 'turn-1';
  scope.dispatchEvent(new Event('change', { bubbles: true }));
  await settle();
  expect(call).toHaveBeenCalledWith({ call: 'workspace_changes', thread: SECOND, scope: { scope: 'turn', turn: 1 } });
  expect(call).toHaveBeenCalledWith({ call: 'version' });
  await vi.waitFor(() => expect(panel.textContent).toContain('Update the local Anima daemon to see changes'));
  expect(panel.textContent).not.toContain('another file patch');
});

it('marks the accepted thread patch, without applying its proof to uncommitted or incomplete changes', async () => {
  const proof = 'v'.repeat(86);
  const marked = Promise.withResolvers<Outcome>();
  const call = vi.fn<RunnerShell['call']>(async (action) => {
    if (action.call === 'listings') return shown({ outcome: 'listings', listings: [{ thread: FIRST, started_by_anima: true }] });
    if (action.call === 'workspace_viewed') return marked.promise;
    if (action.call === 'workspace_changes') {
      return patch('pending.txt', 'a patch', [{ path: 'pending.txt', state: 'changed', proof }], action.scope.scope === 'turn');
    }
    return { outcome: 'ok' };
  });

  await open(call);
  clickChanges();
  await settle();
  const panel = document.querySelector('[aria-label="Changes"]') ?? expect.fail('Changes panel is open');
  const scope = panel.querySelector('select') ?? expect.fail('Scope is available');
  const viewed = () => panel.querySelector<HTMLInputElement>('input[aria-label="Viewed pending.txt"]');
  expect(viewed()).toBeNull();

  scope.value = 'thread';
  scope.dispatchEvent(new Event('change', { bubbles: true }));
  await settle();
  expect(viewed()?.checked).toBe(false);
  expect(panel.textContent).toContain('Changed');
  (viewed() ?? expect.fail('Viewed control is available')).click();
  await settle();
  expect(call).toHaveBeenCalledWith({
    call: 'workspace_viewed', thread: FIRST, scope: { scope: 'thread' }, path: 'pending.txt', proof, viewed: true,
  });
  expect(viewed()?.checked).toBe(false);
  marked.resolve({ outcome: 'ok' });
  await settle();
  expect(viewed()?.checked).toBe(true);
  expect(panel.textContent).not.toContain('Changed');

  scope.value = 'turn-1';
  scope.dispatchEvent(new Event('change', { bubbles: true }));
  await settle();
  expect(viewed()).toBeNull();
});

it('opens the exact completed turn beside the conversation and refuses a mismatched checkpoint', async () => {
  const worktree = '/projects/work';
  const row = { id: FIRST, program: 'codex', title: 'First local thread', folder: worktree, state: 'idle', mode: 'ask', started: NOW.toISOString(), open: [], workspace: { kind: 'worktree', top: worktree } };
  const proof = 'd'.repeat(86);
  const call = vi.fn<RunnerShell['call']>(async (action) => {
    if (action.call === 'listings') return shown({ outcome: 'listings', listings: [{ thread: FIRST, started_by_anima: true }] });
    if (action.call === 'list') return shown({ outcome: 'threads', threads: [row] });
    if (action.call !== 'workspace_changes') return { outcome: 'ok' };
    const matched = action.turn_end === 42;
    return shown({
      outcome: 'workspace_changes',
      result: {
        result: 'ready', turns: [2, 7],
        checkpoint: { turn: matched ? 2 : 7, commit: 'a'.repeat(40), turn_end: matched ? 42 : 91 },
        viewed: [{ path: 'selected.txt', state: 'unviewed', proof }],
        changes: { files: [{ path: 'selected.txt', kind: 'added', additions: 1, deletions: 0, binary: false, patch: '@@ -0,0 +1 @@\n+exact patch' }], additions: 1, deletions: 0, truncated: false },
      },
    });
  });
  const store = await open(call);
  const stop = await store.live?.begin();
  for (const [first, prompt, outcome] of [[40, 'Review the first', 'completed'], [50, 'An interrupted turn', 'interrupted'], [70, 'Another completed turn', 'completed']] as const) {
    for (const frame of [
      { thread: FIRST, seq: first, change: 'prompt', text: prompt, source: 'person' },
      { thread: FIRST, seq: first + 1, change: 'said', event: { kind: 'message', text: prompt, parent: null } },
      { thread: FIRST, seq: first + 2, change: 'said', event: { kind: 'turn_ended', outcome } },
    ]) store.live?.take(updateFrom(frame) ?? expect.fail('Invalid timeline update'));
  }
  await settle();
  const reviews = [...document.querySelectorAll<HTMLButtonElement>('button')].filter((button) => button.textContent?.trim() === 'Review this turn');
  expect(reviews).toHaveLength(2);
  reviews[0]?.click();
  await settle();
  const panel = document.querySelector('[aria-label="Changes"]') ?? expect.fail('Review opens Changes');
  expect(document.activeElement?.getAttribute('aria-label')).toBe('Workspace context');
  expect(panel.textContent).toContain('aaaaaaaaaaaa');
  expect(panel.textContent).toContain(worktree);
  expect(panel.querySelector('select')?.value).toBe('turn-2');
  panel.querySelector<HTMLInputElement>('input[aria-label="Viewed selected.txt"]')?.click();
  await settle();
  expect(call).toHaveBeenCalledWith({ call: 'workspace_viewed', thread: FIRST, scope: { scope: 'turn', turn: 2 }, path: 'selected.txt', proof, viewed: true });
  reviews[1]?.click();
  await settle();
  expect(document.querySelector('[aria-label="Changes"]')?.textContent).toContain('An exact checkpoint for this turn is unavailable');
  expect(document.querySelector('[aria-label="Changes"]')?.textContent).not.toContain('selected.txt');
  stop?.();
});

it('creates an isolated fork from the reviewed completed turn and checks an uncertain create without sending it twice', async () => {
  const worktree = '/projects/work';
  const row = { id: FIRST, program: 'codex', title: 'First local thread', folder: worktree, state: 'idle', mode: 'ask', started: NOW.toISOString(), open: [], writable_fork_capable: true, workspace: { kind: 'worktree', top: worktree } };
  const commit = 'b'.repeat(40);
  const call = vi.fn<RunnerShell['call']>(async (action) => {
    if (action.call === 'listings') return shown({ outcome: 'listings', listings: [{ thread: FIRST, started_by_anima: true }] });
    if (action.call === 'list') return shown({ outcome: 'threads', threads: [row] });
    if (action.call === 'workspace_changes') return shown({ outcome: 'workspace_changes', result: {
      result: 'ready', turns: [2], checkpoint: { turn: 2, commit, turn_end: 42 },
      changes: { files: [], additions: 0, deletions: 0, truncated: false },
    } });
    if (action.call !== 'selected_fork') return { outcome: 'ok' };
    if (action.fork.action === 'prepare') return shown({ outcome: 'selected_fork', fork: { status: 'prepared', ticket: SECOND } });
    if (action.fork.action === 'run') return shown({ outcome: 'selected_fork', fork: { status: 'creating', ticket: SECOND } });
    return shown({ outcome: 'selected_fork', fork: { status: 'ready', child: SECOND } });
  });
  const store = await open(call);
  const stop = await store.live?.begin();
  for (const frame of [
    { thread: FIRST, seq: 40, change: 'prompt', text: 'The exact earlier turn', source: 'person' },
    { thread: FIRST, seq: 41, change: 'said', event: { kind: 'message', text: 'The exact earlier reply', parent: null } },
    { thread: FIRST, seq: 42, change: 'said', event: { kind: 'turn_ended', outcome: 'completed', source_turn: 'provider-earlier' } },
  ]) store.live?.take(updateFrom(frame) ?? expect.fail('Invalid timeline update'));
  await settle();
  const click = (label: string) => ([...document.querySelectorAll('button')].find((button) => button.textContent?.trim() === label) ?? expect.fail(label)).click();
  click('Fork from here');
  await settle();
  expect(call).toHaveBeenCalledWith({ call: 'workspace_changes', scope: { scope: 'thread' }, thread: FIRST, turn_end: 42 });
  click('Create fork');
  await vi.waitFor(() => expect(document.body.textContent).toContain('The fork is still being prepared.'));
  expect(store.chosen).toBe(FIRST);
  click('Check fork status');
  await vi.waitFor(() => expect(store.chosen).toBe(SECOND));
  expect(call.mock.calls.flatMap(([action]) => action.call === 'selected_fork' ? [action] : [])).toEqual([
    { call: 'selected_fork', parent: FIRST, fork: { action: 'prepare', checkpoint: { source_turn: 'provider-earlier', turn_end: 42, commit } } },
    { call: 'selected_fork', parent: FIRST, fork: { action: 'run', ticket: SECOND } },
    { call: 'selected_fork', parent: FIRST, fork: { action: 'status', ticket: SECOND } },
  ]);
  stop?.();
});
