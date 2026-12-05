import { expect, test, type Locator, type Page } from '@playwright/test';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { installDesktopShell } from '../threads/desktop-shell';
import { EVERY_STATE, IDS } from '../threads/scenario';

const PATH = 'gates.ts';
const FILE = 'before\r\nexact line two\r\n  exact line three\r\nafter';
const PIXEL = 'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR4nGP4n2ryHwAGlwKYRcswpQAAAABJRU5ErkJggg==';
const PATCH = '@@ -1 +1 @@ gates\n-old fixture\n+new fixture\n';
const TITLE = /Why does the gates run stop at limits/;
const OTHER = /Group the accounts on Agent usage/;

async function selectThread(page: Page, title: RegExp): Promise<void> {
  const row = page.getByRole('button', { name: title }).first();
  const toggle = page.getByRole('button', { name: /^Toggle the thread list/ });
  await expect(toggle).toBeVisible();
  if (await toggle.getAttribute('aria-pressed') === 'false') await toggle.click();
  await row.click();
}

async function mockSources(page: Page): Promise<void> {
  await page.evaluate(({ path, file, patch }) => {
    interface Action { call: string; thread: string; size?: number; text?: string }
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
      invoke: (command: string, args?: { action?: Action }) => Promise<unknown>;
    };
    const seen: Action[] = [];
    Reflect.set(window, '__composerCalls', seen);
    const invoke = shell.invoke;
    shell.invoke = (command, args) => {
      const action = args?.action;
      if (command !== 'agent_runner_call' || action === undefined) return invoke(command, args);
      if (action.call === 'workspace_file') return Promise.resolve({ outcome: 'workspace_file', result: { result: 'text', text: file, truncated: false } });
      if (action.call === 'workspace_changes') return Promise.resolve({ outcome: 'workspace_changes', result: {
        result: 'ready', turns: [1], changes: { files: [{ path, kind: 'modified', additions: 1, deletions: 1, patch, binary: false }], additions: 1, deletions: 1, truncated: false },
      } });
      if (['send', 'queue', 'attach', 'unattach'].includes(action.call)) seen.push(action);
      if (action.call === 'attach') return Promise.resolve({ outcome: 'attached', id: 'fixture-attachment', received: action.size });
      return invoke(command, args);
    };
  }, { path: PATH, file: FILE, patch: PATCH });
}

async function chooseFile(page: Page, plus: Locator, menu: Locator, photos: boolean): Promise<void> {
  await plus.press('Enter');
  const picking = page.waitForEvent('filechooser');
  await menu.getByRole('button', { name: photos ? 'Photos' : 'Files', exact: true }).press('Enter');
  const picker = await picking;
  const name = photos ? 'fixture.png' : 'fixture.txt';
  const file = photos
    ? { name, mimeType: 'image/png', buffer: Buffer.from(PIXEL, 'base64') }
    : { name, mimeType: 'text/plain', buffer: Buffer.from('disposable attachment') };
  if (photos) expect(await picker.element().getAttribute('accept')).toBe('image/*');
  await picker.setFiles(file);
  if (photos) {
    const image = page.getByRole('button', { name: `Preview ${name}` }).locator('img');
    await expect.poll(async () => image.evaluate((node) => node instanceof HTMLImageElement ? node.naturalWidth : 0)).toBe(1);
  } else {
    await expect(page.getByText(name, { exact: true })).toBeVisible();
  }
  await page.getByRole('button', { name: `Remove ${name}` }).click();
}

for (const width of [720, 1280]) {
  test(`Code keeps exact, inspectable context in the selected draft at ${String(width)}px`, async ({ page, context }) => {
    await page.setViewportSize({ width, height: 900 });
    const running = EVERY_STATE.running.map((row) => row['id'] === IDS.talked ? { ...row, preview_files: true } : row);
    await installDesktopShell(context, { ...EVERY_STATE, running, files: [{ path: PATH, folder: false }] });
    await context.addInitScript(() => {
      Reflect.set(window, '__TAURI_EVENT_PLUGIN_INTERNALS__', { unregisterListener: () => undefined });
    });
    await (await installSyntheticHub(context)).signIn();
    await page.route(new RegExp(`^blob:${HUB_ORIGIN}/`), (route) => route.continue());
    await page.goto(`${HUB_ORIGIN}/code`);
    await selectThread(page, TITLE);

    await mockSources(page);

    const plus = page.getByRole('button', { name: 'Add to message', exact: true });
    await plus.click({ trial: true });
    await plus.focus();
    await page.keyboard.press('Enter');
    const menu = page.getByRole('dialog', { name: 'Add to message' });
    await expect(menu.getByRole('button', { name: 'Files', exact: true })).toBeFocused();
    await page.keyboard.press('ArrowDown');
    await expect(menu.getByRole('button', { name: 'Photos', exact: true })).toBeFocused();
    await page.screenshot({ path: test.info().outputPath(`menu-${String(width)}.png`) });
    await page.keyboard.press('Escape');
    await expect(plus).toBeFocused();

    await chooseFile(page, plus, menu, false);
    await chooseFile(page, plus, menu, true);

    await page.getByRole('button', { name: 'Toggle files' }).click();
    await page.getByRole('button', { name: PATH, exact: true }).click();
    await page.getByText('Add file lines to draft', { exact: true }).click();
    await page.getByRole('spinbutton', { name: 'First line' }).fill('2');
    await page.getByRole('spinbutton', { name: 'Last line' }).fill('3');
    await page.getByRole('button', { name: 'Add lines' }).click();

    const draft = page.getByRole('list', { name: 'Draft context' });
    await expect(draft.getByText('gates.ts:2–3', { exact: true })).toBeVisible();
    await draft.getByText('gates.ts:2–3', { exact: true }).click();
    expect(await draft.locator('pre').textContent()).toBe('exact line two\r\n  exact line three');
    await selectThread(page, OTHER);
    await expect(draft).toHaveCount(0);
    await selectThread(page, TITLE);
    await expect(draft.getByText('gates.ts:2–3', { exact: true })).toBeVisible();
    await page.getByRole('button', { name: 'Toggle changes' }).click();
    await page.getByRole('combobox', { name: 'Show changes of' }).selectOption('turn-1');
    await page.getByRole('region', { name: 'Changes' }).locator('button[aria-expanded]').filter({ hasText: PATH }).first().click();
    await page.getByRole('button', { name: 'Add hunk to draft', exact: true }).click();
    await expect(draft.getByText('Diff hunk · gates.ts', { exact: true })).toBeVisible();
    await draft.getByRole('button', { name: 'Remove Diff hunk · gates.ts' }).click();
    await expect(draft.getByText('Diff hunk · gates.ts', { exact: true })).toHaveCount(0);
    await draft.getByText('gates.ts:2–3', { exact: true }).click();
    await page.screenshot({ path: test.info().outputPath(`context-${String(width)}.png`) });

    const calls = async () => page.evaluate(() => Reflect.get(window, '__composerCalls') as { call: string; thread: string; text?: string }[]);
    await expect.poll(async () => (await calls()).map((action) => action.call)).toEqual(['attach', 'unattach', 'attach', 'unattach']);
    await page.getByRole('textbox', { name: /^Message/ }).press('Enter');
    const submitted = await calls();
    expect(submitted.map(({ call, thread }) => [call, thread])).toEqual([
      ['attach', IDS.talked], ['unattach', IDS.talked], ['attach', IDS.talked], ['unattach', IDS.talked], ['send', IDS.talked],
    ]);
    expect(submitted.at(-1)?.text).toContain('exact line two\r\n  exact line three');
    expect(submitted.at(-1)?.text).not.toContain('new fixture');
  });
}
