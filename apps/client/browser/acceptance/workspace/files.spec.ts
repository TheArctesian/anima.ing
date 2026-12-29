import { expect, test, type BrowserContext, type Locator, type Page } from '@playwright/test';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

const thread = '0190f000-0000-7000-8000-000000000072';
const title = 'Review release checks';
const prompt = 'Check the API version';
const path = 'version.txt';
async function install(context: BrowserContext, file = path): Promise<void> {
  await installDesktopShell(context, {
    rows: [], threads: {}, files: [{ path: file, folder: false }],
    running: [{ id: thread, title, program: 'codex', folder: '/work/release',
      preview_files: true, workspace: { kind: 'worktree', top: '/work/release', branch: 'release' },
      state: 'idle', mode: 'ask', started: '@-1', open: [] }],
    listings: [{ thread, title, started_by_anima: true, pinned: true }],
    updates: [
      { thread, seq: 1, change: 'prompt', text: prompt, source: 'person' },
      { thread, seq: 2, change: 'said', event: { kind: 'message', text: 'Checking.', parent: null } },
      { thread, seq: 3, change: 'said', event: { kind: 'turn_ended', outcome: 'completed', source_turn: 'review-complete' } },
    ],
  });
  await (await installSyntheticHub(context)).signIn();
}

async function openThread(page: Page, touch: boolean): Promise<void> {
  await page.goto(`${HUB_ORIGIN}/code`);
  if (touch) await page.getByRole('button', { name: /Toggle the thread list/ }).tap();
  const row = page.getByRole('button', { name: /^Codex Pinned\. Review release checks/ });
  if (touch) {
    await row.tap();
    await expect(row).not.toBeInViewport();
  } else await row.press('Enter');
  await expect(page.getByText(prompt, { exact: true })).toBeVisible();
}

async function interceptReads(page: Page, code?: string): Promise<void> {
  await page.evaluate(source => {
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
      invoke: (command: string, args?: { action?: { call: string; path?: string } }) => Promise<unknown>;
    };
    const invoke = shell.invoke;
    const reads: string[] = [];
    Reflect.set(window, '__fileActions', reads);
    shell.invoke = (command, args) => {
      const action = args?.action;
      if (command !== 'agent_runner_call' || action === undefined) return invoke(command, args);
      if (action.call === 'workspace_file') {
        reads.push(action.path ?? '');
        const result = source === undefined && reads.length === 1 ? { result: 'not_text' } :
          { result: 'text', text: source ?? 'Header\r\nSelected line\r\n  Also selected\r\nFooter', truncated: false };
        return Promise.resolve({ outcome: 'workspace_file', result });
      }
      if (['send', 'queue', 'attach'].includes(action.call)) reads.push(action.call);
      return invoke(command, args);
    };
  }, code);
}

async function expectTouchTarget(control: Locator): Promise<void> {
  await expect(control).toBeVisible();
  const box = await control.boundingBox();
  expect(box?.height).toBeGreaterThanOrEqual(44);
  expect(box?.width).toBeGreaterThanOrEqual(44);
}

async function activate(control: Locator, touch: boolean): Promise<void> {
  if (touch) {
    await expectTouchTarget(control);
    await control.tap();
  } else await control.press('Enter');
}

async function findFile(page: Page, touch: boolean, file = path): Promise<void> {
  await page.getByRole('button', { name: 'Add to message', exact: true }).press('Enter');
  await page.getByRole('dialog', { name: 'Add to message' }).getByRole('button', { name: 'File lines' }).press('Enter');
  const files = page.getByRole('region', { name: 'Workspace files' });
  const search = files.getByRole('searchbox');
  if (touch) {
    await expectTouchTarget(search);
    await expectTouchTarget(files.getByRole('button', { name: 'Refresh workspace files' }));
  }
  await search.fill('absent');
  await expect(files.getByText('No matching files.')).toBeVisible();
  if (touch) await search.clear();
  else await search.press('Escape');
  await expect(search).toHaveValue('');
  await activate(files.getByRole('button', { name: file, exact: true }), touch);
}

async function chooseLines(page: Page, touch: boolean): Promise<void> {
  await activate(page.getByText('Add file lines to draft', { exact: true }), touch);
  const first = page.getByRole('spinbutton', { name: 'First line' });
  const last = page.getByRole('spinbutton', { name: 'Last line' });
  const add = page.getByRole('button', { name: 'Add lines' });
  if (touch) {
    await expectTouchTarget(first);
    await expectTouchTarget(last);
  }
  await first.fill('0');
  await activate(add, touch);
  expect(await first.evaluate((field: HTMLInputElement) => field.validity.rangeUnderflow)).toBe(true);
  await first.fill('3');
  await last.fill('2');
  await activate(add, touch);
  await expect(page.getByText('Enter a valid range of lines.')).toBeVisible();
  await expect(page.getByRole('list', { name: 'Draft context' })).toHaveCount(0);
  await first.fill('2');
  await last.fill('3');
  await expect(page.getByText('Enter a valid range of lines.')).toHaveCount(0);
  await activate(add, touch);
  await expect(page.getByText('File lines added to draft.')).toBeVisible();
}

for (const touch of [false, true]) {
  test.describe(touch ? 'touch files' : 'desktop files', () => {
    test.use({ viewport: touch ? { width: 390, height: 844 } : { width: 1280, height: 800 }, hasTouch: touch });
    for (const theme of ['dark', 'light']) {
      test(`recover file preview and correct reversed draft lines in ${theme}`, async ({ context, page }, info) => {
        await install(context);
        await page.addInitScript((theme) => localStorage.setItem('anima.theme', theme), theme);
        await page.emulateMedia({ reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });
        await openThread(page, touch);
        await interceptReads(page);
        await findFile(page, touch);
        const failure = page.getByRole('alert').filter({ hasText: 'Attempted path' });
        await expect(failure).toContainText(path);
        await expect(failure).toContainText('The file is binary');
        await page.screenshot({ path: info.outputPath('failure.png'), animations: 'disabled' });
        await activate(failure.getByRole('button', { name: 'Try again' }), touch);
        await expect(failure).toHaveCount(0);
        const source = page.getByRole('region', { name: 'File contents' });
        await expect(source).toContainText('Selected line');
        await chooseLines(page, touch);
        await expect(source).toBeInViewport({ ratio: 0.75 });
        await page.screenshot({ path: info.outputPath('lines.png'), animations: 'disabled' });
        await activate(page.getByText('Add file lines to draft', { exact: true }), touch);
        await expect(source).toBeInViewport();
        const draft = page.getByRole('list', { name: 'Draft context' });
        await draft.getByText('version.txt:2–3', { exact: true }).click();
        expect(await draft.locator('pre').textContent()).toBe('Selected line\r\n  Also selected');
        expect(await page.evaluate(() => Reflect.get(window, '__fileActions'))).toEqual([path, path]);
      });

      test('highlight a TypeScript file without changing selected text in ' + theme, async ({ page, context }, info) => {
        await install(context, 'version.ts');
        await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
        await openThread(page, touch);
        const lines = ['// Current release', 'const tag = "<b>release</b>";', '', 'export const version = 42;'];
        await interceptReads(page, lines.join('\r\n'));
        await findFile(page, touch, 'version.ts');
        const source = page.getByRole('region', { name: 'File contents' });
        const rows = source.locator('code .row');
        await expect(rows).toHaveText(lines);
        await expect(source.locator('code b')).toHaveCount(0);
        await expect.poll(() => source.locator('code span').evaluateAll(spans =>
          new Set(spans.map(span => getComputedStyle(span).color)).size)).toBeGreaterThanOrEqual(3);
        expect(await rows.nth(1).locator('span').evaluateAll(spans =>
          new Set(spans.map(span => getComputedStyle(span).color)).size)).toBeGreaterThanOrEqual(3);
        await expect(source).toBeInViewport({ ratio: 0.75 });
        await page.evaluate(() => document.fonts.ready);
        await page.screenshot({ path: info.outputPath('syntax.png'), animations: 'disabled', scale: 'css' });
        expect(await rows.nth(1).evaluate(row => {
          const range = document.createRange();
          range.selectNodeContents(row);
          const selection = document.getSelection();
          selection?.removeAllRanges();
          selection?.addRange(range);
          const text = selection?.toString();
          selection?.removeAllRanges();
          return text;
        })).toBe(lines[1]);
      });
    }
  });
}
