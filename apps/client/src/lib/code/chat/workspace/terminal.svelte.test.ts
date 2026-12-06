// @vitest-environment jsdom
import { flushSync, mount, tick, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { LiveThreads } from '$lib/agent-threads/live/live.svelte';
import { outcomeFrom, type Outcome } from '$lib/agent-threads/live/run';
import { ThreadsStore } from '$lib/agent-threads/store.svelte';
import type { TerminalRequest } from '$lib/agent-threads/workspace/terminal';
import { RunnerShellError } from '$lib/desktop/agent-threads/runner';
import { installAnimations } from '$lib/forms/animations.fixture';
import type { ScreenOpener } from '$lib/sessions/screen/screen';
import CodePage from '../CodePage.svelte';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$app/paths', () => ({ resolve: (path: string) => path }));
const { openSystemBrowser } = vi.hoisted(() => ({ openSystemBrowser: vi.fn<(_address: string) => Promise<void>>() }));
vi.mock('$lib/web-interfaces/shell/client-shell', () => ({ webViewShell: () => ({ openSystemBrowser }) }));
vi.mock('$lib/sessions/screen/screen', () => ({
  openScreen: ((host, hooks) => {
    const text = document.createElement('pre');
    const input = document.createElement('textarea');
    input.ariaLabel = 'Terminal input';
    const decoder = new TextDecoder();
    host.replaceChildren(text, input);
    input.addEventListener('terminal-input', (event) => hooks.oninput((event as CustomEvent<Uint8Array<ArrayBuffer>>).detail));
    input.addEventListener('terminal-resize', (event) => hooks.onresize((event as CustomEvent<{ rows: number; cols: number }>).detail));
    input.addEventListener('terminal-link', (event) => hooks.onlink((event as CustomEvent<string>).detail));
    input.addEventListener('terminal-viewport', (event) => hooks.onLiveEdge?.((event as CustomEvent<boolean>).detail));
    return Promise.resolve({
      size: () => ({ rows: 900, cols: 80 }),
      write: (bytes) => (text.textContent += decoder.decode(bytes, { stream: true })),
      reset: () => (text.textContent = ''),
      fit: () => undefined,
      focus: () => input.focus(),
      blur: () => input.blur(),
      paste: () => undefined,
      find: () => false,
      clearFind: () => undefined,
      jumpToLive: () => hooks.onLiveEdge?.(true),
      selection: () => '',
      dispose: () => host.replaceChildren(),
    });
  }) satisfies ScreenOpener,
}));

const READY = { kind: 'ready' } as const;
const NOW = new Date('2026-12-04T10:00:00Z');
const THREAD = '0190a000-0000-7000-8000-000000000001';
const OTHER = '0190a000-0000-7000-8000-000000000002';
const CHECKOUT = '0190a000-0000-7000-8000-000000000003';
let app: ReturnType<typeof mount> | undefined;

beforeEach(() => {
  openSystemBrowser.mockReset().mockResolvedValue(undefined);
  installAnimations();
  Element.prototype.getAnimations = () => [];
  Element.prototype.scrollTo = vi.fn();
  Element.prototype.scrollIntoView = vi.fn();
  CSS.escape ??= (value) => value;
  localStorage.clear();
  vi.stubGlobal('matchMedia', (media: string) => ({ media, matches: false, addEventListener: vi.fn(), removeEventListener: vi.fn() }));
  vi.stubGlobal('ResizeObserver', class { observe = vi.fn(); disconnect = vi.fn(); unobserve = vi.fn(); });
});

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
  vi.unstubAllGlobals();
});

function run(id: string, kind: string, capable: boolean) {
  const folder = `/project/${id}`;
  return { id, program: 'codex', title: kind, state: 'idle', folder, mode: 'full_access', started: NOW.toISOString(), open: [], workspace: { kind, top: folder }, local_terminal_capable: capable };
}

function decoded(raw: unknown): Outcome {
  return outcomeFrom(raw) ?? expect.fail('Invalid fixture reply');
}

async function openPage(terminal: (request: TerminalRequest) => Promise<unknown>) {
  const calls: TerminalRequest[] = [];
  const live = new LiveThreads({
    call: async (action) => {
      if (action.call === 'local_terminal') {
        calls.push(action.terminal);
        return decoded({ outcome: 'local_terminal', terminal: await terminal(action.terminal) });
      }
      if (action.call === 'list') return decoded({ outcome: 'threads', threads: [run(THREAD, 'worktree', true), run(OTHER, 'worktree', false), run(CHECKOUT, 'checkout', true)] });
      return decoded({ outcome: 'listings', listings: [] });
    },
    watch: async () => () => undefined,
    notify: async () => undefined,
  }, () => ({ front: true, chosen: null }));
  await live.readRows();
  const store = new ThreadsStore({ list: async () => [], read: () => Promise.reject(new Error('No stored fixture')) }, localStorage, () => NOW, live);
  await store.open(THREAD);
  app = mount(CodePage, { target: document.body, props: { store } });
  await tick();
  return { store, calls };
}

function button(name: string): HTMLButtonElement {
  return [...document.querySelectorAll<HTMLButtonElement>('button')].find((element) => (element.ariaLabel ?? element.textContent.trim()) === name) ?? expect.fail(`Missing button ${name}`);
}

function drawer(): HTMLElement {
  return document.querySelector('[aria-label="Worktree terminal"]') ?? expect.fail('Missing terminal drawer');
}

function openTerminal(): void {
  button('Toggle terminal drawer').click();
  flushSync();
  button('Open terminal').click();
}

it('TH49 opens a terminal only by explicit action, starts at the correct cursor and detaches without ending the shell', async () => {
  const pending = Promise.withResolvers<unknown>();
  const { store, calls } = await openPage((request) => {
    if (request.kind !== 'read') return Promise.resolve(READY);
    return request.after === 0 ? Promise.resolve({ kind: 'chunk', bytes: [97], next: 11, skipped: true, ended: false }) : pending.promise;
  });
  expect(calls).toEqual([]);
  button('Toggle terminal drawer').click();
  flushSync();
  expect(calls).toEqual([{ kind: 'list_sessions', thread: THREAD }]);
  button('Open terminal').click();
  await vi.waitFor(() => expect(drawer().textContent).toContain('Some terminal output was skipped.'));
  expect(calls.slice(1, 3)).toEqual([{ kind: 'open', thread: THREAD, rows: 500, cols: 80 }, { kind: 'read', thread: THREAD, after: 0 }]);
  expect(drawer().querySelector('pre')?.textContent).toBe('a');
  await vi.waitFor(() => expect(calls).toContainEqual({ kind: 'read', thread: THREAD, after: 11 }));
  await store.open(OTHER);
  flushSync();
  expect(document.querySelector('[aria-label="Worktree terminal"]')).toBeNull();
  expect(document.querySelector('[aria-label="Toggle terminal drawer"]')).toBeNull();
  const detached = calls.length;
  pending.resolve({ kind: 'chunk', bytes: [98], next: 12, skipped: false, ended: false });
  await new Promise((done) => setTimeout(done, 220));
  expect(calls).toHaveLength(detached);
  expect(calls.some(({ kind }) => kind === 'close')).toBe(false);
  await store.open(CHECKOUT);
  flushSync();
  expect(document.querySelector('[aria-label="Toggle terminal drawer"]')).toBeNull();
  await store.open(THREAD);
  flushSync();
  expect(calls).toHaveLength(detached);
});

it('TH49 bounds keyboard writes, isolates Code shortcuts, reports a failure and closes only on the close action', async () => {
  const { calls } = await openPage((request) => {
    if (request.kind === 'read') return Promise.resolve({ kind: 'chunk', bytes: [], next: request.after, skipped: false, ended: false });
    if (request.kind === 'resize') return Promise.reject(new Error('Terminal connection lost.'));
    return Promise.resolve(READY);
  });
  openTerminal();
  await vi.waitFor(() => expect(button('Close terminal')).toBeDefined());
  const input = drawer().querySelector('textarea') ?? expect.fail('Missing terminal input');
  expect(input.dispatchEvent(new KeyboardEvent('keydown', { key: 'n', ctrlKey: true, metaKey: true, bubbles: true, cancelable: true }))).toBe(true);
  flushSync();
  expect(document.body.textContent).not.toContain('What should we work on?');
  const bytes = new Uint8Array(4098).fill(97);
  input.dispatchEvent(new CustomEvent('terminal-input', { detail: bytes }));
  await vi.waitFor(() => expect(calls.filter((request) => request.kind === 'write').map((request) => request.bytes.length)).toEqual([4096, 2]));
  input.dispatchEvent(new CustomEvent('terminal-resize', { detail: { rows: 26, cols: 100 } }));
  await vi.waitFor(() => expect(drawer().querySelector('[role="alert"]')?.textContent).toBe('Terminal connection lost.'));
  expect(calls).toContainEqual({ kind: 'resize', thread: THREAD, rows: 26, cols: 100 });
  expect(calls.some(({ kind }) => kind === 'close')).toBe(false);
  button('Close terminal').click();
  await vi.waitFor(() => expect(drawer().textContent).toContain('Terminal ended.'));
  expect(calls.at(-1)).toEqual({ kind: 'close', thread: THREAD });
});

it('TH68 transfers an explicitly chosen loopback root from the terminal to the owning thread preview', async () => {
  const { store } = await openPage((request) => Promise.resolve(request.kind === 'read'
    ? { kind: 'chunk', bytes: [], next: request.after, skipped: false, ended: false }
    : READY));
  openTerminal();
  await vi.waitFor(() => expect(button('Close terminal')).toBeDefined());
  const input = drawer().querySelector('textarea') ?? expect.fail('Missing terminal input');
  function terminalLink(address: string): void {
    input.dispatchEvent(new CustomEvent('terminal-link', { detail: address }));
    flushSync();
  }

  for (const address of ['http://localhost.example:4321/', 'http://2130706433:4321/', 'https://localhost:4321/', 'http://localhost:4321/api', 'http://localhost:4321/?private=value']) {
    terminalLink(address);
    expect(button('Open link')).toBeDefined();
    expect(document.querySelector('[role="dialog"]')?.textContent).not.toContain('Use port in preview');
    button('Cancel').click();
    flushSync();
    await tick();
  }

  terminalLink('http://localhost:4321/');
  const exitingOpenLink = button('Open link');
  button('Use port in preview').click();
  exitingOpenLink.click();
  await tick();
  const port = document.querySelector<HTMLInputElement>('input[name="port"]') ?? expect.fail('Missing port');
  expect(port.value).toBe('4321');
  expect(document.activeElement).toBe(port);
  expect(drawer().contains(input)).toBe(true);
  expect(openSystemBrowser).not.toHaveBeenCalled();
  button('Open in browser').click();
  expect(openSystemBrowser.mock.calls).toEqual([['http://127.0.0.1:4321/']]);
  await store.open(OTHER);
  flushSync();
  expect(document.querySelector('input[name="port"]')).toBeNull();
});

it('TH68 reconciles an unconfirmed creation and reattaches to that named terminal without opening another shell', async () => {
  let listed: string[] = [];
  const { calls } = await openPage(async (request) => {
    if (request.kind === 'list_sessions') return { kind: 'sessions', sessions: listed };
    if (request.kind !== 'session') return expect.fail('Unexpected default terminal request');
    if (request.command.kind === 'open') {
      listed = [request.session];
      throw new RunnerShellError('outcome_unknown');
    }
    return request.command.kind === 'read'
      ? { kind: 'chunk', bytes: [], next: request.command.after, skipped: false, ended: false }
      : READY;
  });
  const toggle = button('Toggle terminal drawer');
  toggle.click();
  await vi.waitFor(() => expect(button('New terminal')).toBeDefined());
  button('New terminal').click();
  await vi.waitFor(() => expect(drawer().querySelector('textarea')).toBe(document.activeElement));
  const session = listed[0] ?? expect.fail('Missing created session');
  const attach = { kind: 'session', thread: THREAD, session, command: { kind: 'resize', rows: 500, cols: 80 } };
  expect(calls).toContainEqual(attach);
  const chooser = () => [...document.querySelectorAll('select')].find((field) => field.labels?.[0]?.textContent === 'Terminal session') ?? expect.fail('Missing terminal chooser');
  expect(chooser().value).toBe(session);
  for (const key of ['ArrowDown', 'ArrowUp']) {
    expect(chooser().dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true }))).toBe(true);
  }
  toggle.click();
  flushSync();
  toggle.click();
  await vi.waitFor(() => expect(chooser().value).toBe(session));
  button('Attach to terminal').click();
  await vi.waitFor(() => expect(calls.filter((request) => request.kind === 'session' && request.command.kind === 'resize')).toHaveLength(2));
  expect(calls.filter((request) => request.kind === 'session' && request.command.kind === 'open')).toHaveLength(1);
  expect(calls.every((request) => request.thread === THREAD)).toBe(true);
});

it('TH68 splits the drawer without sharing terminal output, keyboard input or close actions', async () => {
  const primaryWrite = Promise.withResolvers<unknown>();
  let named: string | undefined;
  const { calls } = await openPage(async (request) => {
    if (request.kind === 'list_sessions') return { kind: 'sessions', sessions: named === undefined ? [] : [named] };
    if (request.kind === 'write') return primaryWrite.promise;
    const command = request.kind === 'session' ? request.command : request;
    if (request.kind === 'session' && command.kind === 'open') named = request.session;
    if (command.kind !== 'read') return READY;
    const bytes = command.after !== 0 ? [] : [request.kind === 'session' ? 83 : 80];
    return { kind: 'chunk', bytes, next: command.after + bytes.length, skipped: false, ended: false };
  });
  openTerminal();
  await vi.waitFor(() => expect(drawer().querySelector('pre')?.textContent).toBe('P'));
  button('Split terminal').click();
  const second = () => document.querySelector('[aria-label="Split worktree terminal"]');
  await vi.waitFor(() => expect(second()?.querySelector('pre')?.textContent).toBe('S'));

  const mainInput = drawer().querySelector('textarea') ?? expect.fail('Missing primary input');
  const splitInput = second()?.querySelector('textarea') ?? expect.fail('Missing split input');
  for (const input of [mainInput, splitInput]) input.dispatchEvent(new CustomEvent('terminal-viewport', { detail: false }));
  flushSync();
  const jump = (pane: Element | null) => [...(pane?.querySelectorAll('button') ?? [])].find((action) => action.textContent.trim() === 'Jump to live');
  const splitJump = jump(second()) ?? expect.fail('Missing split Jump to live');
  splitJump.click();
  flushSync();
  expect(document.activeElement).toBe(splitInput);
  expect(jump(second())).toBeUndefined();
  expect(jump(drawer())).toBeDefined();

  function input(pane: Element | null, byte: number): void {
    const field = pane?.querySelector('textarea') ?? expect.fail('Missing attached terminal');
    field.dispatchEvent(new CustomEvent('terminal-input', { detail: new Uint8Array([byte]) }));
  }

  input(drawer(), 80);
  input(second(), 83);
  await vi.waitFor(() => expect(calls).toContainEqual({ kind: 'session', thread: THREAD, session: named, command: { kind: 'write', bytes: [83] } }));
  expect(calls).toContainEqual({ kind: 'write', thread: THREAD, bytes: [80] });
  primaryWrite.resolve(READY);
  button('Hide split').click();
  await vi.waitFor(() => expect(second()).toBeNull());
  expect(document.activeElement).toBe(button('Split terminal'));
  expect(calls.some((request) => request.kind === 'close' || (request.kind === 'session' && request.command.kind === 'close'))).toBe(false);
  button('Split terminal').click();
  await vi.waitFor(() => expect(second()?.querySelector('pre')?.textContent).toBe('S'));
  expect(jump(second())).toBeUndefined();
  expect(jump(drawer())).toBeDefined();
  expect(calls.filter((request) => request.kind === 'session' && request.command.kind === 'open')).toHaveLength(1);
  const close = [...(second()?.querySelectorAll('button') ?? [])].find((action) => action.textContent.trim() === 'Close terminal') ?? expect.fail('Missing split close');
  close.click();
  await vi.waitFor(() => expect(second()).toBeNull());
  expect(calls).toContainEqual({ kind: 'session', thread: THREAD, session: named, command: { kind: 'close' } });
  expect(drawer().querySelector('pre')?.textContent).toBe('P');
});
