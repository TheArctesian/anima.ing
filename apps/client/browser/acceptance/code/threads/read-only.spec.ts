import type { Locator, Page } from '@playwright/test';
import { test, expect } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { HUB_ORIGIN } from '../../../synthetic/access';

const thread = '0190b000-0000-7000-8000-000000000045';
const title = 'Review the release';
const shared = { id: thread, title, program: 'codex', folder: '/work/release' };
const run = { ...shared, state: 'idle', mode: 'ask', started: '2026-10-01T12:00:00.000Z', open: [] };
const stored = { ...shared, started: '@-180', last: '@-4', tail: 'turn_ended', branch: 'main', model: null };
const prompt = 'Review the build.';

async function activate(control: Locator, touch: boolean) {
  if (touch) await control.tap();
  else await control.press('Enter');
}

async function openChat(page: Page, touch: boolean, replay: boolean) {
  await installDesktopShell(page.context(), {
    rows: replay ? [stored] : [],
    threads: replay ? { [thread]: { ...stored, prompts: 1, dropped: 0, entries: [
      { kind: 'prompt', at: '@-5', text: prompt, images: 0 },
      { kind: 'reply', at: '@-4', text: 'Ready.' },
      { kind: 'turn_end', at: '@-4', stopped: false },
    ] } } : {},
    running: replay ? [] : [run],
    listings: [{ thread, title, started_by_anima: true, pinned: true, archived: false, removed: false }],
    updates: replay ? [] : [{ thread, seq: 1, change: 'prompt', source: 'person', text: prompt }],
  });
  await page.goto(HUB_ORIGIN + '/code');
  const threads = page.getByRole('button', { name: /Toggle the thread list/ });
  await expect(threads).toBeVisible();
  if (await threads.getAttribute('aria-pressed') === 'false') await activate(threads, touch);
  await activate(page.getByRole('button', { name: /^Codex Pinned\. Review the release/ }), touch);
}

async function checkReason(page: Page, reason: string, name: string) {
  const status = page.getByRole('status').filter({ hasText: reason });
  await expect(page.getByText('Read-only', { exact: true })).toBeVisible();
  await expect(page.getByRole('textbox', { name: /^Message/ })).toHaveCount(0);
  await expect(status).toBeInViewport({ ratio: 0.99 });
  await page.screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
  expect(await status.evaluate(el => el.scrollWidth <= el.clientWidth + 1 && el.scrollHeight <= el.clientHeight + 1)).toBe(true);
}

async function holdTree(page: Page, words: string) {
  await page.evaluate(({ run, words }) => {
    interface Answer { call: string; thread: string; raise: boolean }
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
      invoke: (command: string, args?: { action?: Answer }) => Promise<unknown>;
    };
    const invoke = shell.invoke;
    const answers: Answer[] = [];
    Reflect.set(window, '__limitAnswers', answers);
    shell.invoke = (command, args) => {
      const action = args?.action;
      if (command !== 'agent_runner_call' || action?.call !== 'answer_limit') return invoke(command, args);
      answers.push(action);
      return Promise.resolve({ outcome: 'limits', limits: { depth: 5, children: action.raise ? 10 : 5, running: 15 } });
    };
    window.dispatchEvent(new CustomEvent('gallery-runner-update', {
      detail: { thread: run.id, seq: 2, change: 'state', state: run.state, row: { ...run, tree_held: words, tree_limit: 'children' } },
    }));
  }, { run, words });
  return () => page.evaluate(() => Reflect.get(window, '__limitAnswers') as unknown[]);
}

for (const [width, theme] of [[320, 'dark'], [390, 'light'], [1280, 'light']] as const) {
  test.describe(`Read only ${width} ${theme}`, () => {
    const touch = width < 600;
    test.use({ signedIn: true, viewport: { width, height: 800 }, hasTouch: touch, reducedMotion: 'reduce' });
    test.beforeEach(async ({ page }) => {
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    });

    test('stored session explains why the transcript is read-only', async ({ page }) => {
      await openChat(page, touch, true);
      await expect(page.getByText('Ready.', { exact: true })).toBeVisible();
      await checkReason(page, 'This chat is read from its file; no program of this computer runs it.', 'stored');
    });

    test('ended program replaces the live editor with its exit reason', async ({ page }) => {
      await openChat(page, touch, false);
      await expect(page.getByRole('textbox', { name: /^Message/ })).toBeVisible();
      const ended = 'The program stopped because the device disconnected. Reconnect before starting another chat.';
      await page.evaluate(row => window.dispatchEvent(new CustomEvent('gallery-runner-update', {
        detail: { thread: row.id, seq: 2, change: 'state', state: row.state, row },
      })), { ...run, state: 'stopped', ended });
      await checkReason(page, ended, 'ended');
    });

    for (const raise of [true, false]) {
      const choice = raise ? 'Raise the limit' : 'Keep the limit';
      test(`tree waits for an explicit answer: ${choice}`, async ({ page }) => {
        await openChat(page, touch, false);
        const editor = page.getByRole('textbox', { name: /^Message/ });
        await editor.fill('Preserve this draft.');
        const dialog = page.getByRole('alertdialog', { name: 'Soft limit' });
        await expect(dialog).toBeHidden();
        const words = 'An agent asked for more than five children of one thread.';
        const answers = await holdTree(page, words);
        await expect(dialog.getByText(words)).toBeVisible();
        const keep = dialog.getByRole('button', { name: 'Keep the limit' });
        const button = dialog.getByRole('button', { name: choice });
        await expect(keep).toBeFocused();
        const controls = page.locator('[role="group"][aria-label="Window"]');
        if (await controls.isVisible()) {
          const bottom = await controls.evaluate(node => node.getBoundingClientRect().bottom);
          await expect.poll(() => dialog.evaluate(node => node.getBoundingClientRect().top)).toBeGreaterThanOrEqual(bottom);
        }
        if (!touch && raise) await page.keyboard.press('Tab');
        if (!touch) await expect(button).toBeFocused();
        await expect(button).toBeInViewport({ ratio: 0.99 });
        await page.screenshot({ path: test.info().outputPath('tree.png'), scale: 'css', animations: 'disabled' });
        expect(await answers()).toEqual([]);
        await activate(button, touch);
        await expect.poll(answers).toEqual([{ call: 'answer_limit', thread, raise }]);
        await page.evaluate(row => window.dispatchEvent(new CustomEvent('gallery-runner-update', {
          detail: { thread: row.id, seq: 3, change: 'state', state: row.state, row },
        })), run);
        await expect(dialog).toBeHidden();
        await expect(editor).toHaveText('Preserve this draft.');
      });
    }
  });
}
