// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { LiveThreads } from '$lib/agent-threads/live/live.svelte';
import { updateFrom, type Action } from '$lib/agent-threads/live/run';
import { installAnimations } from '$lib/forms/animations.fixture';
import SideChatPane from './SideChatPane.svelte';

const PARENT = '0190a100-0000-7000-8000-000000000001';
const CHILD = '0190a100-0000-7000-8000-000000000002';
const FOREIGN = '0190a100-0000-7000-8000-000000000003';
const REQUEST = '0190a100-0000-7000-8000-000000000004';
let app: ReturnType<typeof mount> | undefined;

beforeEach(() => {
  localStorage.clear();
  installAnimations();
  Element.prototype.getAnimations = () => [];
  Element.prototype.scrollTo = vi.fn();
  vi.stubGlobal('matchMedia', () => ({ matches: false, addEventListener: vi.fn(), removeEventListener: vi.fn() }));
  vi.stubGlobal('ResizeObserver', class { observe = vi.fn(); disconnect = vi.fn(); });
});

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
  vi.unstubAllGlobals();
});

function runner() {
  const calls: Action[] = [];
  const live = new LiveThreads({
    call: async (action) => { calls.push(action); return { outcome: 'ok' }; },
    watch: async () => () => undefined,
    notify: async () => undefined,
  }, () => ({ front: true, chosen: PARENT }));
  return { live, calls };
}

function apply(live: LiveThreads, thread: string, seq: number, change: Record<string, unknown>): void {
  live.take(updateFrom({ thread, seq, ...change }) ?? expect.fail('Invalid update fixture'));
  flushSync();
}

function state(live: LiveThreads, id: string, seq: number, parent?: string): void {
  const state = id === CHILD ? 'needs_you' : 'working';
  const row = { id, title: id === CHILD ? 'Patch question' : 'Parent thread', program: 'codex',
    mode: parent === undefined ? 'ask' : 'plan', folder: '/fixtures/project', state, open: [REQUEST], started: '2026-12-04T00:00:00Z',
    ...(parent === undefined ? {} : { lineage: { parent, source_turn: 'source-completed' } }) };
  apply(live, id, seq, { change: 'state', state, row });
}

function button(name: string): HTMLButtonElement {
  return [...document.querySelectorAll('button')]
    .find((control) => (control.getAttribute('aria-label') ?? control.textContent?.trim()) === name)
    ?? expect.fail(`Missing button ${name}`);
}

it('waits for the exact child, updates its transcript and targets an approval only at that child', async () => {
  const { live, calls } = runner();
  const onClose = vi.fn();
  state(live, PARENT, 1);
  app = mount(SideChatPane, { target: document.body, props: { live, parentId: PARENT, childId: CHILD, onClose } });
  flushSync();
  expect(document.body.textContent).toContain('Waiting for Side Chat…');
  expect(document.querySelector('[role="textbox"]')).toBeNull();

  state(live, CHILD, 1, PARENT);
  apply(live, PARENT, 2, { change: 'said', event: { kind: 'text_delta', text: 'Other lane keeps streaming' } });
  apply(live, CHILD, 2, { change: 'prompt', source: 'person', text: 'Explain the selected changes' });
  apply(live, CHILD, 3, { change: 'asked', request: REQUEST, detail: { kind: 'command', tool: 'shell', subject: 'read fixture' } });
  expect(document.body.textContent).toContain('Explain the selected changes');
  expect(document.body.textContent).not.toContain('Other lane keeps streaming');
  expect(document.querySelector('[role="textbox"]')).not.toBeNull();

  button('Decline').click();
  await vi.waitFor(() => expect(calls).toEqual([
    { call: 'answer', thread: CHILD, request: REQUEST, answer: { answer: 'deny', message: 'The person declined this.' } },
  ]));
  button('Close Side Chat pane').click();
  expect(onClose).toHaveBeenCalledOnce();
  expect(calls).toHaveLength(1);
});

it('hides transcript and controls when a late row does not belong to the selected parent', () => {
  const { live, calls } = runner();
  state(live, PARENT, 1);
  app = mount(SideChatPane, { target: document.body, props: { live, parentId: PARENT, childId: CHILD, onClose: vi.fn() } });
  flushSync();
  state(live, CHILD, 1, FOREIGN);
  apply(live, CHILD, 2, { change: 'prompt', source: 'person', text: 'Unrelated thread prompt' });

  expect(document.body.textContent).toContain('This Side Chat is unavailable.');
  expect(document.body.textContent).not.toContain('Patch question');
  expect(document.body.textContent).not.toContain('Unrelated thread prompt');
  expect(document.querySelector('[role="textbox"]')).toBeNull();
  expect(calls).toEqual([]);
});
