// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeAll, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import ThreadBody from '$lib/code/chat/ThreadBody.svelte';
import { ThreadsStore } from '$lib/agent-threads/store.svelte';
import type { Thread } from '$lib/agent-threads/thread';
import type { LiveEntry } from '$lib/agent-threads/live/timeline';
import Timeline from '$lib/code/timeline/Timeline.svelte';

const browser = vi.hoisted(() => ({ openSystemBrowser: vi.fn(() => Promise.resolve()) }));
vi.mock('$lib/web-interfaces/shell/client-shell', () => ({ webViewShell: () => browser }));
vi.mock('$lib/platform/platform', () => ({ capabilities: () => ({ webViewTabs: true }) }));

const AT = new Date('2026-12-04T08:00:00Z');
const PROMPT: LiveEntry = { kind: 'prompt', at: AT, text: 'Show a grid', images: 0 };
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
  if (app) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
  browser.openSystemBrowser.mockClear();
});

function show(entries: readonly LiveEntry[], streaming = ''): void {
  app = mount(Timeline, {
    target: document.body,
    props: { entries, streaming, working: streaming !== '', clock: () => AT, onDecide: () => undefined },
  });
  flushSync();
}

it('makes a streamed reply link and table navigable through the desktop timeline', () => {
  show([PROMPT], [
    'See [Manual](https://example.test/path_(v2)?q=one&tab=examples "Read the manual").',
    '',
    '| Name | Value |',
    '| :--- | ---: |',
    "| `x\\|y` | [Example](http://example.test/ 'See an example') | extra |",
    'other',
    '',
    'After the table.',
  ].join('\n'));
  const links = [...document.querySelectorAll('a')];
  expect(links.map((link) => link.textContent)).toEqual(['Manual', 'Example']);
  expect(links.map((link) => link.title)).toEqual(['Read the manual', 'See an example']);
  expect(browser.openSystemBrowser).not.toHaveBeenCalled();
  links[0]?.click();
  expect(browser.openSystemBrowser).toHaveBeenCalledExactlyOnceWith('https://example.test/path_(v2)?q=one&tab=examples');

  const table = document.querySelector('table') ?? expect.fail('Missing Markdown table');
  expect([...table.querySelectorAll('th[scope="col"]')].map((cell) => cell.textContent)).toEqual(['Name', 'Value']);
  expect([...table.querySelectorAll('td')].map((cell) => cell.textContent)).toEqual(['x|y', 'Example', 'other', '']);
  expect(table.querySelector('td code')?.textContent).toBe('x|y');
  expect(table.parentElement?.tabIndex).toBe(0);
  expect(table.parentElement?.textContent).not.toContain('After the table.');
});

it('renders allowed links and leaves untrusted markup literal on reopening a stored thread', async () => {
  const unsafe = [
    '<img src="https://example.test/pixel" />',
    '[unsafe](javascript:alert(1) "Click here") [local](file:///tmp/example)',
    '[userinfo](https://user@example.test/) [relative](/settings)',
    'See [Reference](<https://example.test/handbook>',
    ' (Open \\(handbook\\)))',
    '[Existing](https://example.test/plain)',
    '[unfinished](https://example.test/ "missing close)',
    '![picture](https://example.test/pixel) and `[code](https://example.test/)`',
  ].join('\n');
  const thread: Thread = {
    id: 'stored-thread', program: 'codex', title: 'Stored', folder: '/example', branch: null, model: null,
    started: AT, last: AT, tail: 'turn_ended', prompts: 1, dropped: 0,
    entries: [{ kind: 'reply', at: AT, text: unsafe }],
  };
  const store = new ThreadsStore({ list: () => Promise.resolve([thread]), read: () => Promise.resolve(thread) });
  await store.open(thread.id);
  app = mount(ThreadBody, { target: document.body, props: { store, now: AT } });
  flushSync();

  const body = document.body;
  expect(body.querySelector('img')).toBeNull();
  const links = [...body.querySelectorAll('a')];
  expect(links.map((link) => link.getAttribute('href'))).toEqual(['https://example.test/handbook', 'https://example.test/plain']);
  expect(links.map((link) => link.title)).toEqual(['Open (handbook)', '']);
  expect(body.textContent).toContain('<img src="https://example.test/pixel" />');
  expect(body.textContent).toContain('[unsafe](javascript:alert(1) "Click here")');
  expect(body.textContent).toContain('[unfinished](https://example.test/ "missing close)');
  expect(body.textContent).toContain('![picture](https://example.test/pixel)');
  expect(browser.openSystemBrowser).not.toHaveBeenCalled();
});
