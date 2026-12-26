import { expect, test, type Locator, type Page } from '@playwright/test';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

const thread = '0190f000-0000-7000-8000-000000000087';
const destination = 'https://example.test/release-checklist';
const prompt = [
  '[Start here](https://example.test/start)',
  ...Array.from({ length: 24 }, (_, index) => 'Review checklist item ' + String(index + 1)),
  '```ts\nconst version = 3;\n```',
  '[Final checklist](' + destination + ')',
].join('\n\n');

async function arrange(page: Page, theme: string): Promise<Locator> {
  const title = 'Long message controls';
  await installDesktopShell(page.context(), {
    rows: [], threads: {},
    running: [{ id: thread, title, program: 'codex', folder: '/work/notes', state: 'idle', mode: 'ask', started: '@-1', open: [] }],
    listings: [{ thread, title, started_by_anima: true, pinned: true }],
    updates: [
      { thread, seq: 1, change: 'prompt', text: prompt, source: 'person' },
      { thread, seq: 2, change: 'said', event: { kind: 'message', text: 'Review complete.', parent: null } },
      { thread, seq: 3, change: 'said', event: { kind: 'turn_ended', outcome: 'completed' } },
    ],
  });
  await (await installSyntheticHub(page.context())).signIn();
  await page.addInitScript(choice => localStorage.setItem('anima.theme', choice), theme);
  await page.emulateMedia({ reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });
  await page.goto(`${HUB_ORIGIN}/code`);
  await page.evaluate(() => {
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as { invoke: (name: string, args?: { url?: string }) => Promise<unknown> };
    const invoke = shell.invoke;
    const opened: unknown[] = [];
    Reflect.set(window, '__promptLinks', opened);
    shell.invoke = (name, args) => {
      if (name !== 'system_browser_open') return invoke(name, args);
      opened.push(args?.url);
      return opened.length === 1 ? Promise.reject(new Error('Synthetic browser unavailable')) : Promise.resolve(null);
    };
  });
  const menu = page.getByRole('button', { name: /Toggle the thread list/u });
  if (await menu.getAttribute('aria-pressed') !== 'true') await menu.click();
  await page.getByRole('button', { name: /^Codex Pinned\. Long message controls/u }).press('Enter');
  const conversation = page.getByRole('region', { name: 'Conversation', exact: true });
  await expect(conversation.getByText('Review complete.')).toBeVisible();
  return conversation;
}

async function followLink(page: Page, link: Locator): Promise<void> {
  const failure = page.getByRole('status').filter({ hasText: 'The system browser could not open the link.' });
  await expect(link).toHaveAttribute('href', destination);
  await expect(link).toHaveAttribute('rel', 'noopener noreferrer');
  await expect(link).toHaveAttribute('referrerpolicy', 'no-referrer');
  await link.press('Enter');
  await expect(failure).toBeInViewport({ ratio: 1 });
  await expect(link).toBeInViewport({ ratio: 1 });
  const bottom = await link.evaluate(node => node.getBoundingClientRect().bottom);
  expect(await failure.evaluate(node => node.getBoundingClientRect().top)).toBeGreaterThan(bottom);
  await expect(link).toBeFocused();
  await page.screenshot({ path: test.info().outputPath('failed.png'), animations: 'disabled' });
  await page.keyboard.press('Enter');
  await expect(failure).toBeHidden();
  expect(await page.evaluate(() => Reflect.get(window, '__promptLinks'))).toEqual([destination, destination]);
  expect(page.url()).toBe(`${HUB_ORIGIN}/code`);
}

async function exercise(conversation: Locator): Promise<void> {
  const page = conversation.page();
  const start = conversation.getByRole('link', { name: 'Start here' });
  const last = conversation.getByRole('link', { name: 'Final checklist' });
  const wrap = conversation.locator('button[aria-label="Wrap lines"]');
  const toggle = conversation.getByRole('button', { name: /^Show (full message|less)$/u });
  const tab = test.info().project.name === 'webkit' ? 'Alt+Tab' : 'Tab';
  await expect(toggle).toHaveAttribute('aria-expanded', 'false');
  await expect(conversation.getByText('Final checklist', { exact: true })).toHaveJSProperty('inert', true);
  await expect(wrap).toHaveJSProperty('inert', true);
  await start.focus();
  await page.keyboard.press(tab);
  await page.screenshot({ path: test.info().outputPath('folded.png'), animations: 'disabled' });
  await expect(toggle).toBeFocused();
  await expect(start).toBeInViewport({ ratio: 1 });
  await toggle.press('Enter');
  await expect(toggle).toHaveAttribute('aria-expanded', 'true');
  await expect(toggle).toHaveAccessibleName('Show less');
  await expect(wrap).toHaveJSProperty('inert', false);
  await page.keyboard.press('Shift+' + tab);
  await expect(last).toBeFocused();
  await expect(last).toBeInViewport({ ratio: 1 });
  await followLink(page, last);
  await page.keyboard.press(tab);
  await expect(toggle).toBeFocused();
  await page.keyboard.press('Space');
  await expect(toggle).toHaveAccessibleName('Show full message');
  await expect(toggle).toHaveAttribute('aria-expanded', 'false');
  await expect(toggle).toBeInViewport({ ratio: 1 });
  await expect(conversation.getByText('Final checklist', { exact: true })).toHaveJSProperty('inert', true);
  await page.keyboard.press('Shift+' + tab);
  await expect(start).toBeFocused();
}

for (const width of [1280, 900]) {
  test.describe(`Code long messages at ${String(width)}px`, () => {
    test.use({ viewport: { width, height: width === 900 ? 600 : 800 } });
    for (const theme of ['dark', 'light']) {
      test(`skip clipped links, expand and retry a refused link in ${theme}`, async ({ page }) => {
        await exercise(await arrange(page, theme));
      });
    }
  });
}
