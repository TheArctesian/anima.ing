import { expect, test, type BrowserContext, type Page } from '@playwright/test';
import { exerciseWrap, firstLine, restoreUnwrapped, retryCopy, snippet } from './replies/snippet-actions';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

const THREAD = '0190f000-0000-7000-8000-000000000071';
const LINK = 'https://example.test/notes_(v2)?tab=rendering';
const PROMPT = 'Compare the desktop result';
const columns = ['Mode', 'Layout', 'Keyboard', 'Models', 'Runtime', 'Draft', 'Origin', 'Status', 'Comments', 'Evidence', 'Review', 'Result'];
const cells = ['Desktop', 'Compact', 'Ready', 'Local', 'Healthy', 'Retained', 'Local', 'Passed', 'Visible', 'Saved', 'Ready', 'Delivered'];
const row = (items: readonly string[]) => '| ' + items.join(' | ') + ' |';
const LINK_MARKDOWN = `[Open build notes](${LINK})`;
const TABLE_MARKDOWN = [row(columns), row(columns.map(() => '---')), row(cells)].join('\n');
const REPLY = LINK_MARKDOWN + '\n\n' + TABLE_MARKDOWN;
const threadRow = { id: THREAD, title: 'Markdown acceptance', program: 'codex', folder: '/work/transcript-fixture',
  mode: 'ask', started: '@-1', open: [] };
const prompt = { thread: THREAD, seq: 1, change: 'prompt', text: PROMPT, source: 'person' };
const complete = { thread: THREAD, seq: 2, change: 'said', event: { kind: 'message', text: REPLY, parent: null } };
const end = { thread: THREAD, seq: 3, change: 'said', event: { kind: 'turn_ended', outcome: 'completed', source_turn: 'markdown-complete' } };

async function install(context: BrowserContext, replay: boolean): Promise<void> {
  await installDesktopShell(context, {
    rows: [], threads: {},
    running: [{ ...threadRow, state: replay ? 'idle' : 'working' }],
    listings: [{ thread: THREAD, title: 'Markdown acceptance', started_by_anima: true, pinned: true }],
    updates: replay ? [prompt, complete, end] : [prompt],
  });
  await context.addInitScript(() => {
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as { invoke: (name: string, args?: Record<string, unknown>) => Promise<unknown> };
    const invoke = shell.invoke;
    const opened: unknown[] = [];
    Reflect.set(window, 'acceptedSystemLinks', opened);
    shell.invoke = (name, args) => {
      if (name !== 'system_browser_open') return invoke(name, args);
      opened.push(args?.['url']);
      return Promise.resolve(null);
    };
  });
  await (await installSyntheticHub(context)).signIn();
}

async function openThread(page: Page, action: 'click' | 'tap' | 'keyboard' = 'click'): Promise<void> {
  await page.goto(`${HUB_ORIGIN}/code`);
  const menu = page.getByRole('button', { name: /Toggle the thread list/u });
  if (await menu.getAttribute('aria-pressed') !== 'true') await menu.click();
  const thread = page.getByRole('button', { name: /^Codex Pinned\. Markdown acceptance /u });
  if (action === 'keyboard') await thread.press('Enter');
  else if (action === 'tap') await thread.tap();
  else await thread.click();
  await expect(page.getByText(PROMPT, { exact: true })).toBeVisible();
}

function delta(page: Page, seq: number, text: string): Promise<void> {
  const update = { thread: THREAD, seq, change: 'said', event: { kind: 'text_delta', text } };
  return page.evaluate((detail) => window.dispatchEvent(new CustomEvent('gallery-runner-update', { detail })), update).then(() => undefined);
}

async function checkTranscript(page: Page): Promise<void> {
  const link = page.getByRole('link', { name: 'Open build notes' });
  await expect(link).toHaveAttribute('href', LINK);
  await link.press('Enter');
  await expect.poll(() => page.evaluate(() => Reflect.get(window, 'acceptedSystemLinks'))).toEqual([LINK]);
  const table = page.getByRole('table');
  await expect(table.getByRole('columnheader', { name: 'Result' })).toHaveAttribute('scope', 'col');
  await expect(table.getByRole('cell', { name: 'Delivered' })).toBeAttached();
  const scroll = page.getByRole('group', { name: 'Scrollable table' });
  await scroll.evaluate((element) => { element.scrollLeft = 0; });
  await scroll.press('ArrowRight');
  await expect.poll(() => scroll.evaluate((element) => element.scrollLeft)).toBeGreaterThan(0);
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(640);
}

for (const replay of [false, true]) {
  test(`TC3 renders keyboard-accessible Markdown in a ${replay ? 'reopened' : 'live'} Code reply`, async ({ context, page }) => {
    await page.setViewportSize({ width: 640, height: 860 });
    await install(context, replay);
    await openThread(page);
    if (!replay) {
      await delta(page, 2, LINK_MARKDOWN);
      await expect(page.getByRole('link', { name: 'Open build notes' })).toBeVisible();
      await delta(page, 3, '\n\n' + TABLE_MARKDOWN);
    } else {
      await openThread(page);
    }
    await checkTranscript(page);
  });
}

test('hidden thread actions pass clicks to the row and revealed actions remain available', async ({ context, page }, info) => {
  await page.setViewportSize({ width: 1280, height: 800 });
  await install(context, false);
  await page.goto(`${HUB_ORIGIN}/code`);
  const row = page.getByRole('button', { name: /^Codex Pinned\. Markdown acceptance /u });
  const more = page.getByRole('listitem').filter({ has: row }).getByRole('button', { name: 'More actions' });
  await expect(row).toBeInViewport({ ratio: 1 });
  // Check hit testing before hover replaces the status with action buttons.
  const over = () => more.evaluate(button => {
    const box = button.getBoundingClientRect();
    const hit = document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2);
    return hit?.closest('button')?.getAttribute('aria-label') ?? hit?.closest('button')?.textContent ?? '';
  });
  await expect.poll(over).toContain('Markdown acceptance');
  await row.hover({ position: { x: 12, y: 20 } });
  await expect.poll(over).toBe('More actions');
  await more.click();
  await expect(page.getByRole('menu')).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(page.getByRole('menu')).toHaveCount(0);
  await row.press('Enter');
  await expect(page.getByText(PROMPT, { exact: true })).toBeVisible();
  await page.screenshot({ path: info.outputPath('row.png'), animations: 'disabled' });
});

const opening = '## Configuration\n\n```ts\n';
const patch = '--- a/file\n+++ b/file\n@@ -1 +1 @@\n-  before\n+  after';
const markdown = opening + snippet + '\n```\n\n```\nplain output\n```\n\n```diff\n' + patch + '\n```\n\n```\n' + patch + '\n```';

function syntheticClipboard(): void {
  const attempts: string[] = [];
  Reflect.set(window, '__snippetCopies', attempts);
  Object.defineProperty(navigator, 'clipboard', { value: {
    writeText: async (text: string): Promise<void> => {
      attempts.push(text);
      if (attempts.length === 1) throw new DOMException('Clipboard unavailable', 'NotAllowedError');
    },
  } });
}

async function streamBlocks(page: Page): Promise<void> {
  const source = page.getByRole('group', { name: 'Code', exact: true });
  await delta(page, 2, opening + firstLine);
  await expect(source).toHaveText(firstLine);
  await expect(page.getByRole('button', { name: 'Copy code' })).toHaveCount(0);
  await delta(page, 3, markdown.slice(opening.length + firstLine.length));
  await expect(source).toHaveText([snippet, 'plain output', patch, patch]);
  await expect(page.getByRole('button', { name: 'Copy code' })).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Not a control' })).toHaveCount(0);
  const blocks = page.locator('.block:has(> pre > code)');
  await expect(blocks).toHaveCount(4);
  await expect(blocks.locator('.language')).toHaveText(['ts', 'diff', 'diff']);
  await expect(blocks.nth(1).locator('.language')).toHaveCount(0);
  await page.evaluate(() => document.fonts.ready);
  await page.screenshot({ path: test.info().outputPath('streaming.png'), scale: 'css', animations: 'disabled' });
  await page.evaluate(events => {
    for (const detail of events) window.dispatchEvent(new CustomEvent('gallery-runner-update', { detail }));
  }, [
    { ...complete, seq: 4, event: { ...complete.event, text: markdown } }, { ...end, seq: 5 },
    { thread: THREAD, seq: 6, change: 'state', state: 'idle', row: { ...threadRow, state: 'idle', started: new Date().toISOString() } },
  ]);
  await expect(page.getByRole('button', { name: 'Copy code' })).toHaveCount(4);
  await expect(page.getByText('ts', { exact: true })).toBeVisible();
  await expect(blocks.nth(1).locator('.language')).toHaveCount(0);
  await expect(source).toHaveText([snippet, 'plain output', patch, patch]);
}

async function copyPatch(page: Page, touch: boolean): Promise<void> {
  const blocks = page.locator('.block:has(> pre > code)');
  await expect(blocks.locator('.language')).toHaveText(['ts', 'diff', 'diff']);
  for (const block of [blocks.nth(2), blocks.nth(3)]) {
    expect(await block.locator('.removed').textContent()).toBe('-  before');
    expect(await block.locator('.added').textContent()).toBe('+  after');
  }
  const diff = blocks.nth(2);
  await diff.evaluate(el => el.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(diff).toBeInViewport({ ratio: 1 });
  const copy = diff.getByRole('button', { name: 'Copy code' });
  if (touch) await copy.tap();
  else await copy.press('Enter');
  await expect(diff.getByRole('status')).toHaveText('Copied');
  expect(await page.evaluate(() => Reflect.get(window, '__snippetCopies'))).toEqual(
    touch ? [snippet, snippet, patch] : [snippet, snippet, 'plain output', patch]);
  await page.screenshot({ path: test.info().outputPath('patch.png'), scale: 'css', animations: 'disabled' });
}

for (const viewport of [{ width: 1280, height: 800 }, { width: 960, height: 860 }, { width: 390, height: 844 }, { width: 320, height: 680 }]) {
  const touch = viewport.width < 640;
  test.describe(`Markdown snippets at ${String(viewport.width)}px`, () => {
    test.use({ viewport, hasTouch: touch });
    for (const theme of ['dark', 'light']) {
      test(`stream fenced code, wrap long lines and retry clipboard access in ${theme}`, async ({ context, page }, info) => {
        await install(context, false);
        await page.addInitScript(syntheticClipboard);
        await page.addInitScript(choice => localStorage.setItem('anima.theme', choice), theme);
        await page.emulateMedia({ reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });
        await openThread(page, touch ? 'tap' : 'keyboard');
        await streamBlocks(page);
        await exerciseWrap(page, touch);
        await retryCopy(page, touch);
        await page.screenshot({ path: info.outputPath('wrapped.png'), animations: 'disabled' });
        await restoreUnwrapped(page, info.project.name, touch);
        await copyPatch(page, touch);
      });
    }
  });
}

test('the program tooltip leaves the pinned thread name unchanged', async ({ context, page }) => {
  await page.setViewportSize({ width: 1280, height: 800 });
  await install(context, false);
  await page.goto(`${HUB_ORIGIN}/code`);
  const row = page.getByRole('button', { name: /Pinned\. Markdown acceptance /u });
  const mark = row.getByRole('img', { name: 'Codex', exact: true });
  await expect(row).toHaveAccessibleName(/^Codex Pinned\. Markdown acceptance /u);
  await mark.hover();
  const tip = row.locator('[role="tooltip"]');
  await expect(tip).toBeVisible();
  await expect(tip).toHaveText('Codex');
  await expect(row).toHaveAccessibleName(/^Codex Pinned\. Markdown acceptance /u);
  await page.screenshot({ path: test.info().outputPath('tip.png'), animations: 'disabled' });
});

test('reveal denied copy and retry when the focused wrapped snippet straddles the conversation edge', async ({ browserName, context, page }, info) => {
  await page.setViewportSize({ width: 960, height: 860 });
  await install(context, false);
  await page.addInitScript(syntheticClipboard);
  await page.addInitScript(() => localStorage.setItem('anima.theme', 'dark'));
  await page.emulateMedia({ reducedMotion: 'no-preference' });
  await openThread(page, 'keyboard');
  await streamBlocks(page);
  await exerciseWrap(page, false);
  const actions = page.getByRole('group', { name: 'Code block actions' }).first();
  const copy = actions.getByRole('button', { name: 'Copy code' });
  const conversation = page.getByRole('region', { name: 'Conversation', exact: true });
  await conversation.press('Home');
  await expect(page.getByRole('button', { name: 'Scroll to end' })).toBeVisible();
  // Tab from the conversation through the prompt and Wrap to engage keyboard focus styling in Firefox.
  const tab = browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
  await page.keyboard.press(tab);
  await page.keyboard.press(tab);
  await expect(actions.getByRole('button', { name: 'Wrap lines' })).toBeFocused();
  await page.keyboard.press(tab);
  await expect(copy).toBeFocused();
  // A reader can scroll a focused button partly under the header before pressing Enter.
  await copy.evaluate(node => {
    const list = node.closest('[data-code-conversation]');
    if (!list) throw new Error('Missing conversation');
    const box = node.getBoundingClientRect();
    list.scrollTop += box.top + box.height / 2 - list.getBoundingClientRect().top;
  });
  await expect(copy).toBeFocused();
  await expect(copy).toBeInViewport();
  await expect(copy).not.toBeInViewport({ ratio: 1 });
  await page.screenshot({ path: info.outputPath('edge.png'), scale: 'css', animations: 'disabled' });
  await page.keyboard.press('Enter');
  const failure = actions.getByRole('status');
  const retry = actions.getByRole('button', { name: 'Could not copy' });
  await expect(failure).toHaveText('Could not copy');
  await expect(failure).toBeInViewport({ ratio: 1 });
  await expect(retry).toBeInViewport({ ratio: 1 });
  await expect(retry).toBeFocused();
  await expect(retry).toHaveCSS('outline-style', 'solid');
  await expect(retry).toHaveCSS('outline-width', '2px');
  expect(await retry.evaluate(el => el.matches(':focus-visible'))).toBe(true);
  expect(await retry.evaluate(el => {
    const canvas = document.createElement('canvas').getContext('2d');
    if (!canvas) throw new Error('Cannot sample the retry outline');
    canvas.fillStyle = getComputedStyle(el).outlineColor;
    canvas.fillRect(0, 0, 1, 1);
    return canvas.getImageData(0, 0, 1, 1).data[3];
  })).toBeGreaterThan(0);
  await page.screenshot({ path: info.outputPath('revealed.png'), scale: 'css', animations: 'disabled' });
  await page.keyboard.press('Enter');
  await expect(failure).toHaveText('Copied');
  expect(await page.evaluate(() => Reflect.get(window, '__snippetCopies'))).toEqual([snippet, snippet]);
});
