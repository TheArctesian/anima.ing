// @vitest-environment jsdom
import { flushSync, mount, tick, unmount } from 'svelte';
import { afterEach, beforeAll, expect, it, vi } from 'vitest';
import { LiveThreads } from '$lib/agent-threads/live/live.svelte';
import { frame, madeShell, stateFrame, THREAD } from '$lib/agent-threads/live/tests/frames.fixture';
import { ThreadsStore } from '$lib/agent-threads/store.svelte';
import { installAnimations } from '$lib/forms/animations.fixture';
import ThreadBody from '../chat/ThreadBody.svelte';
import ApprovalRow from './ApprovalRow.svelte';

const NOW = new Date('2026-11-20T10:05:00Z');
let app: ReturnType<typeof mount> | undefined;

beforeAll(() => {
  installAnimations();
  Element.prototype.scrollTo ??= () => undefined;
  globalThis.ResizeObserver ??= class {
    observe(): void { return undefined; }
    unobserve(): void { return undefined; }
    disconnect(): void { return undefined; }
  };
});

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

function button(name: string): HTMLButtonElement | undefined {
  return [...document.querySelectorAll('button')].find((found) => found.textContent.trim() === name);
}

it('shows the context and literal patch of a live approval without changing its answer', async () => {
  const shell = madeShell();
  const live = new LiveThreads(shell, () => ({ front: true, chosen: THREAD }), () => NOW);
  await live.begin();
  shell.emit(stateFrame(1, 'working', { program: 'codex' }));
  const patch = [
    '--- a/example.txt', '+++ b/example.txt', '@@ -1,8 +1,9 @@', '-old',
    ...Array.from({ length: 8 }, () => ' same'),
    '+<img src="https://example.test/pixel">',
  ].join('\n');
  shell.emit(frame(2, { change: 'asked', request: 'approval-1', detail: {
    kind: 'file_change', tool: 'provider-item-8', subject: 'Update the example output', diff: patch, session_rules: [], questions: [],
  } }));
  const store = new ThreadsStore({ list: () => Promise.resolve([]), read: () => Promise.reject(new Error('no file')) }, null, () => NOW, live);
  await store.open(THREAD);
  app = mount(ThreadBody, { target: document.body, props: { store, now: NOW } });
  await tick();
  flushSync();

  const row = document.querySelector('[aria-label="File change approval"]') ?? expect.fail('Approval is not shown in the live thread');
  expect([...row.querySelectorAll('dt, dd')].map((entry) => entry.textContent?.trim())).toEqual(['Folder', '/w/anima.ing', 'Tool', 'File change']);
  expect(row.textContent).toContain('Codex');
  expect(row.textContent).toContain('Update the example output');
  const preview = row.querySelector('[aria-label="Patch"]') ?? expect.fail('No patch to review');
  expect(preview.textContent).not.toContain('<img');
  button('Show more')?.click();
  flushSync();
  expect(preview.textContent).toBe(patch);
  expect(row.querySelector('img')).toBeNull();
  expect(button('Decline')).toBeDefined();
  button('Approve')?.click();
  expect(shell.calls.at(-1)).toEqual({ call: 'answer', thread: THREAD, request: 'approval-1', answer: { answer: 'allow' } });
});

const twelve = Array.from({ length: 12 }, () => 'line').join('\n');

it.each([
  { detail: twelve, startsWith: twelve, folded: false },
  { detail: twelve + '\nlast', startsWith: twelve, folded: true },
  { detail: '🧪'.repeat(600), startsWith: '🧪'.repeat(600), folded: false },
  { detail: '🧪'.repeat(600) + 'last', startsWith: '🧪'.repeat(600), folded: true },
])('shows full approval text only within both budgets ($folded)', ({ detail, startsWith, folded }) => {
  const decide = vi.fn();
  app = mount(ApprovalRow, { target: document.body, props: { kind: 'command', detail, onDecide: decide } });
  flushSync();

  const command = document.querySelector('[aria-label="Command"]') ?? expect.fail('No command to review');
  expect(command.textContent?.replace(/…$/u, '')).toBe(startsWith);
  const disclose = button('Show more');
  if (!folded) {
    expect(disclose).toBeUndefined();
    return;
  }

  expect(disclose?.getAttribute('aria-expanded')).toBe('false');
  disclose?.click();
  flushSync();
  expect(command.textContent).toBe(detail);
  expect(button('Show less')?.getAttribute('aria-expanded')).toBe('true');
  expect(button('Approve')).toBeDefined();
  expect(button('Decline')).toBeDefined();
  expect(decide).not.toHaveBeenCalled();
});
