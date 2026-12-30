// @vitest-environment jsdom
import { flushSync, mount, tick, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { LiveThreads } from '$lib/agent-threads/live/live.svelte';
import { outcomeFrom, type Outcome } from '$lib/agent-threads/live/run';
import { ThreadsStore } from '$lib/agent-threads/store.svelte';
import type { TerminalRequest } from '$lib/agent-threads/workspace/terminal';
import { installAnimations } from '$lib/forms/animations.fixture';
import type { ScreenOpener } from '$lib/sessions/screen/screen';
import CodePage from '../CodePage.svelte';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$app/paths', () => ({ resolve: (path: string) => path }));
// The keys of the desktop application, as the Code page reads them there.
vi.mock('../../palette/keys/web', async (original) => ({ ...(await original<typeof import('../../palette/keys/web')>()), thisKeySet: () => ({ mac: false, web: false }) }));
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
  return { id, program: 'codex', title: kind, state: 'idle', folder, mode: 'full_access', started: NOW.toISOString(), open: [], workspace: { kind, top: folder }, local_terminal_capable: capable, preview_files: true };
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
      if (action.call === 'files') return decoded({ outcome: 'files', paths: [{ path: 'manual.ts', folder: false }], more: false });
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

function tab(name: string): HTMLButtonElement {
  return [...document.querySelectorAll<HTMLButtonElement>('[role="tab"]')].find((element) => element.textContent.trim() === name) ?? expect.fail(`Missing tab ${name}`);
}

function selected(): string | undefined {
  return [...document.querySelectorAll('[role="tab"]')].find((element) => element.ariaSelected === 'true')?.textContent.trim();
}

function key(init: KeyboardEventInit, target: Element = document.body): void {
  target.dispatchEvent(new KeyboardEvent('keydown', { ctrlKey: true, bubbles: true, cancelable: true, ...init }));
  flushSync();
}

const IDLE = (request: TerminalRequest) => Promise.resolve(request.kind === 'read' ? { kind: 'chunk', bytes: [], next: request.after, skipped: false, ended: false } : READY);

it('TH184 shows the panel as four plain-text tabs that the header toggles and the keys open', async () => {
  await openPage(IDLE);
  expect(document.querySelector('[role="tablist"]')).toBeNull();
  button('Toggle changes').click();
  flushSync();
  expect([...document.querySelectorAll('[role="tab"]')].map((element) => element.textContent.trim())).toEqual(['Changes', 'Files', 'Terminal', 'Browser']);
  expect(selected()).toBe('Changes');
  key({ key: 'j' });
  expect(selected()).toBe('Terminal');
  key({ key: 'J', shiftKey: true });
  expect(selected()).toBe('Browser');
  key({ key: 'd' });
  expect(selected()).toBe('Changes');
  button('Toggle files').click();
  flushSync();
  expect(selected()).toBe('Files');
  button('Toggle files').click();
  flushSync();
  expect(document.querySelector('[role="tablist"]')).toBeNull();
});

it('TH184 moves between the tabs with the arrow keys and puts the focus on the tab', async () => {
  await openPage(IDLE);
  button('Toggle changes').click();
  flushSync();
  key({ key: 'ArrowRight', ctrlKey: false }, tab('Changes'));
  await tick();
  expect(selected()).toBe('Files');
  expect(document.activeElement).toBe(tab('Files'));
  key({ key: 'End', ctrlKey: false }, tab('Files'));
  expect(selected()).toBe('Browser');
});

it('TH184 keeps the terminal and the files as they were when the person switches tabs', async () => {
  await openPage(IDLE);
  openTabTerminal();
  await vi.waitFor(() => expect(button('Close terminal')).toBeDefined());
  const input = document.querySelector('[aria-label="Worktree terminal"] textarea') ?? expect.fail('Missing terminal input');
  tab('Files').click();
  flushSync();
  const files = document.querySelector('[aria-label="Workspace files"]') ?? expect.fail('Missing files');
  expect(document.querySelector('[role="tabpanel"][aria-label="Terminal"]')?.hasAttribute('hidden')).toBe(true);
  tab('Changes').click();
  flushSync();
  tab('Files').click();
  flushSync();
  expect(document.querySelector('[aria-label="Workspace files"]')).toBe(files);
  tab('Terminal').click();
  flushSync();
  expect(document.querySelector('[aria-label="Worktree terminal"] textarea')).toBe(input);
  expect(document.querySelector('[role="tabpanel"][aria-label="Terminal"]')?.hasAttribute('hidden')).toBe(false);
});

it('TH184 keeps a local preview draft across tab changes only in the owning thread', async () => {
  const { store } = await openPage(IDLE);
  button('Toggle local preview').click();
  flushSync();
  const port = document.querySelector<HTMLInputElement>('input[name="port"]') ?? expect.fail('Missing port');
  port.value = '5173';
  port.dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
  for (const name of ['Terminal', 'Files', 'Changes']) {
    tab(name).click();
    flushSync();
    expect(selected()).toBe(name);
    expect(port.isConnected).toBe(true);
    expect(port.closest('[role="tabpanel"]')?.hasAttribute('hidden')).toBe(true);
    tab('Browser').click();
    flushSync();
    expect(selected()).toBe('Browser');
    expect(document.querySelector('input[name="port"]')).toBe(port);
    expect(port.value).toBe('5173');
    expect(port.closest('[role="tabpanel"]')?.textContent).toContain('http://127.0.0.1:5173/');
  }
  await store.open(OTHER);
  flushSync();
  expect(document.querySelector('input[name="port"]')).toBeNull();
  expect(openSystemBrowser).not.toHaveBeenCalled();
});

it('TH184 closes the panel with its key and returns the focus to what opened it', async () => {
  await openPage(IDLE);
  const toggle = button('Toggle changes');
  toggle.focus();
  key({ key: 'd' }, toggle);
  expect(selected()).toBe('Changes');
  tab('Changes').focus();
  key({ key: 'd' }, tab('Changes'));
  await tick();
  await tick();
  expect(document.querySelector('[role="tablist"]')).toBeNull();
  expect(document.activeElement).toBe(toggle);
});

it('TH184 closes the terminal tab when the thread changes, and does not open another shell for the new thread', async () => {
  const { store, calls } = await openPage(IDLE);
  openTabTerminal();
  await vi.waitFor(() => expect(button('Close terminal')).toBeDefined());
  await store.open(OTHER);
  flushSync();
  expect(document.querySelector('[aria-label="Worktree terminal"]')).toBeNull();
  expect(document.querySelector('[role="tab"][aria-selected="true"]')).toBeNull();
  await store.open(THREAD);
  flushSync();
  expect(document.querySelector('[aria-label="Worktree terminal"]')).toBeNull();
  expect(calls.filter((request) => request.kind === 'close')).toEqual([]);
});

it('TH184 lets the person pull the panel edge with the keyboard, within its limits', async () => {
  await openPage(IDLE);
  button('Toggle changes').click();
  flushSync();
  const edge = document.querySelector('[aria-label="Resize the panel"]') ?? expect.fail('Missing edge');
  edge.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowLeft', bubbles: true, cancelable: true }));
  flushSync();
  expect(document.querySelector<HTMLElement>('.workspace')?.style.getPropertyValue('--panel-width')).toBe('360px');
});

function openTabTerminal(): void {
  button('Toggle terminal drawer').click();
  flushSync();
  button('Open terminal').click();
}
