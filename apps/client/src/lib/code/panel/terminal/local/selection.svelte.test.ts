// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import type { TerminalRequest } from '$lib/agent-threads/workspace/terminal';
import type { ScreenOpener } from '$lib/sessions/screen/screen';
import { TerminalCalls } from './calls';
import LocalTerminalDrawer from './LocalTerminalDrawer.svelte';

const surface = vi.hoisted((): { selected: string; changed: (hasSelection: boolean) => void } => ({ selected: '', changed: () => undefined }));
vi.mock('$lib/sessions/screen/screen', () => ({
  openScreen: ((_host, hooks) => {
    surface.changed = (selected) => hooks.onselectionchange?.(selected);
    return Promise.resolve({
      size: () => ({ rows: 24, cols: 80 }),
      write: () => undefined,
      reset: () => undefined,
      fit: () => undefined,
      focus: () => undefined,
      blur: () => undefined,
      paste: () => undefined,
      find: () => false,
      clearFind: () => undefined,
      jumpToLive: () => undefined,
      selection: () => surface.selected,
      dispose: () => undefined,
    });
  }) satisfies ScreenOpener,
}));

let app: ReturnType<typeof mount> | undefined;
afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
  vi.unstubAllGlobals();
});

function button(name: string): HTMLButtonElement {
  return [...document.querySelectorAll('button')].find((item) => item.textContent.trim() === name) ?? expect.fail(`Missing button ${name}`);
}

function select(text: string): void {
  surface.selected = text;
  surface.changed(text !== '');
  flushSync();
}

it.each([undefined, '0190a000-0000-7000-8000-000000000002'])('adds only an explicit, bounded terminal selection to the owning draft for session %s', async (session) => {
  vi.stubGlobal('ResizeObserver', class {
    observe = vi.fn();
    disconnect = vi.fn();
  });
  const clipboard = vi.fn();
  vi.stubGlobal('navigator', { clipboard: { writeText: clipboard } });
  const runner = vi.fn((request: TerminalRequest) => Promise.resolve({
    ok: true as const,
    outcome: { outcome: 'local_terminal' as const, terminal: (request.kind === 'session' ? request.command.kind : request.kind) === 'read'
      ? { kind: 'chunk' as const, bytes: new Uint8Array(), next: 0, skipped: false, ended: false }
      : { kind: 'ready' as const } },
  }));
  const onContext = vi.fn(() => true);
  const thread = '0190a000-0000-7000-8000-000000000001';
  const worktree = '/projects/synthetic/worktree';
  app = mount(LocalTerminalDrawer, { target: document.body, props: { thread, session, worktree, calls: new TerminalCalls(runner), onContext } });
  flushSync();
  button(session === undefined ? 'Open terminal' : 'Attach to terminal').click();
  await vi.waitFor(() => expect(button('Add selection to draft').disabled).toBe(true));

  select('a'.repeat(4001));
  button('Add selection to draft').click();
  flushSync();
  expect(document.body.textContent).toContain('Select at most 4000 characters of terminal output.');
  expect(onContext).not.toHaveBeenCalled();

  select('before\r\n```' + String.fromCodePoint(0x202e) + '\tend');
  expect(onContext).not.toHaveBeenCalled();
  const add = button('Add selection to draft');
  add.focus();
  expect(document.activeElement).toBe(add);
  add.click();
  flushSync();
  expect(onContext).toHaveBeenCalledExactlyOnceWith(thread, {
    kind: 'terminal-excerpt', sourceThread: thread, terminal: session ?? thread, worktree, text: 'before\n```\uFFFD\tend',
  });
  expect(document.body.textContent).toContain('Terminal selection added to draft.');
  expect(runner.mock.calls.every(([request]) => (request.kind === 'session' ? request.command.kind : request.kind) !== 'write')).toBe(true);
  expect(clipboard).not.toHaveBeenCalled();

  select('');
  expect(button('Add selection to draft').disabled).toBe(true);
});
