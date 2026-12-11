// @vitest-environment jsdom
import { flushSync, mount, tick, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import { LiveThreads } from '$lib/agent-threads/live/live.svelte';
import { outcomeFrom, type Action } from '$lib/agent-threads/live/run';
import { begun } from '$lib/agent-threads/live/timeline';
import ChatFoot from '../ChatFoot.svelte';

const AT = new Date('2026-12-05T18:00:00Z');
const THREAD = '0190b000-0000-7000-8000-000000000045';
let view: ReturnType<typeof mount> | undefined;

beforeEach(() => {
  installAnimations();
  localStorage.clear();
  Element.prototype.scrollIntoView ??= () => undefined;
  vi.stubGlobal('matchMedia', (media: string) => ({ media, matches: false, addEventListener: vi.fn(), removeEventListener: vi.fn() }));
});

afterEach(async () => {
  if (view !== undefined) await unmount(view);
  view = undefined;
  document.body.replaceChildren();
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

function say(box: HTMLElement, data: string): void {
  box.dispatchEvent(new InputEvent('beforeinput', { inputType: 'insertText', data, bubbles: true, cancelable: true }));
  flushSync();
}

function press(box: HTMLElement, key: string): void {
  box.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true }));
  flushSync();
}

const catalog = {
  outcome: 'commands', pending: false, skills: [],
  commands: [
    { name: 'review:changes', description: 'Review approved changes', run: 'text' },
    { name: 'review:remote', run: 'text', leaves_computer: true },
    { name: 'review:call', run: 'call' },
    { name: 'review invalid', run: 'text' },
  ],
};

it('shows runnable Claude commands only on request and leaves selection in the draft until Send', async () => {
  vi.useFakeTimers();
  const calls: Action[] = [];
  let pending = true;
  const live = new LiveThreads({
    call: (action: Action) => {
      calls.push(action);
      const payload = action.call !== 'commands' ? { outcome: 'ok' } : pending
        ? { outcome: 'commands', commands: [], skills: [], pending: true }
        : catalog;
      return Promise.resolve(outcomeFrom(payload) ?? expect.fail('Unexpected runner reply'));
    },
    watch: async () => () => undefined,
    notify: async () => undefined,
  }, () => ({ front: true, chosen: THREAD }));
  live.linked = true;
  const thread = begun({ id: THREAD, program: 'claude_code', state: 'idle', folder: '/work/sample', mode: 'ask', model: null,
    session: null, title: 'Check the changes', started: AT, ended: null, open: [] }, AT);
  view = mount(ChatFoot, { target: document.body, props: { thread, live, id: THREAD } });
  flushSync();
  const box = document.querySelector<HTMLElement>('[role="textbox"]') ?? expect.fail('Composer missing');
  box.focus();
  expect(calls.filter((call) => call.call === 'commands')).toEqual([]);
  say(box, '/review');
  await tick();
  expect(box.textContent).toContain('/review');
  expect(calls.filter((call) => call.call === 'commands')).toEqual([{ call: 'commands', thread: THREAD }]);
  expect(document.body.textContent).toContain('Loading provider commands');
  pending = false;
  await vi.advanceTimersByTimeAsync(1_000);
  await tick();
  expect(calls.filter((call) => call.call === 'commands')).toHaveLength(2);
  const list = document.querySelector('[role="listbox"][aria-label="Commands"]') ?? expect.fail('Commands list missing');
  expect(list.textContent).toContain('/review:changes');
  expect(list.textContent).not.toMatch(/review:remote|review:call|review invalid/);
  press(box, 'Enter');
  await tick();
  expect(box.textContent).toContain('/review:changes');
  expect(calls.filter((call) => call.call === 'send')).toEqual([]);
  say(box, 'today');
  press(box, 'Enter');
  await tick();
  expect(calls.filter((call) => call.call === 'send')).toEqual([{ call: 'send', thread: THREAD, text: '/review:changes today' }]);
});

it('sends only an explicitly selected Codex skill as a typed catalog entry', async () => {
  const calls: Action[] = [];
  const path = '/work/sample/.agents/skills/review/SKILL.md';
  const live = new LiveThreads({
    call: (action: Action) => {
      calls.push(action);
      const payload = action.call === 'commands' ? { outcome: 'commands', pending: false, commands: [], skills: [
        { name: 'review', path, scope: 'repo', description: 'Review the changes' },
        { name: 'outsider', path: '/work/sample-else/outsider/SKILL.md', scope: 'repo' },
      ] } : { outcome: 'ok' };
      return Promise.resolve(outcomeFrom(payload) ?? expect.fail('Unexpected runner reply'));
    },
    watch: async () => () => undefined,
    notify: async () => undefined,
  }, () => ({ front: true, chosen: THREAD }));
  live.linked = true;
  const thread = begun({ id: THREAD, program: 'codex', state: 'idle', folder: '/work/sample', mode: 'ask', model: null,
    workspace: { kind: 'worktree', top: '/work/sample', branch: 'topic' }, localTerminalCapable: true,
    session: null, title: 'Check the changes', started: AT, ended: null, open: [] }, AT);
  view = mount(ChatFoot, { target: document.body, props: { thread, live, id: THREAD } });
  flushSync();
  const box = document.querySelector<HTMLElement>('[role="textbox"]') ?? expect.fail('Composer missing');
  box.focus();
  say(box, '$');
  await vi.waitFor(() => expect(document.querySelector('[role="listbox"][aria-label="Skills"]')?.textContent).toContain('review'));
  expect(document.querySelector('[role="listbox"]')?.textContent).not.toContain('outsider');
  press(box, 'Enter');
  expect(document.querySelector('[aria-label="Draft context"]')?.textContent).toContain('Skill · review');
  expect(calls.filter(({ call }) => call === 'send')).toEqual([]);
  say(box, 'Check this change');
  press(box, 'Enter');
  await vi.waitFor(() => expect(calls.filter(({ call }) => call === 'send')).toEqual([
    { call: 'send', thread: THREAD, text: 'Check this change', skills: [{ name: 'review', path }] },
  ]));
  say(box, 'Explain $review');
  press(box, 'Escape');
  press(box, 'Enter');
  await vi.waitFor(() => expect(calls.filter(({ call }) => call === 'send').at(-1)).toEqual(
    { call: 'send', thread: THREAD, text: 'Explain $review' },
  ));
});

it('runs only the native Codex compact advertised for the selected thread', async () => {
  const calls: Action[] = [];
  const live = new LiveThreads({
    call: (action: Action) => {
      calls.push(action);
      const payload = action.call === 'commands'
        ? { ...catalog, commands: [{ name: 'compact', run: 'call' }, { name: 'compact:another', run: 'call' }] }
        : { outcome: 'ok' };
      return Promise.resolve(outcomeFrom(payload) ?? expect.fail('Unexpected runner reply'));
    },
    watch: async () => () => undefined,
    notify: async () => undefined,
  }, () => ({ front: true, chosen: THREAD }));
  live.linked = true;
  const thread = begun({ id: THREAD, program: 'codex', state: 'idle', folder: '/work/sample', mode: 'ask', model: null,
    session: 'provider-thread', title: 'Keep the draft', started: AT, ended: null, open: [] }, AT);
  view = mount(ChatFoot, { target: document.body, props: { thread, live, id: THREAD } });
  flushSync();
  const box = document.querySelector<HTMLElement>('[role="textbox"]') ?? expect.fail('Composer missing');
  box.focus();
  say(box, '/comp');
  const list = () => document.querySelector('[role="listbox"][aria-label="Commands"]')?.textContent;
  await vi.waitFor(() => expect(list()).toContain('/compact'));
  expect(list()).not.toContain('/compact:another');
  expect(calls.some(({ call }) => call === 'compact')).toBe(false);
  press(box, 'Enter');
  await vi.waitFor(() => expect(calls.filter(({ call }) => call === 'compact')).toEqual([{ call: 'compact', thread: THREAD }]));
  expect(calls.some(({ call }) => call === 'send')).toBe(false);
  await vi.waitFor(() => expect(document.body.textContent).toContain('Context compaction requested.'));
});
