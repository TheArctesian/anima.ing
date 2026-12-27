import { expect, test, type BrowserContext, type Page } from '@playwright/test';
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
const prompt = { thread: THREAD, seq: 1, change: 'prompt', text: PROMPT, source: 'person' };
const complete = { thread: THREAD, seq: 2, change: 'said', event: { kind: 'message', text: REPLY, parent: null } };
const end = { thread: THREAD, seq: 3, change: 'said', event: { kind: 'turn_ended', outcome: 'completed', source_turn: 'markdown-complete' } };

async function install(context: BrowserContext, replay: boolean): Promise<void> {
  await installDesktopShell(context, {
    rows: [], threads: {},
    running: [{ id: THREAD, title: 'Markdown acceptance', program: 'codex', folder: '/work/transcript-fixture',
      state: replay ? 'idle' : 'working', mode: 'ask', started: '@-1', open: [] }],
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

async function openThread(page: Page): Promise<void> {
  await page.goto(`${HUB_ORIGIN}/code`);
  const menu = page.getByRole('button', { name: /Toggle the thread list/u });
  if (await menu.getAttribute('aria-pressed') !== 'true') await menu.click();
  await page.getByRole('button', { name: /^Codex Pinned\. Markdown acceptance/u }).click();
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
