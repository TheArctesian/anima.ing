import { expect, test, type BrowserContext, type Locator, type Page } from '@playwright/test';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

const thread = '0190f000-0000-7000-8000-000000000077';
const title = 'Check the release queue';
const queued = [
  { id: 'q1', text: 'Check the changed paths.', maybe_sent: true },
  { id: 'q2', text: 'Summarize the result.' },
  { id: 'q3', text: 'List the affected files.' },
  { id: 'q4', text: 'Review the tests.' },
];
const run = { id: thread, title, program: 'codex', folder: '/work/release', state: 'idle', mode: 'ask',
  started: '2026-10-01T12:00:00.000Z', open: [], queue_paused: true, queued };

async function openQueue(context: BrowserContext, page: Page, touch: boolean): Promise<void> {
  await installDesktopShell(context, {
    rows: [], threads: {}, running: [run], listings: [{ thread, title, started_by_anima: true, pinned: true }],
    updates: [{ thread, seq: 1, change: 'prompt', text: 'Review the build.', source: 'person' }],
  });
  await (await installSyntheticHub(context)).signIn();
  await page.goto(`${HUB_ORIGIN}/code`);
  if (touch) await page.getByRole('button', { name: /Toggle the thread list/ }).tap();
  const row = page.getByRole('button', { name: /^Codex Pinned\. Check the release queue/ });
  if (touch) {
    await row.tap();
    await expect(row).not.toBeInViewport();
  } else await row.press('Enter');
  await expect(page.getByRole('region', { name: '4 queued messages' })).toBeVisible();
}

// Refuse the first removal. Hold the retry until the test has checked that the queue is locked.
async function watchQueue(page: Page): Promise<void> {
  await page.evaluate(() => {
    interface Action { call: string; thread: string; queued?: string }
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
      invoke: (command: string, args?: { action?: Action }) => Promise<unknown>;
    };
    const invoke = shell.invoke;
    const attempts: Action[] = [];
    Reflect.set(window, '__attempts', attempts);
    shell.invoke = (command, args) => {
      const action = args?.action;
      if (command !== 'agent_runner_call' || !action || !['send', 'queue', 'requeue', 'send_queued', 'unqueue'].includes(action.call)) return invoke(command, args);
      attempts.push(action);
      if (attempts.length === 1) return Promise.resolve({ outcome: 'refused', why: { refusal: 'program_does_not_answer' } });
      return new Promise((resolve) => {
        window.addEventListener('accept-removal', () => resolve({ outcome: 'ok' }), { once: true });
      });
    };
  });
}

async function acceptRemoval(page: Page): Promise<void> {
  await page.evaluate((row) => {
    window.dispatchEvent(new Event('accept-removal'));
    window.dispatchEvent(new CustomEvent('gallery-runner-update', {
      detail: { thread: row.id, seq: 2, change: 'state', state: row.state, row },
    }));
  }, { ...run, queued: queued.slice(1) });
}

async function checkFold(queue: Locator): Promise<Locator> {
  const items = queue.getByRole('listitem');
  const first = items.first();
  await expect(items).toHaveCount(2);
  const fold = queue.getByRole('button', { name: /Show all|Show fewer/ });
  await expect(fold).toHaveAttribute('aria-expanded', 'false');
  await fold.press('Enter');
  await expect(fold).toHaveAttribute('aria-expanded', 'true');
  await expect(items).toHaveCount(4);
  await fold.press('Enter');
  await expect(items).toHaveCount(2);
  await expect(first).toHaveAccessibleName('Queued message 1 of 4, may have been sent');
  await expect(items.last()).toHaveAccessibleName('Queued message 2 of 4, not sent');
  await expect(first).toContainText('May have been sent');
  await expect(queue.getByRole('status')).toHaveText('Check the message that may have been sent before resuming.');
  return fold;
}

for (const width of [1280, 390, 320]) {
  test.describe(`Code queue at ${width}px`, () => {
    const touch = width < 1280;
    test.use({ viewport: { width, height: 844 }, hasTouch: touch });
    for (const theme of ['dark', 'light']) {
      test(`preserve draft and uncertain delivery through edit, refused removal and retry in ${theme}`, async ({ context, page }, info) => {
        await page.addInitScript((value) => localStorage.setItem('anima.theme', value), theme);
        await page.emulateMedia({ reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });
        await openQueue(context, page, touch);
        await watchQueue(page);
        const queue = page.getByRole('region', { name: '4 queued messages' });
        const items = queue.getByRole('listitem');
        const first = items.first();
        const editor = page.getByRole('textbox', { name: /^Message/ });
        const fold = await checkFold(queue);
        await page.screenshot({ path: info.outputPath('uncertain.png'), scale: 'css' });
        const draft = 'Keep my unrelated draft.';
        await editor.fill(draft);
        const edit = first.getByRole('button', { name: 'Edit queued message' });
        if (touch) await edit.tap();
        else await edit.press('Enter');
        await expect(editor).toBeFocused();
        await expect(editor).toHaveText('Check the changed paths.');
        await expect(items).toHaveCount(4);
        await expect(fold).toHaveCount(0);
        await expect(first).toHaveAttribute('aria-current', 'true');
        await expect(first.getByRole('button', { name: 'Cancel editing queued message' })).toBeInViewport({ ratio: 1 });
        await editor.fill('Discard this edit.');
        await page.screenshot({ path: info.outputPath('editing.png'), scale: 'css' });
        await first.getByRole('button', { name: 'Cancel editing queued message' }).press('Enter');
        await expect(editor).toBeFocused();
        await expect(editor).toHaveText(draft);
        await expect(first).toContainText('Check the changed paths.');
        await expect(items).toHaveCount(2);
        await expect(fold).toHaveAttribute('aria-expanded', 'false');
        const remove = first.getByRole('button', { name: 'Remove queued message' });
        await remove.press('Enter');
        const failure = page.getByText('The program did not answer.', { exact: true });
        await expect(failure).toBeVisible();
        await expect(first).toContainText('May have been sent');
        await page.screenshot({ path: info.outputPath('refused.png'), scale: 'css' });
        await remove.press('Enter');
        await expect(remove).toBeDisabled();
        await expect(items.last().getByRole('button', { name: 'Send now' })).toBeDisabled();
        await acceptRemoval(page);
        const remaining = page.getByRole('region', { name: '3 queued messages' });
        await expect(remaining.getByRole('listitem')).toHaveCount(3);
        await expect(remaining.getByRole('listitem').first()).toContainText('Summarize the result.');
        await expect(remaining.getByRole('status')).toHaveText('Queue paused. Send a message to resume.');
        await expect(failure).toHaveCount(0);
        await expect(remaining.getByRole('button', { name: 'Send now' }).first()).toBeEnabled();
        await expect(editor).toHaveText(draft);
        const action = { call: 'unqueue', thread, queued: 'q1' };
        expect(await page.evaluate(() => Reflect.get(window, '__attempts'))).toEqual([action, action]);
      });
    }
  });
}
